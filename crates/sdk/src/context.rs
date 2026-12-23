//! The context: the settings a chart is computed under, the locale it is
//! described in, and the ephemeris it is computed with.

use core::cell::{Ref, RefCell, RefMut};
use std::sync::{Arc, OnceLock};

use serde::Serialize;
use teistro_astro::DeltaTModel;
use teistro_astro::completion::{Completed, Completion};
use teistro_astro::precession::PrecessionModel;
use teistro_core::envelope::{Envelope, Hash, PackStamp, Provenance, Version, content_hash};
use teistro_core::error::{Error, Status};
use teistro_core::quantity::{JulianDay, Ut1};
use teistro_core::settings::{
    ConsumerProfiles, DEFAULT_PROFILE, Diagnostic, Profile, ProfileChecked, ProfileDocument,
    Resolved, Settings, SettingsDiff, SettingsExplained, SettingsPatch, SettingsQuery, Severity,
    Siddhanta,
};
#[cfg(feature = "chart")]
use teistro_dasha::{DashaDefinition, DashaSystems};
use teistro_geometry::{Layout, Layouts};
use teistro_intl::locales::Locales;
use teistro_intl::{Intl, Params};
#[cfg(feature = "chart")]
use teistro_matching::{BookId, NameBook};
use teistro_panchanga::{ChangePack, LastMonth, SunrisePack};
use teistro_port_ephemeris::{
    Astronomy, CachingProvider, EphemerisProvider, Frame, Models, PositionRequest, TimeScale,
};
use teistro_port_geo::GeoProvider;
use teistro_time::{EmbeddedTzdb, TimeZoneProvider, ZonePack};

use crate::area::{ZoneDatabase, ZoneDatabaseSource};

use crate::BUNDLES;
#[cfg(feature = "numerology")]
use crate::area::NumerologyArea;
#[cfg(feature = "research")]
use crate::area::ResearchArea;
use crate::area::{
    AlmanacArea, CalendarArea, EngineArea, FrameArea, GeoArea, IntlArea, KeysArea, TimeArea,
    VerifyArea,
};
#[cfg(feature = "chart")]
use crate::area::{ChartArea, InterpretArea, MatchingArea, NamingArea};
use crate::ephemeris::{self, Ephemeris, no_ephemeris};

/// One context: built once, read many times.
///
/// It carries what every answer is computed against — the resolved
/// settings, the locale engine, the ΔT model and the ephemeris — so that
/// two contexts with the same settings hash compute the same numbers and
/// the hash is a cache key.
///
/// **A context moves between threads and is used by one at a time**: it
/// is `Send` and not `Sync`, which is the rule every other binding states
/// (*one context serves one thread*) with the move it allows made safe. A
/// thread that wants its own takes a [`Context::fork`] — the same settings,
/// ephemeris, cache and registrations, at the cost of copying the locale
/// state — and a server keeps a [`SharedContext`] (`Send + Sync`, cheap to
/// clone) and asks it for a context per request or per worker
/// (`03-design/rust-consumer-surface.md`, "A context across threads").
///
/// Not `Sync` on purpose. What a context changes after it is built — the
/// locale, a runtime pack, a zone pack, a name book — sits in `RefCell`s,
/// and a lock in their place would be paid on every render of every
/// single-threaded caller. What is fixed when it is built is shared by
/// every fork behind an `Arc`, and reading it costs no atomic operation.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// use teistro::{Context, Ephemeris};
///
/// let sdk = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
/// let shared = sdk.share();
/// let hashes: Vec<String> = (0..2)
///     .map(|_| {
///         let shared = shared.clone();
///         std::thread::spawn(move || shared.context().settings_hash().to_string())
///     })
///     .map(|worker| worker.join().unwrap_or_default())
///     .collect();
/// assert_eq!(hashes, [sdk.settings_hash().to_string(), sdk.settings_hash().to_string()]);
/// # }
/// # Ok::<(), teistro::Error>(())
/// ```
pub struct Context {
    /// What is fixed when the context is built, shared by its forks.
    core: Arc<Core>,
    intl: RefCell<Intl>,
    /// The zone database every resolution reads: the embedded one, until a
    /// signed pack replaces it (`03-design/zone-packs.md`).
    zones: RefCell<Zones>,
    /// The geo provider a caller resolves places through, when it was given
    /// one: never consulted on its own (`03-design/geo-port.md`).
    geo: RefCell<Option<Arc<dyn GeoProvider>>>,
    /// The change pack the almanac reads, of this context's own sky
    /// (`03-design/change-packs.md`).
    change_pack: RefCell<Option<Arc<ChangePack>>>,
    /// The sunrise pack every solar model reads, of this context's own sky
    /// and horizon (`03-design/sunrise-packs.md`).
    sunrise_pack: RefCell<Option<Arc<SunrisePack>>>,
    /// The name books loaded into this context, by their identity: the
    /// one thing a context gains after it is built, and only by
    /// [`NamingArea::load`], which adds and never replaces (the same book
    /// is the same id).
    #[cfg(feature = "chart")]
    books: RefCell<Books>,
}

/// The name books a context holds, by their identity.
#[cfg(feature = "chart")]
type Books = std::collections::HashMap<BookId, Arc<NameBook>>;

/// What a context fixes when it is built, and every fork of it shares:
/// read through an `Arc`, which costs a pointer and no atomic operation.
struct Core {
    settings: Resolved,
    /// The consumer's own profiles the builder was given, checked
    /// together; what [`Context::consumer_profiles`] answers.
    profiles: Arc<ConsumerProfiles>,
    /// Behind the context's cache, so its forks share what it remembers;
    /// shared too with a context derived under other settings
    /// ([`Context::with_settings`]).
    provider: Option<Arc<dyn EphemerisProvider>>,
    /// Resolved once from `time.delta_t`, as the boundary resolves it,
    /// so the two agree on which model a context uses.
    delta_t: DeltaTModel,
    /// The lunar month the last almanac asked of it ended in: a value of
    /// these settings and this sky, so its forks share it and a context
    /// derived under others does not.
    months: LastMonth,
    /// The layouts a chart can be drawn in: the shipped ones and any the
    /// builder was given, sealed, so nothing changes under a context that
    /// draws.
    layouts: Layouts,
    /// The consumer's nakshatra-seeded dasha systems, sealed as the layouts
    /// are.
    #[cfg(feature = "chart")]
    dashas: DashaSystems,
}

/// What a context may change after it is built, as one value a fork
/// copies.
#[derive(Clone)]
struct State {
    intl: Intl,
    zones: Zones,
    geo: Option<Arc<dyn GeoProvider>>,
    change_pack: Option<Arc<ChangePack>>,
    sunrise_pack: Option<Arc<SunrisePack>>,
    #[cfg(feature = "chart")]
    books: Books,
}

/// A context to share between threads: `Send + Sync`, and a clone is two
/// reference counts.
///
/// What [`Context::share`] answers. It holds the context's fixed core and
/// its locale state **as it was when shared**, and
/// [`SharedContext::context`] makes a context of them for the thread that
/// asks: the same settings, ephemeris and cache, and its own locale state
/// from there on. A locale set or a pack loaded on that context is its own
/// and reaches no other.
///
/// ```
/// # #[cfg(feature = "builtin-ephemeris")] {
/// use teistro::{Context, Ephemeris};
///
/// let sdk = Context::builder().locale("ne-Deva-NP").ephemeris([Ephemeris::Builtin]).build()?;
/// let shared = sdk.share();
/// let english = shared.context();
/// english.intl().set_locale("en-Latn")?;
/// // The change is that context's own.
/// assert_eq!(shared.context().intl().locale(), "ne-Deva-NP");
/// assert_eq!(english.intl().locale(), "en-Latn");
/// # }
/// # Ok::<(), teistro::Error>(())
/// ```
#[derive(Clone)]
pub struct SharedContext {
    core: Arc<Core>,
    state: Arc<State>,
}

impl SharedContext {
    /// A context for this thread: the shared core, and a copy of the
    /// locale state as it was shared.
    #[must_use]
    pub fn context(&self) -> Context {
        Context::of(Arc::clone(&self.core), State::clone(&self.state))
    }
}

impl core::fmt::Debug for SharedContext {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        out.debug_struct("SharedContext")
            .field("profile", &self.core.settings.profile.as_str())
            .field("locale", &self.state.intl.locale())
            .finish_non_exhaustive()
    }
}

// Held at compile time, so a field that would take either away fails the
// build here rather than in a consumer's: a context moves between threads,
// and a shared one is shared between them.
const _: () = {
    const fn moves<T: Send>() {}
    const fn shares<T: Send + Sync>() {}
    moves::<Context>();
    shares::<SharedContext>();
};

/// The zone database a context reads, and which it is.
#[derive(Clone)]
struct Zones {
    provider: Arc<dyn TimeZoneProvider>,
    source: ZoneDatabaseSource,
}

impl Zones {
    /// The database compiled into the SDK.
    fn embedded() -> Zones {
        Zones {
            provider: Arc::new(EmbeddedTzdb::shared()),
            source: ZoneDatabaseSource::Embedded,
        }
    }

    /// A zone pack in place of the embedded database.
    fn pack(pack: Arc<ZonePack>) -> Zones {
        Zones {
            provider: pack,
            source: ZoneDatabaseSource::Pack,
        }
    }
}

impl core::fmt::Debug for Context {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        out.debug_struct("Context")
            .field("profile", &self.profile())
            .field("settings_hash", &self.settings_hash().to_string())
            .field(
                "ephemeris",
                &self
                    .core
                    .provider
                    .as_ref()
                    .map(|p| p.capabilities().identity.name.clone()),
            )
            .finish_non_exhaustive()
    }
}

impl Context {
    /// A builder for a context.
    #[must_use]
    pub fn builder() -> ContextBuilder {
        ContextBuilder::default()
    }

    /// A context over a core and a locale state.
    fn of(core: Arc<Core>, state: State) -> Context {
        Context {
            core,
            intl: RefCell::new(state.intl),
            zones: RefCell::new(state.zones),
            geo: RefCell::new(state.geo),
            change_pack: RefCell::new(state.change_pack),
            sunrise_pack: RefCell::new(state.sunrise_pack),
            #[cfg(feature = "chart")]
            books: RefCell::new(state.books),
        }
    }

    /// This context's locale state as it stands, copied.
    fn state(&self) -> State {
        State {
            intl: self.intl.borrow().clone(),
            zones: self.zones.borrow().clone(),
            geo: self.geo.borrow().clone(),
            change_pack: self.change_pack.borrow().clone(),
            sunrise_pack: self.sunrise_pack.borrow().clone(),
            #[cfg(feature = "chart")]
            books: self.books.borrow().clone(),
        }
    }

    /// **Another context over this one's core**, for another thread or a
    /// second locale: the same settings, ephemeris, cache, layouts and
    /// dasha systems, shared and not copied, and a copy of the locale
    /// state as it stands — the locale, the packs, the zone database and
    /// the name books. What either changes from here on is its own.
    ///
    /// Far cheaper than building: nothing is resolved, opened or checked
    /// again, and the ephemeris's cache is the one both read.
    ///
    /// ```
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// use teistro::{Context, Ephemeris};
    ///
    /// let sdk = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
    /// let worker = sdk.fork();
    /// let hash = std::thread::spawn(move || worker.settings_hash()).join().map_err(|_| "a worker")?;
    /// assert_eq!(hash, sdk.settings_hash());
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn fork(&self) -> Context {
        Context::of(Arc::clone(&self.core), self.state())
    }

    /// This context **to share between threads**: a [`SharedContext`],
    /// which a server keeps in its state and asks for a context per
    /// request or per worker. It holds the locale state as it stands now.
    #[must_use]
    pub fn share(&self) -> SharedContext {
        SharedContext {
            core: Arc::clone(&self.core),
            state: Arc::new(self.state()),
        }
    }

    /// **This context under other settings**: the snapshot's settings and
    /// profile, in `locale` when one is named, over this context's
    /// ephemeris (behind the same cache), layouts, dasha systems, zone
    /// database, packs and name books. A change pack is kept while the
    /// settings read its sky and dropped when they read another. What re-runs a receipt and runs a
    /// dataset's study under the settings it was written under
    /// (`03-design/receipts-and-datasets.md` §1.4).
    ///
    /// The settings are held to their hash and checked for coherence as a
    /// build checks them, and to the ephemeris as a build holds them.
    /// Settings equal to this context's own keep this context's account of
    /// where each knob came from ([`Context::explain_settings`]); any
    /// others are a document's.
    ///
    /// ```
    /// use teistro::Context;
    /// use teistro::settings::{Profile, SettingsPatch, SettingsSnapshot};
    ///
    /// let sdk = Context::builder().build()?;
    /// let kp = Profile::shipped("kp-default").ok_or("a profile")?.resolve(&SettingsPatch::default())?;
    /// let derived = sdk.with_settings(&SettingsSnapshot::of(&kp), Some("en-Latn"))?;
    /// assert_eq!(derived.profile(), "kp-default");
    /// assert_eq!(derived.settings_hash(), kp.settings.hash());
    /// assert_eq!(sdk.profile(), teistro::settings::DEFAULT_PROFILE);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// What [`SettingsSnapshot::resolved`](teistro_core::settings::SettingsSnapshot::resolved) refuses; `UNSUPPORTED` at
    /// `settings.frame.siddhanta` or `settings.time.delta_t` when this
    /// context's ephemeris is a classical one opened for other values of
    /// them, which only a build can open again, and wherever a build
    /// refuses settings its ephemeris contradicts; a locale not loaded,
    /// at `locale`.
    pub fn with_settings(
        &self,
        snapshot: &teistro_core::settings::SettingsSnapshot,
        locale: Option<&str>,
    ) -> Result<Context, Error> {
        let mut resolved = snapshot.resolved()?;
        // This context's own settings handed back keep the layers that set
        // them here, so a receipt of `settings.explain` re-answers as it
        // was answered; other settings are a document's.
        let own = &self.core.settings;
        if resolved.settings == own.settings && resolved.profile == own.profile {
            resolved.origins = own.origins.clone();
        }
        // Under a consumer profile, a document handed back is held to its
        // locks as a patch is, and keeps the document it came from.
        if resolved.profile == own.profile && own.document.is_some() {
            own.locks
                .kept(&own.settings, &resolved.settings)
                .map_err(|e| e.under("settings"))?;
            resolved.locks = own.locks.clone();
            resolved.document.clone_from(&own.document);
        }
        self.with_resolved(resolved, locale)
    }

    /// **This context with a settings patch laid over its own settings**:
    /// the per-call override every binding's `withSettings` and the C
    /// ABI's `ts_context_derive` make. The patch is merged knob by knob
    /// as a profile's is ([`Settings::derived`]), the profile's id is
    /// kept, and the result is checked once; everything else is shared
    /// with this context as [`Context::with_settings`] shares it — the
    /// ephemeris behind the same cache, so nothing is opened, read or
    /// hashed again. This context is unchanged.
    ///
    /// ```
    /// use teistro::Context;
    /// use teistro::settings::{Node, SettingsPatch};
    ///
    /// let sdk = Context::builder().build()?;
    /// let mut patch = SettingsPatch::default();
    /// patch.frame.node = Some(Node::True);
    /// let derived = sdk.with_patch(&patch, None)?;
    /// assert_eq!(derived.settings().frame.node, Node::True);
    /// assert_eq!(derived.profile(), sdk.profile());
    /// assert_ne!(derived.settings_hash(), sdk.settings_hash());
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` naming the knob under `settings` when the merged
    /// settings break a coherence rule; what [`Context::with_settings`]
    /// refuses of the ephemeris and the locale.
    pub fn with_patch(
        &self,
        patch: &SettingsPatch,
        locale: Option<&str>,
    ) -> Result<Context, Error> {
        // The parent's resolution laid under the patch, so the derived
        // context's explanation keeps every layer and names the request
        // for the knobs the patch sets (`settings.explain`).
        let resolved = self.core.settings.derived(patch)?;
        self.with_resolved(resolved, locale)
    }

    /// [`Context::with_patch`] with the patch as its JSON, as a binding
    /// passes it: refused down to the knob, `settings.frame.nod`.
    ///
    /// ```
    /// use teistro::Context;
    ///
    /// let sdk = Context::builder().build()?;
    /// let mean = sdk.with_patch_json(r#"{"frame": {"node": "MEAN"}}"#, Some("en-Latn"))?;
    /// assert_eq!(mean.settings_json().contains(r#""node":"MEAN""#), true);
    /// let refused = sdk.with_patch_json(r#"{"frame": {"nod": "MEAN"}}"#, None).unwrap_err();
    /// assert_eq!(refused.field(), Some("settings.frame.nod"));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// What [`SettingsPatch::from_json`] refuses, and what
    /// [`Context::with_patch`] refuses.
    pub fn with_patch_json(&self, json: &str, locale: Option<&str>) -> Result<Context, Error> {
        self.with_patch(&SettingsPatch::from_json(json)?, locale)
    }

    /// **This context under settings already resolved**: what
    /// [`Context::with_settings`] and [`Context::with_patch`] come to, and
    /// what a server that resolved a call's profile and patch itself
    /// derives with. Give it settings from [`Settings::derived`],
    /// [`Profile::resolve`] or a snapshot, which have passed the
    /// coherence rules.
    ///
    /// ```
    /// use teistro::Context;
    /// use teistro::settings::{Profile, SettingsPatch};
    ///
    /// let sdk = Context::builder().build()?;
    /// let kp = Profile::named("kp-default")?;
    /// let resolved = kp.settings().derived(&SettingsPatch::default(), kp.id.clone())?;
    /// assert!(sdk.derives(&resolved.settings));
    /// assert_eq!(sdk.with_resolved(resolved, None)?.profile(), "kp-default");
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `UNSUPPORTED` at `settings.frame.siddhanta` or
    /// `settings.time.delta_t` when this context's ephemeris is a
    /// classical one opened for other values of them, which only a build
    /// can open again ([`Context::derives`] asks first), and wherever a
    /// build refuses settings its ephemeris contradicts; a locale not
    /// loaded, at `locale`.
    pub fn with_resolved(
        &self,
        resolved: Resolved,
        locale: Option<&str>,
    ) -> Result<Context, Error> {
        let mut settings = resolved;
        let delta_t = DeltaTModel::from_knob(settings.settings.time.delta_t).unwrap_or_default();
        if let Some(field) = self.reopened(&settings.settings, delta_t) {
            return Err(reopening(field));
        }
        let provider = self.core.provider.as_deref();
        astronomy_coherence(&mut settings, provider)?;
        let core = Core {
            settings,
            profiles: Arc::clone(&self.core.profiles),
            provider: self.core.provider.clone(),
            delta_t,
            months: LastMonth::default(),
            layouts: self.core.layouts.clone(),
            #[cfg(feature = "chart")]
            dashas: self.core.dashas.clone(),
        };
        let mut state = self.state();
        if let Some(tag) = locale {
            state
                .intl
                .set_locale(tag)
                .map(drop)
                .map_err(|e| crate::area::intl::refused_locale(&state.intl, tag, &e.to_string()))?;
        }
        // Other settings may be another sky, which a pack does not hold.
        // A context's own are not asked again.
        let held = state.change_pack.take();
        let sunrises = state.sunrise_pack.take();
        let derived = Context::of(Arc::new(core), state);
        let same = derived.settings_hash() == self.settings_hash();
        if let Some(pack) = held {
            if same || derived.reads_sky_of(&pack)? {
                *derived.change_pack.borrow_mut() = Some(pack);
            }
        }
        if let Some(pack) = sunrises {
            if same || derived.reads_sunrises_of(&pack)? {
                *derived.sunrise_pack.borrow_mut() = Some(pack);
            }
        }
        Ok(derived)
    }

    /// Whether a context under `settings` can be **derived** from this one
    /// rather than built: always, unless this context's ephemeris is a
    /// classical one, which is opened for its `frame.siddhanta` and
    /// `time.delta_t`, and `settings` name others. A server deriving one
    /// context per call asks this to know when it must build instead.
    ///
    /// ```
    /// use teistro::{Context, Ephemeris};
    /// use teistro::settings::Profile;
    ///
    /// let text = Context::builder().ephemeris([Ephemeris::SuryaSiddhanta]).build()?;
    /// let committee = Profile::named("nepali-committee")?.settings();
    /// assert!(!text.derives(&committee));
    /// assert!(text.derives(text.settings()));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn derives(&self, settings: &Settings) -> bool {
        let delta_t = DeltaTModel::from_knob(settings.time.delta_t).unwrap_or_default();
        self.reopened(settings, delta_t).is_none()
    }

    /// The knob `settings` would need this context's ephemeris opened
    /// again for, if any.
    fn reopened(&self, settings: &Settings, delta_t: DeltaTModel) -> Option<&'static str> {
        let classical = self
            .core
            .provider
            .as_deref()
            .is_some_and(|p| p.capabilities().astronomy == Astronomy::Classical);
        if !classical {
            None
        } else if settings.frame.siddhanta != self.settings().frame.siddhanta {
            Some("settings.frame.siddhanta")
        } else if delta_t != self.core.delta_t {
            Some("settings.time.delta_t")
        } else {
            None
        }
    }

    /// The resolved settings, every knob as this context will use it.
    #[must_use]
    pub fn settings(&self) -> &Settings {
        &self.core.settings.settings
    }

    /// The profile the settings were resolved from.
    #[must_use]
    pub fn profile(&self) -> &str {
        self.core.settings.profile.as_str()
    }

    /// The consumer profile's document the settings were resolved from,
    /// its id, version and hash; `None` under a shipped profile. Every
    /// answer's provenance carries it as the `profile.document`
    /// convention.
    ///
    /// ```
    /// use teistro::Context;
    ///
    /// let ours = Context::builder()
    ///     .profiles_json(r#"[{"schema": 1, "id": "house", "version": 4,
    ///         "extends": "nepali-drik", "mark": "VERIFIED", "locks": ["frame"]}]"#)
    ///     .profile("house")
    ///     .build()?;
    /// assert_eq!(ours.profile(), "house");
    /// assert_eq!(ours.profile_document().map(|d| d.version), Some(4));
    /// assert!(Context::builder().build()?.profile_document().is_none());
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn profile_document(&self) -> Option<&ProfileDocument> {
        self.core.settings.document.as_ref()
    }

    /// The consumer's own profiles this context was built with, by id.
    #[must_use]
    pub fn consumer_profiles(&self) -> &ConsumerProfiles {
        &self.core.profiles
    }

    /// **A consumer profile's document checked** over this context's
    /// profiles, which it may extend: its id, version, hash, canonical
    /// text and the settings hash it resolves to, or the refusal a build
    /// would give, named under `profile`. Nothing is built.
    ///
    /// ```
    /// use teistro::Context;
    ///
    /// let sdk = Context::builder().build()?;
    /// let checked = sdk.check_profile(
    ///     r#"{"schema": 1, "id": "house", "version": 1, "extends": "nepali-drik", "mark": "VERIFIED"}"#,
    /// )?;
    /// assert_eq!(checked.id.as_str(), "house");
    /// let refused = sdk.check_profile(r#"{"schema": 1, "id": "nepali-drik", "version": 1,
    ///     "extends": "nepali-drik", "mark": "VERIFIED"}"#).unwrap_err();
    /// assert_eq!(refused.field(), Some("profile.id"));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// What [`ConsumerProfiles::check`] refuses.
    pub fn check_profile(&self, json: &str) -> Result<ProfileChecked, Error> {
        self.core.profiles.check(json)
    }

    /// The canonical settings document: the JSON the hash is taken of,
    /// and what a consumer stores beside a chart so it can be recomputed.
    ///
    /// Canonical, so two contexts that compute the same numbers write
    /// the same bytes — which is what makes the hash a cache key.
    #[must_use]
    pub fn settings_json(&self) -> String {
        self.core.settings.settings.canonical_json()
    }

    /// The SHA-256 of the canonical settings document: the
    /// `settings_hash` every result's provenance carries, and the cache
    /// key two contexts share when they compute the same numbers.
    ///
    /// The core's own `Hash`, not thirty-two bytes: it knows how to
    /// write itself as hex, and a second type with the same invariant
    /// would be a type with no new one (ADR-0023).
    #[must_use]
    pub fn settings_hash(&self) -> Hash {
        self.core.settings.settings.hash()
    }

    /// The zone database this context reads: the embedded one, or the
    /// pack that replaced it.
    #[must_use]
    pub fn zones(&self) -> Arc<dyn TimeZoneProvider> {
        Arc::clone(&self.zones.borrow().provider)
    }

    /// Which database this context reads, for `sdk.time`.
    pub(crate) fn zone_database(&self) -> ZoneDatabase {
        let zones = self.zones.borrow();
        ZoneDatabase {
            source: zones.source,
            version: zones.provider.version().to_string(),
            zones: zones.provider.zones().len(),
            bundled: EmbeddedTzdb::bundled_version().to_string(),
        }
    }

    /// Replaces the zone database, for every answer from here on: a
    /// message's `timeZone` reads the one a resolution reads.
    #[cfg(feature = "signed-packs")]
    pub(crate) fn install_zones(&self, pack: ZonePack) {
        let zones = Zones::pack(Arc::new(pack));
        self.intl
            .borrow_mut()
            .set_time_zones(Arc::clone(&zones.provider));
        *self.zones.borrow_mut() = zones;
    }

    /// The lunar month this context's almanac starts from.
    pub(crate) fn last_month(&self) -> &LastMonth {
        &self.core.months
    }

    /// The change pack this context's almanac reads, when it has one.
    pub(crate) fn change_pack(&self) -> Option<Arc<ChangePack>> {
        self.change_pack.borrow().clone()
    }

    /// Whether a pack was written over the sky this context reads.
    fn reads_sky_of(&self, pack: &ChangePack) -> Result<bool, Error> {
        self.almanac()
            .with_utc_almanac(|almanac| Ok(almanac.sky()? == pack.sky()))
    }

    /// Puts a change pack under the almanac, for every answer from here on.
    /// One of another sky is refused rather than kept unread, since an
    /// application would find that only by its slowness.
    #[cfg(feature = "change-packs")]
    pub(crate) fn install_change_pack(&self, pack: Arc<ChangePack>) -> Result<(), Error> {
        if !self.reads_sky_of(&pack)? {
            return Err(Error::invalid_arg(
                "the change pack is of another sky: another ephemeris or data release, calculation version, frame or time settings than this context's",
            )
            .with_field("sky"));
        }
        *self.change_pack.borrow_mut() = Some(pack);
        Ok(())
    }

    /// The sunrise pack this context's solar models read, when it has one.
    pub(crate) fn sunrise_pack(&self) -> Option<Arc<SunrisePack>> {
        self.sunrise_pack.borrow().clone()
    }

    /// Whether a pack was written over the sky and horizon this context's
    /// sunrises are read in.
    fn reads_sunrises_of(&self, pack: &SunrisePack) -> Result<bool, Error> {
        self.almanac()
            .with_utc_almanac(|almanac| Ok(almanac.sunrise_sky() == pack.sky()))
    }

    /// Puts a sunrise pack under every solar model from here on, or refuses
    /// one of another sky or horizon, as [`Context::install_change_pack`].
    #[cfg(feature = "sunrise-packs")]
    pub(crate) fn install_sunrise_pack(&self, pack: Arc<SunrisePack>) -> Result<(), Error> {
        if !self.reads_sunrises_of(&pack)? {
            return Err(Error::invalid_arg(
                "the sunrise pack is of another sky: another ephemeris or data release, calculation version, sunrise convention, horizon, frame or time settings than this context's",
            )
            .with_field("sky"));
        }
        *self.sunrise_pack.borrow_mut() = Some(pack);
        Ok(())
    }

    /// The geo provider this context resolves places through, when it has
    /// one.
    pub(crate) fn geo_provider(&self) -> Option<Arc<dyn GeoProvider>> {
        self.geo.borrow().clone()
    }

    /// Replaces the geo provider, for every resolution from here on.
    pub(crate) fn install_geo(&self, provider: Arc<dyn GeoProvider>) {
        *self.geo.borrow_mut() = Some(provider);
    }

    /// The ephemeris this context computes positions with, when it has
    /// one.
    #[must_use]
    pub fn ephemeris(&self) -> Option<&dyn EphemerisProvider> {
        self.core.provider.as_deref()
    }

    /// The resolved settings **whole**: the knobs, the warnings the
    /// coherence rules raised, and the profile they came from.
    ///
    /// [`Context::settings`] is the knobs alone, which is what most
    /// callers want; this is what the chart founder and a consumer
    /// auditing a resolution want.
    #[must_use]
    pub fn resolved(&self) -> &Resolved {
        &self.core.settings
    }

    /// **Why each knob has its value** (`settings.explain`,
    /// `03-design/settings-and-profiles.md` §3.5): the knobs `asked`
    /// names, every one when it names none, each with its value, the
    /// layer that set it (the root, the shipped profile, the context's
    /// patch or a per-call patch), the source that profile cites for it,
    /// what it moves and its effect note in this context's locale.
    ///
    /// ```
    /// use teistro::Context;
    /// use teistro::settings::{Layer, SettingsQuery};
    ///
    /// let sdk = Context::builder().profile("nepali-drik").build()?;
    /// let explained = sdk.explain_settings(&SettingsQuery::default())?;
    /// // A shipped profile cites every knob.
    /// assert!(explained.knobs.iter().all(|knob| knob.citation.is_some()));
    /// let node = sdk.with_patch_json(r#"{"frame": {"node": "MEAN"}}"#, None)?;
    /// let asked = SettingsQuery::from_json(r#"{"knobs": ["frame.node"]}"#)?;
    /// let explained = node.explain_settings(&asked)?;
    /// assert_eq!(explained.knobs[0].layer, Layer::Request);
    /// assert!(explained.knobs[0].effect.contains("Rahu"));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` at `knobs[i]` for an entry that names no group or
    /// knob.
    pub fn explain_settings(&self, asked: &SettingsQuery) -> Result<SettingsExplained, Error> {
        let intl = self.locale_engine();
        self.core
            .settings
            .explained(asked, &|key| intl.render(key, &Params::new()).text)
    }

    /// **Where two contexts' settings part** (`settings.diff`): each knob
    /// `asked` names, every one when it names none, on which this
    /// context's settings and `other`'s differ, both values beside what
    /// the knob moves and its effect note in this context's locale.
    ///
    /// ```
    /// use teistro::Context;
    /// use teistro::settings::{Moves, SettingsQuery};
    ///
    /// let committee = Context::builder().profile("nepali-committee").build()?;
    /// let drik = Context::builder().profile("nepali-drik").build()?;
    /// let diff = committee.diff_settings(&drik, &SettingsQuery::default())?;
    /// let siddhanta = diff.knobs.iter().find(|knob| knob.knob == "frame.siddhanta").expect("they part on it");
    /// assert_eq!(siddhanta.moves, Moves::Sky);
    /// assert!(committee.diff_settings(&committee, &SettingsQuery::default())?.knobs.is_empty());
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` at `knobs[i]` for an entry that names no group or
    /// knob.
    pub fn diff_settings(
        &self,
        other: &Context,
        asked: &SettingsQuery,
    ) -> Result<SettingsDiff, Error> {
        let intl = self.locale_engine();
        self.core
            .settings
            .diff(&other.core.settings, asked, &|key| {
                intl.render(key, &Params::new()).text
            })
    }

    /// The locale engine itself, for a render.
    ///
    /// **Not `intl()`**, and the name matters: `intl` is an *area* in
    /// every other binding — `sdk.intl.render`, `sdk.intl.entity` and
    /// five more — so a root accessor of that name would be an operation
    /// the other three do not have, and `check-areas` holds the four to
    /// one list. The area is the next increment; these two are what a
    /// consumer uses until it lands, and may become private when it
    /// does.
    #[must_use]
    pub fn locale_engine(&self) -> Ref<'_, Intl> {
        self.intl.borrow()
    }

    /// The locale engine, to change the locale or load a pack. See
    /// [`Context::locale_engine`] for why it is not called `intl_mut`.
    #[must_use]
    pub fn locale_engine_mut(&self) -> RefMut<'_, Intl> {
        self.intl.borrow_mut()
    }

    /// Dates in the calendars the SDK carries, and the arithmetic over
    /// them.
    ///
    /// An **area**: a value you can hold, borrowing this context and
    /// unable to outlive it, which is what `sdk.calendar` is in the
    /// other three bindings (`03-design/surface-areas.md`).
    #[must_use]
    pub fn calendar(&self) -> CalendarArea<'_> {
        CalendarArea::of(self)
    }

    /// Civil times to instants and back, the time scales, and ΔT.
    #[must_use]
    pub fn time(&self) -> TimeArea<'_> {
        TimeArea::of(self)
    }

    /// **Positions**: a grid of instants by bodies, in the frame asked
    /// for, with every step the SDK applied to get there.
    ///
    /// A root operation and not an area's, because an operation whose
    /// name is its own area's name is one — nobody writes
    /// `sdk.positions.positions` (`03-design/surface-areas.md`).
    ///
    /// The answer is the astronomy crate's own `Completed`: a Rust
    /// consumer reads `JulianDay` and `Longitude` off it, where every
    /// other binding decodes a result blob to get the same numbers back
    /// as doubles. It comes in the same envelope as a chart's, stamped
    /// with what computed it, so a stored grid says which provider and
    /// which data answered.
    ///
    /// An instant outside the provider's coverage is not an error: its
    /// cells are `OutOfRange` and the rest of the grid is answered, and
    /// the provider is never asked for it.
    ///
    /// # Errors
    ///
    /// A context with no ephemeris, a frame the provider refuses and the
    /// SDK cannot complete, or the provider's own refusal, which crosses
    /// back as itself.
    pub fn positions(&self, request: &PositionRequest<'_>) -> Result<Envelope<Completed>, Error> {
        let completed = self.completion()?.positions(request).map_err(Error::from)?;
        let provenance = self.positions_provenance(request, &completed);
        Ok(Envelope::new(completed, provenance))
    }

    /// The completion a positions answer is made through: this context's
    /// ephemeris, override policy and Delta T model, with the speeds it
    /// reports derived from the places it reports
    /// ([`Completion::deriving_speeds`]). One place, so the façade and the
    /// C boundary's `ts_positions` cannot complete a grid two ways.
    ///
    /// # Errors
    ///
    /// A context with no ephemeris.
    pub fn completion(&self) -> Result<Completion<'_, dyn EphemerisProvider>, Error> {
        let provider = self.core.provider.as_deref().ok_or_else(no_ephemeris)?;
        Ok(self.completion_over(provider).deriving_speeds())
    }

    /// The precession every SDK step precesses by: `frame.precession`.
    ///
    /// # Errors
    ///
    /// `UNSUPPORTED` for a model the SDK's steps do not implement.
    pub(crate) fn precession(&self) -> Result<PrecessionModel, Error> {
        PrecessionModel::of_setting(self.settings().frame.precession)
    }

    /// The frame completion over a provider under this context: its
    /// override policy, Delta T and models (`frame.precession`,
    /// `frame.nutation`, `frame.frame_bias`, `time.sidereal_time`). Every
    /// area builds its completion here, so no area asks the provider under
    /// models other than the context's.
    pub(crate) fn completion_over<'p, P: EphemerisProvider + ?Sized>(
        &self,
        provider: &'p P,
    ) -> Completion<'p, P> {
        Completion::new(
            provider,
            self.settings().provider.overrides,
            self.core.delta_t,
        )
        .with_models(Models::of(self.settings()))
    }

    /// The provenance [`Context::positions`] stamps its answer with: this
    /// context's settings and profile, the request's hash, the provider's
    /// identity with the frame it answered in and the steps applied, the
    /// time scales' tables, and the hash of the columns.
    ///
    /// Public for a caller that completes a request itself and wants the
    /// answer stamped as this context would stamp it — which is what the C
    /// boundary does, since it reads a provider's own error code on the
    /// way that this façade's `Error` does not carry. A context with no
    /// ephemeris stamps the provider as unnamed.
    #[must_use]
    pub fn positions_provenance(
        &self,
        request: &PositionRequest<'_>,
        completed: &Completed,
    ) -> Provenance {
        let mut provenance = self.stamped(
            content_hash(&RequestRecord::of(request)),
            completed.columns.frame,
            completed.step_keys(),
        );
        provenance.content_hash = content_hash(&completed.columns);
        // Delta T at the grid's first instant, when the grid is civil time.
        if let (Ok(completion), TimeScale::Ut1, Some(first)) =
            (self.completion(), request.scale, request.jds.first())
        {
            completion.stamp_time(&mut provenance.time, JulianDay::<Ut1>::try_new(*first).ok());
        }
        provenance
    }

    /// The provenance an answer of this context is stamped with before
    /// its value is sealed: the settings and profile, the input's hash,
    /// the provider's identity with the frame it answered in and the steps
    /// applied, and the time scales' tables. One place, so that every
    /// answer names its sources the same way.
    pub(crate) fn stamped(&self, input_hash: Hash, frame: Frame, steps: Vec<String>) -> Provenance {
        let mut provenance = self.core.settings.provenance(
            Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version::new(0, 0, 0)),
            input_hash,
        );
        if let Some(provider) = self.core.provider.as_deref() {
            provenance.provider = provider.capabilities().identity.stamp(frame, steps);
        }
        provenance.time.delta_t_model = self.core.delta_t.key().to_string();
        provenance.time.models = Some(Models::of(self.settings()).key());
        provenance.time.leap_table = teistro_time::leap::version().to_string();
        provenance.time.tzdb_version = self.zones.borrow().provider.version().to_string();
        provenance.packs = self.pack_stamps(provenance.catalogue_version);
        provenance
    }

    /// Each pack loaded at run time, as an answer's provenance names it
    /// (ADR-0020): what shaped the words an answer may say. The embedded
    /// locales are named by the SDK's own version and are not listed. A
    /// pack built for another catalogue is refused at load, so the
    /// catalogue version the context reads under is the pack's.
    pub(crate) fn pack_stamps(&self, catalogue_version: u32) -> Vec<PackStamp> {
        let version = catalogue_version.to_string();
        self.locale_engine()
            .loaded()
            .iter()
            .filter_map(|loaded| {
                // The loader writes the digest it computed as hex, so one
                // that does not read back is a defect, not a pack.
                let hash = Hash::from_hex(&loaded.sha256);
                debug_assert!(hash.is_some(), "a pack digest that is not hex");
                Some(PackStamp {
                    id: format!("{}/{}", loaded.locale, loaded.namespaces.join(",")),
                    version: version.clone(),
                    hash: hash?,
                })
            })
            .collect()
    }

    /// The locale engine: a message, an entity's forms,
    /// transliteration, and a pack loaded at run time.
    #[must_use]
    pub fn intl(&self) -> IntlArea<'_> {
        IntlArea::of(self)
    }

    /// A chart founded from a birth record, and a batch of them founded
    /// in one crossing.
    #[cfg(feature = "chart")]
    #[must_use]
    pub fn chart(&self) -> ChartArea<'_> {
        ChartArea::of(self)
    }

    /// What a reading says, as a narrative plan of message keys and
    /// slots, which [`Context::intl`] renders in any locale.
    #[cfg(feature = "chart")]
    #[must_use]
    pub fn interpret(&self) -> InterpretArea<'_> {
        InterpretArea::of(self)
    }

    /// A panchanga: the five limbs of a day and its periods, for a day
    /// or a run of them.
    #[must_use]
    pub fn almanac(&self) -> AlmanacArea<'_> {
        AlmanacArea::of_context(self)
    }

    /// What a text claims of the time, each claim held, contradicted or
    /// unread, against what the almanac computes at an instant and a
    /// place.
    #[must_use]
    pub fn verify(&self) -> VerifyArea<'_> {
        VerifyArea::of(self)
    }

    /// The naming of a child (nāmakaraṇa): the syllables a pada names a
    /// child by, a name read and checked, the names a birth gives, and a
    /// consumer's name book.
    #[cfg(feature = "chart")]
    #[must_use]
    pub fn naming(&self) -> NamingArea<'_> {
        NamingArea::new(self)
    }

    /// The name book loaded under `id`, when one is.
    #[cfg(feature = "chart")]
    pub(crate) fn book(&self, id: BookId) -> Option<Arc<NameBook>> {
        self.books.borrow().get(&id).cloned()
    }

    /// Keeps a loaded book under its id; the same book loaded again is
    /// the one already kept.
    #[cfg(feature = "chart")]
    pub(crate) fn keep_book(&self, book: NameBook) -> Arc<NameBook> {
        Arc::clone(
            self.books
                .borrow_mut()
                .entry(book.id())
                .or_insert_with(|| Arc::new(book)),
        )
    }

    /// What matches without a chart: two names, star to star.
    #[cfg(feature = "chart")]
    #[must_use]
    pub fn matching(&self) -> MatchingArea<'_> {
        MatchingArea::of(self)
    }

    /// What a name and a birth date say under numerology's two systems.
    #[cfg(feature = "numerology")]
    #[must_use]
    pub fn numerology(&self) -> NumerologyArea<'_> {
        NumerologyArea::of(self)
    }

    /// Counts and permutation tests over a batch of births: how often each
    /// rule of a set holds in each group, whether groups differ, whether
    /// rules are delivered at life events more than chance, and whether a
    /// sample departs from its own recombined population.
    #[cfg(feature = "research")]
    #[must_use]
    pub fn research(&self) -> ResearchArea<'_> {
        ResearchArea::of(self)
    }

    /// The operations your **ephemeris** brings with it, beyond the ones
    /// the SDK names.
    #[must_use]
    pub fn engine(&self) -> EngineArea<'_> {
        EngineArea::of(self)
    }

    /// A place resolved through the geo provider: its zone, ground height
    /// and admin codes (`03-design/geo-port.md`).
    #[must_use]
    pub fn geo(&self) -> GeoArea<'_> {
        GeoArea::of(self)
    }

    /// A catalogue key to its packed id and back.
    #[must_use]
    pub fn keys(&self) -> KeysArea<'_> {
        KeysArea::of(self)
    }

    /// The canonical frame, and packing one to carry it.
    #[must_use]
    pub fn frame(&self) -> FrameArea<'_> {
        FrameArea::of(self)
    }

    /// The ΔT model the settings chose.
    ///
    /// Declared rather than hidden: a choice the SDK makes on a
    /// consumer's behalf is a knob or is at least answerable, which is
    /// the "no dead ends" brief's rule.
    #[must_use]
    pub fn delta_t(&self) -> DeltaTModel {
        self.core.delta_t
    }

    /// The layouts this context can draw a chart in: the shipped ones, then
    /// any the builder was given.
    #[must_use]
    pub fn layouts(&self) -> &Layouts {
        &self.core.layouts
    }

    /// The dasha systems a consumer registered with this context, beside the
    /// ones the catalogue has.
    #[cfg(feature = "chart")]
    #[must_use]
    pub fn dashas(&self) -> &DashaSystems {
        &self.core.dashas
    }
}

/// The profile [`ContextBuilder::nepal_official`] resolves: the Nepali
/// committee's.
pub const NEPAL_OFFICIAL_PROFILE: &str = "nepali-committee";

/// A context under construction.
///
/// A builder rather than an options struct for two reasons the project
/// already holds: a constructor that cannot be half-built (ADR-0023),
/// and a `build` that can answer with **what it resolved** rather than
/// leaving a consumer to ask — the "no dead ends" brief's *what was
/// applied is reported*.
#[derive(Default)]
pub struct ContextBuilder {
    profile: Option<String>,
    profiles: Option<ConsumerProfiles>,
    profiles_json: Option<String>,
    settings_json: Option<String>,
    locale: Option<String>,
    chain: Option<Vec<Ephemeris>>,
    wrap: Option<Wrap>,
    layouts: Vec<Layout>,
    zones: Option<Zones>,
    geo: Option<Arc<dyn GeoProvider>>,
    #[cfg(feature = "change-packs")]
    change_pack: Option<Arc<ChangePack>>,
    #[cfg(feature = "sunrise-packs")]
    sunrise_pack: Option<Arc<SunrisePack>>,
    #[cfg(feature = "chart")]
    dashas: Vec<DashaDefinition>,
}

/// What [`ContextBuilder::wrapping`] lays over the opened provider.
type Wrap = Box<dyn FnOnce(Box<dyn EphemerisProvider>) -> Box<dyn EphemerisProvider>>;

impl core::fmt::Debug for ContextBuilder {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        out.debug_struct("ContextBuilder")
            .field("profile", &self.profile)
            .field("locale", &self.locale)
            .field("ephemeris", &self.chain)
            .field("wrapped", &self.wrap.is_some())
            .field(
                "geo",
                &self.geo.as_ref().map(|geo| geo.source().name.clone()),
            )
            .finish_non_exhaustive()
    }
}

impl ContextBuilder {
    /// A chart layout of the consumer's own, a regional chart the SDK does
    /// not ship, to draw in beside the shipped ones (ADR-0026 §1).
    ///
    /// Checked when the context is built, by the same rules a shipped layout
    /// passes; a key the SDK ships is refused, so a layout is added and never
    /// replaced.
    #[must_use]
    pub fn layout(mut self, layout: Layout) -> ContextBuilder {
        self.layouts.push(layout);
        self
    }

    /// A nakshatra-seeded dasha system of the consumer's own, asked for by
    /// the id [`keys`](crate::Context::keys) gives its key
    /// (`dasha_system.ACME_SAPTAKA`) like any catalogued system.
    ///
    /// Checked when the context is built, by the rules a shipped row passes,
    /// and refused by its place and field (`dashas[0].span`); a key the
    /// catalogue has is refused, so a system is added and never replaced
    /// (`03-design/dasha-kernels.md`, "A consumer's own system").
    #[cfg(feature = "chart")]
    #[must_use]
    pub fn dasha_system(mut self, definition: impl Into<DashaDefinition>) -> ContextBuilder {
        self.dashas.push(definition.into());
        self
    }

    /// A zone pack this context reads in place of the embedded database
    /// (`03-design/zone-packs.md`). Shared, so a worker's context takes the
    /// pack one thread verified and read.
    ///
    /// ```
    /// use std::sync::Arc;
    /// use teistro::{Context, ZonePack};
    ///
    /// let utc = jiff_tzdb::get("UTC").ok_or("a zone")?.1;
    /// let pack = Arc::new(ZonePack::from_bytes(&ZonePack::write("2026f", [("UTC", utc)]))?);
    /// let sdk = Context::builder().zones(pack).build()?;
    /// assert_eq!(sdk.time().zone_database().version, "2026f");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn zones(mut self, pack: Arc<ZonePack>) -> ContextBuilder {
        self.zones = Some(Zones::pack(pack));
        self
    }

    /// A change pack this context's almanac reads its days from
    /// (`03-design/change-packs.md`), checked when the context is built.
    /// Shared, so a worker's context takes the pack one thread verified and
    /// read.
    ///
    /// ```
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// use std::sync::Arc;
    /// use teistro::{Context, Ephemeris, Interval};
    ///
    /// let sdk = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
    /// let pack = Arc::new(sdk.almanac().write_change_pack(Interval::literal(2_460_310.5, 2_460_340.5))?);
    /// let reader = Context::builder().ephemeris([Ephemeris::Builtin]).change_pack(Arc::clone(&pack)).build()?;
    /// assert_eq!(reader.almanac().change_pack().map(|held| held.hash), Some(pack.hash()));
    /// # }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[cfg(feature = "change-packs")]
    #[must_use]
    pub fn change_pack(mut self, pack: Arc<ChangePack>) -> ContextBuilder {
        self.change_pack = Some(pack);
        self
    }

    /// A sunrise pack this context reads its places' sunrises from
    /// (`03-design/sunrise-packs.md`), checked when the context is built and
    /// shared as [`ContextBuilder::change_pack`]'s is.
    ///
    /// ```
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// use std::sync::Arc;
    /// use teistro::catalogue::Calendar;
    /// use teistro::quantity::{Altitude, Latitude, Longitude, Place};
    /// use teistro::{CalendarDate, Context, Ephemeris};
    ///
    /// let kathmandu = Place::new(Latitude::try_new(27.7172)?, Longitude::try_new(85.324)?, Altitude::try_new(1300.0)?);
    /// let day = |day| CalendarDate::defined(Calendar::Gregorian, 2026, 1, day);
    /// let sdk = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
    /// let pack = Arc::new(sdk.almanac().write_sunrise_pack(&[kathmandu], &day(1), &day(9))?);
    /// let reader = Context::builder().ephemeris([Ephemeris::Builtin]).sunrise_pack(Arc::clone(&pack)).build()?;
    /// assert_eq!(reader.almanac().sunrise_pack().map(|held| held.hash), Some(pack.hash()));
    /// # }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[cfg(feature = "sunrise-packs")]
    #[must_use]
    pub fn sunrise_pack(mut self, pack: Arc<SunrisePack>) -> ContextBuilder {
        self.sunrise_pack = Some(pack);
        self
    }

    /// Any zone database in place of the embedded one: a provider the
    /// application holds, such as the rules a geo provider's data carries
    /// ([`GeoProvider::time_zones`]), so a place it resolves is reckoned by
    /// the tzdb release that data names. `sdk.time` reports it as
    /// [`ZoneDatabaseSource::Provider`] with the provider's version. It and
    /// [`ContextBuilder::zones`] each replace what the other set.
    ///
    /// ```
    /// use std::sync::Arc;
    /// use teistro::{Context, FixedZone, UtcOffset, ZoneDatabaseSource};
    ///
    /// let nepal = FixedZone::new("Asia/Kathmandu", UtcOffset::literal(5, 45, 0));
    /// let sdk = Context::builder().time_zones(Arc::new(nepal)).build()?;
    /// let database = sdk.time().zone_database();
    /// assert_eq!(database.source, ZoneDatabaseSource::Provider);
    /// assert_eq!((database.version.as_str(), database.zones), ("fixed", 1));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn time_zones(mut self, provider: Arc<dyn TimeZoneProvider>) -> ContextBuilder {
        self.zones = Some(Zones {
            provider,
            source: ZoneDatabaseSource::Provider,
        });
        self
    }

    /// A geo provider a caller resolves places through
    /// ([`Context::geo`]): never consulted on its own, so a context with
    /// one answers every other question as one without
    /// (`03-design/geo-port.md`).
    ///
    /// ```
    /// use std::sync::Arc;
    /// use teistro::{Context, GeoTable, PlaceRequest};
    ///
    /// let table = GeoTable::from_json(r#"{"source": {"name": "places", "version": "1", "dataVersion": "2026.11.0", "tzdb": null},
    ///     "areas": [{"south": 26.3, "west": 80.0, "north": 30.5, "east": 88.2, "zone": "Asia/Kathmandu"}]}"#)?;
    /// let sdk = Context::builder().geo(Arc::new(table)).build()?;
    /// let place = sdk.geo().resolve(&PlaceRequest { latitude_deg: 27.7172, longitude_deg: 85.324 })?;
    /// assert_eq!(place.zone.as_deref(), Some("Asia/Kathmandu"));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn geo(mut self, provider: Arc<dyn GeoProvider>) -> ContextBuilder {
        self.geo = Some(provider);
        self
    }

    /// The profile to resolve the settings from: a shipped one, by id or
    /// alias, or one of [`ContextBuilder::profiles`] by its id.
    #[must_use]
    pub fn profile(mut self, id: impl Into<String>) -> ContextBuilder {
        self.profile = Some(id.into());
        self
    }

    /// **The consumer's own profiles** (design §3.5): documents laid over
    /// a shipped profile, each with its version, citations, mark and
    /// locks, that [`ContextBuilder::profile`] names by id as it names a
    /// shipped one. Checked together, and against the coherence rules,
    /// when the context is built.
    #[must_use]
    pub fn profiles(mut self, profiles: ConsumerProfiles) -> ContextBuilder {
        self.profiles = Some(profiles);
        self
    }

    /// [`ContextBuilder::profiles`] as a JSON array of documents, as a
    /// binding passes them: refused down to the field,
    /// `profiles[0].patch.frame.nod`.
    ///
    /// ```
    /// use teistro::Context;
    ///
    /// let refused = Context::builder()
    ///     .profiles_json(r#"[{"schema": 1, "id": "house", "version": 1,
    ///         "extends": "nepali-drik", "mark": "VERIFIED", "patch": {"frame": {"nod": "TRUE"}}}]"#)
    ///     .build()
    ///     .unwrap_err();
    /// assert_eq!(refused.field(), Some("profiles[0].patch.frame.nod"));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn profiles_json(mut self, json: impl Into<String>) -> ContextBuilder {
        self.profiles_json = Some(json.into());
        self
    }

    /// A JSON settings patch over the profile: an object whose groups
    /// and knobs are the settings document's, every one optional.
    #[must_use]
    pub fn settings_json(mut self, json: impl Into<String>) -> ContextBuilder {
        self.settings_json = Some(json.into());
        self
    }

    /// The locale every render resolves from.
    #[must_use]
    pub fn locale(mut self, tag: impl Into<String>) -> ContextBuilder {
        self.locale = Some(tag.into());
        self
    }

    /// Which ephemeris to compute with, or an **ordered chain** of them
    /// tried in order (ADR-0029).
    ///
    /// Nothing is silent: a context asked for an engine and quietly
    /// given a fallback is what the chain refuses, and when no entry
    /// opens the refusal names each one that failed.
    #[must_use]
    pub fn ephemeris(mut self, chain: impl IntoIterator<Item = Ephemeris>) -> ContextBuilder {
        self.chain = Some(chain.into_iter().collect());
        self
    }

    /// **Nepal's official days**: the Nepali committee's reckoning, the
    /// setup the committee's own panchanga is computed by. The profile is
    /// [`NEPAL_OFFICIAL_PROFILE`] and the chain the Surya Siddhanta, then
    /// `modern`: the text reckons the tithi, nakshatra and yoga with the
    /// committee's bija, and the first of `modern` that opens gives the
    /// day's sunrise and the outer planets. With none, the sunrise is the
    /// built-in ephemeris's.
    ///
    /// ```
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// use teistro::{Context, NEPAL_OFFICIAL_PROFILE};
    ///
    /// // An app passes its engine's adapter, `Ephemeris::Provider(engine)`.
    /// let official = Context::builder().nepal_official([]).build()?;
    /// assert_eq!(official.profile(), NEPAL_OFFICIAL_PROFILE);
    /// # }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn nepal_official(self, modern: impl IntoIterator<Item = Ephemeris>) -> ContextBuilder {
        self.profile(NEPAL_OFFICIAL_PROFILE)
            .ephemeris(core::iter::once(Ephemeris::SuryaSiddhanta).chain(modern))
    }

    /// A provider of the caller's own laid over the one the chain opens,
    /// behind the context's cache: one that counts, logs or stops what an
    /// engine is asked. Whichever entry opened, under whatever the
    /// settings name, `wrap` receives it, so a wrapper never has to open
    /// an engine itself; it must forward every method it does not change.
    ///
    /// ```
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// use std::sync::Arc;
    /// use std::sync::atomic::{AtomicBool, Ordering};
    /// use teistro::{Context, Ephemeris};
    /// use teistro_port_ephemeris::{CountingProvider, EphemerisProvider};
    ///
    /// let wrapped = Arc::new(AtomicBool::new(false));
    /// let seen = Arc::clone(&wrapped);
    /// let context = Context::builder()
    ///     .ephemeris([Ephemeris::Builtin])
    ///     .wrapping(move |opened| -> Box<dyn EphemerisProvider> {
    ///         seen.store(true, Ordering::Relaxed);
    ///         Box::new(CountingProvider::new(opened))
    ///     })
    ///     .build()?;
    /// assert!(wrapped.load(Ordering::Relaxed) && context.ephemeris().is_some());
    /// # }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn wrapping(
        mut self,
        wrap: impl FnOnce(Box<dyn EphemerisProvider>) -> Box<dyn EphemerisProvider> + 'static,
    ) -> ContextBuilder {
        self.wrap = Some(Box::new(wrap));
        self
    }

    /// The context, or the refusal that says why there is none.
    ///
    /// # Errors
    ///
    /// An unknown profile, a patch that does not parse or contradicts
    /// the profile, an unknown locale, or an ephemeris chain where
    /// nothing opened.
    pub fn build(self) -> Result<Context, Error> {
        let id = self.profile.as_deref().unwrap_or(DEFAULT_PROFILE);
        let profiles = match (self.profiles, self.profiles_json.as_deref()) {
            (Some(_), Some(_)) => {
                return Err(Error::invalid_arg(
                    "the consumer profiles are given twice, as values and as JSON; give them once",
                )
                .with_field("profiles"));
            }
            (Some(profiles), None) => profiles,
            (None, Some(json)) => ConsumerProfiles::from_json(json)?,
            (None, None) => ConsumerProfiles::default(),
        };
        let patch = match self.settings_json.as_deref() {
            // Named down to the knob, `settings.houses.chalit_system`, and
            // not only the patch — `settings` being what every binding
            // calls it; the patch refuses an unknown key itself.
            Some(json) => SettingsPatch::from_json(json)?,
            None => SettingsPatch::default(),
        };
        let settings = if profiles.get(id).is_some() {
            profiles.resolve(id, &patch)?
        } else {
            Profile::named(id)?.resolve(&patch)?
        };

        let mut intl = Intl::over(embedded_locales()?)
            .map_err(|e| Error::internal(format!("the locale engine did not start: {e}")))?;
        // A message's `timeZone` reads an instant in a zone through the
        // same database the context's own zone resolutions use.
        let zones = self.zones.unwrap_or_else(Zones::embedded);
        intl.set_time_zones(Arc::clone(&zones.provider));
        if let Some(tag) = &self.locale {
            intl.set_locale(tag)
                .map(drop)
                .map_err(|e| crate::area::intl::refused_locale(&intl, tag, &e.to_string()))?;
        }

        let delta_t = DeltaTModel::from_knob(settings.settings.time.delta_t).unwrap_or_default();
        // No chain named is no ephemeris, and that is a decision rather
        // than a default: ADR-0029 refuses a context quietly given one.
        let chain = self.chain.unwrap_or_else(|| vec![Ephemeris::None]);
        let opened = ephemeris::open(
            chain,
            settings.settings.frame.siddhanta,
            settings.settings.frame.ayanamsha_basis,
        )?;
        let mut settings = settings;
        astronomy_coherence(&mut settings, opened.as_deref())?;
        let opened = match (opened, self.wrap) {
            (Some(opened), Some(wrap)) => Some(wrap(opened)),
            (opened, _) => opened,
        };
        let provider = remembering(opened, settings.settings.provider.cache_cells).map(Arc::from);
        let mut layouts = Layouts::new();
        for (index, layout) in self.layouts.into_iter().enumerate() {
            // Named by its place, so a caller who gave several knows which.
            layouts
                .register(layout)
                .map_err(|error| error.under(&format!("layouts[{index}]")))?;
        }
        layouts.seal();
        #[cfg(feature = "chart")]
        let dashas = {
            let mut dashas = DashaSystems::new();
            for (index, definition) in self.dashas.into_iter().enumerate() {
                dashas
                    .register(definition)
                    .map_err(|error| error.under(&format!("dashas[{index}]")))?;
            }
            dashas.seal();
            dashas
        };
        let core = Core {
            settings,
            profiles: Arc::new(profiles),
            provider,
            delta_t,
            months: LastMonth::default(),
            layouts,
            #[cfg(feature = "chart")]
            dashas,
        };
        let context = Context::of(
            Arc::new(core),
            State {
                intl,
                zones,
                geo: self.geo,
                change_pack: None,
                sunrise_pack: None,
                #[cfg(feature = "chart")]
                books: Books::new(),
            },
        );
        #[cfg(feature = "change-packs")]
        if let Some(pack) = self.change_pack {
            context
                .install_change_pack(pack)
                .map_err(|error| error.under("change_pack"))?;
        }
        #[cfg(feature = "sunrise-packs")]
        if let Some(pack) = self.sunrise_pack {
            context
                .install_sunrise_pack(pack)
                .map_err(|error| error.under("sunrise_pack"))?;
        }
        Ok(context)
    }
}

/// The embedded bundles, verified once for every context in the process
/// and each decoded the first time any context reads it.
///
/// Decoding all five (about 944 KB) copied every message and entity into
/// owned text: about 59,000 allocations and 6 MB, paid by the first
/// context of a process though an application reads one locale and its
/// fallbacks. Every context's engine shares these [`Locales`], so a
/// locale one of them renders from is decoded once, for all of them, and
/// its plural rules are built once; a locale a context's runtime packs
/// change is copied for that context alone. Choosing a locale reads tags
/// and decodes nothing.
fn embedded_locales() -> Result<Locales, Error> {
    EMBEDDED
        .get_or_init(|| {
            let bundles: Vec<&'static [u8]> = BUNDLES.iter().map(|(_, bytes)| *bytes).collect();
            Locales::from_bundles(&bundles).map_err(|e| e.to_string())
        })
        .clone()
        .map_err(|e| {
            Error::new(
                Status::Pack,
                format!("the embedded bundles do not load: {e}"),
            )
        })
}

/// The embedded locales, verified the first time a context is built.
static EMBEDDED: OnceLock<Result<Locales, String>> = OnceLock::new();

/// The embedded locales decoded so far in this process, sorted: what the
/// tests hold the lazy decoding to. Not part of the SDK's surface.
///
/// ```
/// use teistro::Context;
///
/// let sdk = Context::builder().locale("ne").build()?;
/// let said = sdk.intl().render("sdk.reason.appName", &teistro::Params::new());
/// assert!(!said.text.is_empty());
/// assert!(teistro::decoded_locales().contains(&String::from("ne-Deva-NP")));
/// # Ok::<(), teistro::Error>(())
/// ```
#[doc(hidden)]
#[must_use]
pub fn decoded_locales() -> Vec<String> {
    EMBEDDED
        .get()
        .and_then(|embedded| embedded.as_ref().ok())
        .map(|locales| locales.decoded().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Holds the settings' astronomy (`frame.siddhanta`) to the provider the
/// chain opened.
///
/// **The settings ask; the chain supplies** (ADR-0029: a provider is
/// always declared, never chosen quietly). Settings that name the Surya
/// Siddhanta ask for the text's chart, which only a classical provider
/// defines (`03-design/classical-chart.md`), so a modern engine under them
/// is refused rather than answering a hybrid. The other way round is a
/// declared choice and not a contradiction — the text's provider under
/// settings that say modern astronomy still gives the text's grahas, day
/// and Lagna — but its zodiac is then the catalogue's unless the text's
/// is named, so it is a warning every result carries. No ephemeris at
/// all is neither: calendars and times need none.
fn astronomy_coherence(
    settings: &mut Resolved,
    provider: Option<&dyn EphemerisProvider>,
) -> Result<(), Error> {
    let Some(provider) = provider else {
        return Ok(());
    };
    let capabilities = provider.capabilities();
    let classical = capabilities.astronomy == Astronomy::Classical;
    match (settings.settings.frame.siddhanta, classical) {
        (Siddhanta::Surya { .. } | Siddhanta::Vakya, false) => Err(Error::unsupported(format!(
            "the settings name a classical astronomy, {}, and the ephemeris, {}, is a \
             modern one, so the chart would be neither",
            classical_name(settings.settings.frame.siddhanta),
            capabilities.identity.name
        ))
        .with_field("settings.frame.siddhanta")
        .with_hint(
            "open the context over 'SURYA_SIDDHANTA', or set frame.siddhanta to DRIK for \
             modern astronomy",
        )),
        (Siddhanta::Drik, true) => {
            settings.warnings.push(Diagnostic {
                severity: Severity::Warning,
                rule: "classical-provider-drik-settings",
                message: format!(
                    "{} is a classical astronomy and frame.siddhanta says DRIK; the parts \
                     it defines are its own, and the rest follow the settings",
                    capabilities.identity.name
                ),
                fields: vec!["frame.siddhanta"],
            });
            Ok(())
        }
        _ => Ok(()),
    }
}

/// The classical astronomy the settings name, as a refusal says it.
fn classical_name(siddhanta: Siddhanta) -> &'static str {
    match siddhanta {
        Siddhanta::Vakya => "the Vakyakarana's",
        _ => "the Surya Siddhanta's",
    }
}

/// The refusal of settings a classical ephemeris was not opened for, out
/// of line so a derivation stays one branch.
#[cold]
#[inline(never)]
fn reopening(field: &'static str) -> Error {
    Error::unsupported(
        "this context's ephemeris is a classical one, opened for its own \
         frame.siddhanta and time.delta_t, and these settings name others",
    )
    .with_field(field)
    .with_hint("build a context under these settings to open it for them")
}

/// The provider behind its cache, when the settings ask for one.
///
/// `provider.cache_cells` is the knob, and zero turns the cache off —
/// the same reading the C boundary makes, because the knob is the
/// settings' and not a boundary's.
fn remembering(
    provider: Option<Box<dyn EphemerisProvider>>,
    cells: u32,
) -> Option<Box<dyn EphemerisProvider>> {
    let inner = provider?;
    if cells == 0 {
        return Some(inner);
    }
    Some(Box::new(CachingProvider::with_capacity(
        inner,
        cells as usize,
    )))
}

/// A positions request as its input hash sees it: every field that
/// changes the answer, named rather than numbered, so the hash is the
/// same whichever binding asked.
#[derive(Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct RequestRecord<'a> {
    scale: &'static str,
    frame: String,
    bodies: Vec<&'static str>,
    jds: &'a [f64],
    observer: Option<[f64; 3]>,
    speeds: bool,
}

impl<'a> RequestRecord<'a> {
    fn of(request: &'a PositionRequest<'_>) -> RequestRecord<'a> {
        RequestRecord {
            scale: request.scale.name(),
            frame: request.frame.key(),
            bodies: request.bodies.iter().map(|b| b.key()).collect(),
            jds: request.jds,
            observer: request
                .observer
                .map(|p| [p.latitude.get(), p.longitude.get(), p.altitude.get()]),
            speeds: request.speeds,
        }
    }
}
