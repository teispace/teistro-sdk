//! `sdk.chart`: a chart founded from a birth record, and a batch of them
//! founded in one crossing.

use teistro_aspect::Aspects;
use teistro_astro::eclipse::{Eclipses, ShadowRule, Visible};
use teistro_astro::events::{FrameLongitudes, Lattice, StationKind};
use teistro_astro::scale::tt_of;
use teistro_astro::sky::{Spherical, altitude_by_midheaven_deg};
use teistro_astro::stars::{Options as StarOptions, place_of};
use teistro_chart::day::DayPart;
use teistro_chart::foundation::{
    ChartAngles, ChartFoundation, Founder, TransitEventKind, angles_of, cusps_of,
};
use teistro_chart::moment::{BirthEclipse, Moment, MoonStay, rising};
use teistro_core::angle::Nas;
use teistro_core::catalogue::{
    CharaKaraka, ChartKind, DashaSystem, Graha, HouseSystem, Rashi, Star, Vara, Varga,
};
use teistro_core::envelope::{Envelope, Hash, Provenance};
use teistro_core::error::Error;
use teistro_core::interval::Interval;
use teistro_core::key::KeyId;
use teistro_core::quantity::Depth;
use teistro_core::quantity::{JulianDay, Place, Ut1, Utc};
use teistro_core::settings::{
    AyurdayaReadings, AyurdayaSpan, CharaKarakas, DecennialDivision, GrahaDivision,
    NaisargikaDivision, ReleasingSharedSign, StrongestGraha,
};
use teistro_core::settings::{Balance, BhavaBalaDivision, Centre, Resolved, TransitCentre};
use teistro_core::time::{LocalClock, UtcOffset};
use teistro_dasha::jaimini::{
    JaiminiReading, brahma, graha_arudhas, karaka_bhavas, karakamsha, pada_lord, pada_lords,
    sthira_karakas,
};
use teistro_dasha::rashi::{Direction, step};
use teistro_dasha::{
    Birth, Dasha, DashaCursor, DashaName, DashaReading, DecennialDasha, FirdariaDasha, GrahaDasha,
    KalachakraDasha, KalachakraRules, ProfectionDasha, RashiChart, RashiDasha, RashiRules,
    Rules as DashaRules, Wheel,
};
use teistro_geometry::{Layout, draw_chosen};
use teistro_hellenistic::{
    AccidentalSky, CHALDEAN_ORDER, ChartSky, ConsiderationRules, Considerations, Dignities,
    DignityRequest, Dispositions, FortitudeRequest, Fortitudes, Lot, LotFormula, LotPlace,
    LotPoint, LotReading, LotRequest, LotSky, Matter, PerfectionRequest, Rulers, Sect,
    considerations,
};
use teistro_houses::Houses;
use teistro_houses::system::override_of;
use teistro_panchanga::limb::{Zodiac as LimbZodiac, moon_between, nakshatra_at};
use teistro_points::Points;
use teistro_points::arudha::arudha_by;
use teistro_port_ephemeris::{Astronomy, EphemerisProvider, Horizon};
use teistro_serial::Document;
use teistro_state::{GrahaState, state};
use teistro_strength::shadbala::{SAPTAVARGAJA_VARGAS, ShadbalaGraha};
use teistro_strength::{
    AshtakavargaChart, AshtakavargaReading, AshtakavargaRules, BhavaBalaChart, BhavaBalaReading,
    BhavaBalaRules, BhavaGraha, DashaPhalaChart, DashaPhalaGraha, DashaPhalaReading, ShadbalaChart,
    ShadbalaReading, ShadbalaRules, VaiseshikamsaChart, VaiseshikamsaReading, VimshopakaChart,
    VimshopakaReading,
};
use teistro_vargas::chart::{Axis, chart as varga_chart};

use crate::DayClock;
use crate::area::{Answers, Plans};
use crate::area::{drik_sun, system_of};
use crate::context::Context;
use crate::ephemeris::no_ephemeris;
use crate::plan_request::{PlanInputs, PlanRequest};
use crate::reading::{ChartRequest, ReadClock, Sections};
use crate::rule_request::{Longevity, Present, RuleSet, RulesReading};
use crate::rules_bridge::RuleInputs;
use teistro_rules::longevity::{Bindus, Computed, dasayus, span_choice};

/// How far either side of a chart's instant an eclipse's greatest moment is
/// looked for, days: no eclipse is seen for half a day either side of it.
const ECLIPSE_REACH_DAYS: f64 = 0.5;
/// The grahas as ch. 46's ladder reads them, each one's sign and dignity, in
/// a chart whose lagna is `lagna`, with its arudha lagna counted to each
/// sign's pada lord under the co-lordship (crux C135): the one assembly the
/// sign dashas, the Vaiseshikamsa and the rules' padas all read. The
/// navamsa lagna and Brahma are the dasha reading's to fill.
fn placed_chart(
    lagna: Rashi,
    states: &[GrahaState],
    co_lordship: teistro_core::settings::NodeCoLordship,
) -> Result<RashiChart, Error> {
    let mut signs = [lagna; 9];
    let mut dignities = [teistro_core::catalogue::Dignity::Neutral; 9];
    for ((sign, dignity), graha) in signs
        .iter_mut()
        .zip(dignities.iter_mut())
        .zip(GRAHAS_IN_ORDER)
    {
        let placed = states
            .iter()
            .find(|state| state.graha == graha)
            .ok_or_else(|| Error::internal(format!("a founded chart places {}", graha.key())))?;
        *sign = placed.sign;
        *dignity = placed.dignity;
    }
    let mut chart = RashiChart {
        lagna,
        arudha_lagna: lagna,
        navamsa_lagna: lagna,
        signs,
        dignities,
        brahma: None,
    };
    let sign_of = |graha: Graha| {
        GRAHAS_IN_ORDER
            .iter()
            .position(|each| *each == graha)
            .and_then(|at| signs.get(at).copied())
            .unwrap_or(lagna)
    };
    let arudha_lagna = arudha_by(
        lagna,
        1,
        |sign| pada_lord(&chart, sign, co_lordship),
        sign_of,
    )
    .sign;
    chart.arudha_lagna = arudha_lagna;
    Ok(chart)
}

/// Whether the chara kāraka `scheme` counts eight on this chart: always
/// under `EIGHT`, and under `EIGHT_ON_A_TIE` when two of the seven stand
/// equally far into their signs (BPHS ch. 32 v. 2, crux C2062).
fn counts_eight(ruled: &teistro_rules::RuleChart, scheme: CharaKarakas) -> bool {
    match scheme {
        CharaKarakas::Eight => true,
        CharaKarakas::EightOnATie => ruled.seven_tie(),
        _ => false,
    }
}

/// The graha holding `karaka` under the chara kāraka `scheme`; every
/// ruled chart ranks each of the scheme's kārakas.
fn holder(
    ruled: &teistro_rules::RuleChart,
    scheme: CharaKarakas,
    karaka: CharaKaraka,
) -> Result<Graha, Error> {
    ruled
        .holder(karaka, counts_eight(ruled, scheme))
        .ok_or_else(|| Error::internal(format!("a chart ranks its {}", karaka.key())))
}

/// Each graha's degrees within its sign, the Sun to Ketu: what the
/// Brahma graha is weighed by (BPHS ch. 46 v. 173).
///
/// # Errors
///
/// A founded chart that does not place one of the nine, named.
fn degrees_in_sign(foundation: &ChartFoundation) -> Result<[f64; 9], Error> {
    let mut out = [0.0; 9];
    for (slot, graha) in out.iter_mut().zip(GRAHAS_IN_ORDER) {
        *slot = foundation
            .graha(graha)
            .map(|at| at.longitude_deg.rem_euclid(30.0))
            .ok_or_else(|| Error::internal(format!("a founded chart places {}", graha.key())))?;
    }
    Ok(out)
}

/// The furthest [`ChartArea::perfection`] searches ahead, days: ten
/// years, which a horizon set by a significator standing nearly still in
/// its sign would otherwise exceed without end.
const PERFECTION_HORIZON_CAP_DAYS: f64 = 3653.0;

/// The nine grahas a chart places, in the catalogue's order: the Sun to
/// Ketu, without the outer planets the catalogue also names.
const GRAHAS_IN_ORDER: [Graha; 9] = [
    Graha::Sun,
    Graha::Moon,
    Graha::Mars,
    Graha::Mercury,
    Graha::Jupiter,
    Graha::Venus,
    Graha::Saturn,
    Graha::Rahu,
    Graha::Ketu,
];

/// `sdk.chart`: the foundation every reading is built on — the lagna,
/// the day's lagna, the ayanamsha applied, the day part, the grahas
/// placed.
///
/// **A batch is the shape, and one chart is the batch unwrapped.** A
/// rectification pass wants a hundred charts at one place, and founding
/// them together resolves the settings once, builds the solar model
/// once, and reckons the day each instant belongs to against the same
/// sunrise. That is the "batch in the signature, not bolted on" rule the
/// maintainer's brief asks for.
#[derive(Clone, Copy, Debug)]
pub struct ChartArea<'a> {
    pub(crate) context: &'a Context,
}

mod disagreement;
#[cfg(feature = "kp")]
mod kp;
#[cfg(feature = "tajika")]
mod tajika;

#[cfg(feature = "schema")]
pub(crate) use disagreement::schema as disagreement_schema;
pub use disagreement::{
    ChartDisagreementRequest, ChartDisagreements, DashaDisagreement, GrahaDisagreement,
    LagnaDisagreement, MoonStar, NakshatraDisagreement, RunningLord, SignPlacement,
    YogaDisagreement,
};

impl<'a> ChartArea<'a> {
    pub(crate) fn of(context: &'a Context) -> ChartArea<'a> {
        ChartArea { context }
    }

    /// A layout this context can draw in, shipped or registered, as its row:
    /// the value to copy, give a key of its own, change and register with
    /// [`ContextBuilder::layout`](crate::ContextBuilder::layout)
    /// (`03-design/chart-geometry.md` §7f). `key` is bare (`NORTH_INDIAN`) or
    /// full (`chart_layout.NORTH_INDIAN`).
    ///
    /// ```
    /// use teistro::{Context, Ephemeris};
    ///
    /// let base = Context::builder().ephemeris([Ephemeris::Test]).build()?;
    /// let mut kerala = base.chart().layout("SOUTH_INDIAN")?;
    /// kerala.key = String::from("ACME_KERALA");
    ///
    /// let sdk = Context::builder().ephemeris([Ephemeris::Test]).layout(kerala).build()?;
    /// assert_eq!(sdk.chart().layout("chart_layout.ACME_KERALA")?.key, "ACME_KERALA");
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A key no layout this context knows has, with the keys it knows as the
    /// hint.
    pub fn layout(self, key: &str) -> Result<Layout, Error> {
        let bare = key.strip_prefix("chart_layout.").unwrap_or(key);
        let layouts = self.context.layouts();
        layouts.get(bare).cloned().ok_or_else(|| {
            let known: Vec<&str> = layouts.iter().map(|layout| layout.key.as_str()).collect();
            Error::invalid_arg(format!("`{key}` is not a layout this context knows"))
                .with_field("key")
                .with_hint(format!("the layouts are {}", known.join(", ")))
        })
    }

    /// The context this area was read off.
    #[must_use]
    pub fn context(self) -> &'a Context {
        self.context
    }

    /// Many charts at one place, founded in **one crossing**.
    ///
    /// The envelope's provenance is one stamp over the batch: the
    /// settings, the provider and the steps are the same for every chart
    /// in it, and the input hash is of the whole request. The clock is an
    /// offset, or a zone each birth is read on at its own offset, every
    /// chart then carrying its foundation's `clock`
    /// (`03-design/time-and-timezone.md` §3.4).
    ///
    /// # Errors
    ///
    /// A context with no ephemeris, a civil calendar the SDK does not
    /// ship, a zone the database does not have, or the first instant the
    /// founder refuses.
    pub fn found_many(
        self,
        instants: &[JulianDay<Utc>],
        place: &Place,
        clock: impl Into<DayClock>,
        kind: ChartKind,
    ) -> Result<Envelope<Vec<ChartFoundation>>, Error> {
        // **Sealed here**, because this is where the value is published:
        // an envelope a consumer holds must carry the hash of its own
        // value, and `Founder::found` leaves the placeholder for its
        // caller to fill. It is not filled *in* the founder for a
        // measured reason — sealing there charged every caller a full
        // canonical serialisation for a field many discard, and the
        // instruction-count gate put `panchanga` 8.8% over its base
        // (`serial-and-the-envelope.md` §8).
        let clock = ReadClock::of(&clock.into(), self.context)?;
        let founded = self.founded(instants, place, &clock, kind)?;
        Ok(Envelope::sealing(founded.value, founded.provenance))
    }

    /// The charts founded, **not yet sealed**: every public call seals
    /// once, over the value it publishes, and none pays for a hash a
    /// second call would replace.
    fn founded(
        self,
        instants: &[JulianDay<Utc>],
        place: &Place,
        clock: &ReadClock,
        kind: ChartKind,
    ) -> Result<Envelope<Vec<ChartFoundation>>, Error> {
        self.founding(clock, |founder| {
            let mut founded = founder.found(instants, place, kind)?;
            if let Some(first) = instants.first() {
                founded.provenance.time.state_clock(clock, *first);
            }
            Ok(founded)
        })
    }

    /// Builds the founder this context's settings describe and hands it
    /// to `work`.
    ///
    /// A closure rather than a returned `Founder`, because a founder
    /// borrows the provider, the resolved settings **and a solar model
    /// built here** — three lifetimes, one of them a local. The closure
    /// is what lets `found_many` and `readings` share the set-up instead
    /// of keeping a copy each, which is the second copy this codebase's
    /// rule says to extract.
    ///
    /// # Errors
    ///
    /// A context with no ephemeris, a civil calendar the SDK does not
    /// ship, or whatever `work` refuses.
    pub(crate) fn founding<T>(
        self,
        clock: &dyn LocalClock,
        work: impl for<'f> FnOnce(&Founder<'f, dyn EphemerisProvider + 'f>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        self.founding_under(self.context.resolved(), clock, work)
    }

    /// [`ChartArea::founding`] for a transit: the founder stands where
    /// `gochar.transit_centre` puts it (crux C778), which is the context's
    /// own founder unless the knob names the other centre. A transit's
    /// envelope keeps the context's settings hash
    /// ([`ChartArea::transit_stamped`]).
    ///
    /// # Errors
    ///
    /// As [`ChartArea::founding`].
    pub(crate) fn transiting<T>(
        self,
        work: impl for<'f> FnOnce(&Founder<'f, dyn EphemerisProvider + 'f>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let resolved = self.context.resolved();
        let centre = self.transit_centre();
        if centre == resolved.settings.frame.centre {
            return self.founding_under(resolved, &UtcOffset::UTC, work);
        }
        let mut moved = resolved.clone();
        moved.settings.frame.centre = centre;
        self.founding_under(&moved, &UtcOffset::UTC, work)
    }

    /// The centre a transit is seen from (`gochar.transit_centre`).
    fn transit_centre(self) -> Centre {
        let settings = self.context.settings();
        match settings.gochar.transit_centre {
            TransitCentre::Geocentric => Centre::Geocentric,
            TransitCentre::Topocentric => Centre::Topocentric,
            // `AS_CHART`.
            _ => settings.frame.centre,
        }
    }

    /// A transit's provenance with the context's settings hash, which a
    /// founder moved to another centre stamped with its own.
    pub(crate) fn transit_stamped(self, mut provenance: Provenance) -> Provenance {
        if self.transit_centre() != self.context.settings().frame.centre {
            provenance.settings_hash = self.context.settings_hash();
        }
        provenance
    }

    /// [`ChartArea::founding`] under the given resolved settings.
    fn founding_under<T>(
        self,
        resolved: &Resolved,
        clock: &dyn LocalClock,
        work: impl for<'f> FnOnce(&Founder<'f, dyn EphemerisProvider + 'f>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let provider = self.context.ephemeris().ok_or_else(no_ephemeris)?;
        let calendar = system_of(resolved.settings.calendars.civil_calendar)?;
        let model = drik_sun(self.context, provider);
        work(&Founder::new(
            provider,
            resolved,
            &model,
            calendar,
            clock,
            self.context.precession()?,
            self.context.delta_t(),
        ))
    }

    /// One chart: the batch of one, unwrapped.
    ///
    /// # Errors
    ///
    /// As [`ChartArea::found_many`].
    pub fn found(
        self,
        instant: JulianDay<Utc>,
        place: &Place,
        clock: impl Into<DayClock>,
        kind: ChartKind,
    ) -> Result<Envelope<ChartFoundation>, Error> {
        let clock = ReadClock::of(&clock.into(), self.context)?;
        let Envelope { value, provenance } = self.founded(&[instant], place, &clock, kind)?;
        let Some(one) = value.into_iter().next() else {
            return Err(Error::internal(
                "a batch of one instant founded no chart, which cannot happen",
            ));
        };
        // Sealed over the chart, because the hash is the hash of *this*
        // envelope's value: `found` and `found_many([one])` carry
        // different content hashes, which is right, since they carry
        // different values — and the list of one is never hashed at all.
        Ok(Envelope::sealing(one, provenance))
    }

    /// Many readings at one place, founded in **one crossing** and
    /// assembled from that founding.
    ///
    /// A reading is a founding plus arithmetic: six of the document's
    /// seven sections are a pure function of the foundation and the
    /// settings, so asking for all of them costs one crossing and no
    /// searches (`03-design/chart-reading.md` §2). The exception is the
    /// panchanga, which searches for sunrise, the Moon's rises and the
    /// limbs' boundaries, and is therefore the one section a caller pays
    /// a second crossing for.
    ///
    /// # Errors
    ///
    /// As [`ChartArea::found_many`], plus whatever a section's own
    /// producer refuses — a combustion table the SDK does not ship, a
    /// divisional chart the catalogue does not describe, or a polar day
    /// with no arc for Saturn's eighth to divide.
    pub fn readings(
        self,
        instants: &[JulianDay<Utc>],
        request: &ChartRequest,
    ) -> Result<Envelope<Vec<Document>>, Error> {
        let read = self.read(instants, request)?;
        Ok(Envelope::sealing(read.value, read.provenance))
    }

    /// The readings, **not yet sealed**, as [`ChartArea::founded`].
    fn read(
        self,
        instants: &[JulianDay<Utc>],
        request: &ChartRequest,
    ) -> Result<Envelope<Vec<Document>>, Error> {
        let place = request.place();
        // The zone looked up once, and each birth read at its own offset
        // (`03-design/time-and-timezone.md` §3.4).
        let clock = ReadClock::of(request.clock(), self.context)?;
        self.founding(&clock, |founder| {
            let founded =
                founder.found_carrying(instants, place, request.kind(), request.carried())?;
            let mut documents = Vec::with_capacity(founded.value.len());
            for foundation in &founded.value {
                documents.push(self.sections_of(founder, foundation, request, &clock)?);
            }
            let mut provenance = founded.provenance;
            if let Some(first) = instants.first() {
                provenance.time.state_clock(&clock, *first);
            }
            Ok(Envelope::new(documents, provenance))
        })
    }

    /// Readings asked to answer a set of rules as well: each document with
    /// the sections the rules read added to the request's own, and what the
    /// chart answers by rule (`03-design/rules-at-the-boundary.md`).
    ///
    /// A birth that cannot have an input only a rule named — the special
    /// lagnas of a day with no sunrise — is read without it rather than
    /// refused, and its reading says so in `unreadable`; a section the request
    /// asked for itself is refused as [`ChartArea::readings`] refuses it.
    ///
    /// # Errors
    ///
    /// As [`ChartArea::readings`], and whatever the rule inputs refuse.
    pub fn readings_with_rules<'r>(
        self,
        instants: &[JulianDay<Utc>],
        request: &ChartRequest,
        set: &'r RuleSet,
    ) -> Result<Envelope<Vec<(Document, RulesReading<'r>)>>, Error> {
        set.refuse_transits("a natal reading")?;
        let answered = self.answered(instants, request, set)?;
        Ok(Envelope::sealing(answered.value, answered.provenance))
    }

    /// The readings with what they answer by rule, **not yet sealed**, as
    /// [`ChartArea::founded`]. A rule that reads transits answers absent
    /// here; a timed study reads it again at its instants.
    pub(crate) fn answered<'r>(
        self,
        instants: &[JulianDay<Utc>],
        request: &ChartRequest,
        set: &'r RuleSet,
    ) -> Result<Envelope<Vec<(Document, RulesReading<'r>)>>, Error> {
        // The longevity readings weigh strengths: the visible half's
        // strongest of several, and v. 33's strongest of the seven and the
        // lagna, whose strength is its bhava's. Dasayus reads Vimshottari's
        // balance at birth, as the settings measure it, and the two
        // ashtakavarga spans the chart's bindus.
        let vimshottari = KeyId::from(DashaSystem::Vimshottari);
        let inputs = |points: bool| {
            let asked = request.clone().needed_by(set.needs(), points);
            if !set.longevity() {
                return asked;
            }
            let mut dashas = asked.dashas().to_vec();
            if !dashas.contains(&vimshottari) {
                dashas.push(vimshottari);
            }
            asked
                .with_shadbala()
                .with_bhava_bala()
                .with_ashtakavarga()
                .with_dashas(dashas)
        };
        let (documents, provenance, unreadable) = match self.read(instants, &inputs(true)) {
            Ok(read) => (read.value, read.provenance, false),
            // Only the points a rule named, never ones the caller asked for.
            Err(error)
                if !request.asks_points()
                    && error
                        .field()
                        .is_some_and(|field| field.starts_with("points")) =>
            {
                let read = self.read(instants, &inputs(false))?;
                (read.value, read.provenance, true)
            }
            Err(error) => return Err(error),
        };
        let readings = set.readings().readings();
        let mut answered = Vec::with_capacity(documents.len());
        for document in documents {
            let inputs = RuleInputs::of(&document)?.under(self.context.settings())?;
            let lords = self.pada_lords_of(&document)?;
            let evaluator = inputs
                .evaluator(readings)
                .with_indexed_rules(set.rules(), set.index())
                .with_pada_lords(&lords);
            let present = set
                .rules()
                .iter()
                .filter_map(|rule| {
                    let result = evaluator.evaluate(rule);
                    result.present.then_some(Present { rule, result })
                })
                .collect();
            let houses = set.houses().then(|| evaluator.house_readings(set.rules()));
            let longevity = set.longevity_rules().map(|rules| {
                let ayurdaya = evaluator.ayurdaya(rules.ayurdaya);
                let rasmi = evaluator.rasmi(rules.rasmi);
                // Bhava bala in rupas, the unit of the grahas' Shadbala.
                let lagna = document
                    .bhava_bala
                    .as_ref()
                    .and_then(|bala| bala.bhavas.first())
                    .map(|first| first.virupas / 60.0);
                let dasayus = document
                    .dashas
                    .iter()
                    .find(|reading| {
                        reading.system == DashaName::Catalogued(DashaSystem::Vimshottari)
                    })
                    .and_then(|reading| dasayus(reading.first_lord, reading.balance?.remaining));
                let chakrayus = evaluator.chakrayus(rules.chakrayus);
                let ashtakavarga = document.ashtakavarga.as_ref().map(|reading| {
                    evaluator.ashtakavarga_ayus(&Bindus::from(reading), rules.ashtakavarga)
                });
                let computed = Computed {
                    ayurdaya: Some(&ayurdaya),
                    rasmi: Some(&rasmi),
                    dasayus: dasayus.as_ref(),
                    chakrayus: Some(&chakrayus),
                    ashtakavarga: ashtakavarga.as_ref(),
                };
                Longevity {
                    three_pairs: evaluator.three_pairs(rules.three_pairs),
                    choice: span_choice(&evaluator.strengths(), lagna, computed),
                    ayurdaya,
                    rasmi,
                    dasayus,
                    chakrayus,
                    ashtakavarga,
                    marakas: evaluator.marakas(),
                }
            });
            let reading = RulesReading {
                present,
                houses,
                longevity,
                unreadable: if unreadable || withholds_points(&document) {
                    vec!["points"]
                } else {
                    Vec::new()
                },
            };
            answered.push((document, reading));
        }
        Ok(Envelope::new(answered, provenance))
    }

    /// Charts founded, read and **said**, in one call: each chart's
    /// document, what it answers by rule when `inputs` names rules, its
    /// Sade Sati report when `inputs` names a window, its transits when
    /// `inputs` names a gochar request, and the plans
    /// `asked` names (`03-design/plans-at-the-boundary.md`).
    ///
    /// `inputs` is what is asked beside the charts; a rule set, or
    /// `Option<&RuleSet>`, converts into one. Each is answered **once for
    /// the batch** — the rules evaluated over every chart, Saturn scanned
    /// once for every chart's periods — and what it answered is on each
    /// chart as well as said by the plans that say it.
    ///
    /// The sections the composers read are computed whether or not the
    /// request named them ([`PlanRequest::sections`]), because a consumer
    /// asks for the plan and not for the knob underneath it. This is the
    /// call every binding's `interpret` option makes, so a plan is composed
    /// in one place for every language.
    ///
    /// # Errors
    ///
    /// `readings` asked for without rules and `sadeSati` without a window
    /// ([`PlanRequest::check`]); as [`ChartArea::readings`],
    /// [`ChartArea::readings_with_rules`] and [`ChartArea::sade_sati_many`].
    pub fn interpreted<'r>(
        self,
        instants: &[JulianDay<Utc>],
        request: &ChartRequest,
        inputs: impl Into<PlanInputs<'r>>,
        asked: PlanRequest,
    ) -> Result<Envelope<Vec<Interpreted<'r>>>, Error> {
        let inputs = inputs.into();
        let rules = inputs.rules;
        // Named from the record every binding calls `interpret`, so a
        // refusal reads the same in Rust as in the language that wrote it.
        asked
            .check(&inputs)
            .map_err(|error| error.under("interpret"))?;
        let wanted = asked.sections(request.clone());
        // Sealed once, over what the batch publishes — the documents, and
        // what each answers by rule where rules were asked — with each
        // chart's own hash beside the batch's, from the same serialisation,
        // so a caller handing out one chart stamps it with its own.
        let (read, provenance): (Vec<SealedChart<'r>>, _) = match rules {
            None => {
                let Envelope { value, provenance } = self.read(instants, &wanted)?;
                let (read, each) = Envelope::sealing_each(value, provenance);
                let Envelope { value, provenance } = read;
                (
                    value
                        .into_iter()
                        .zip(each)
                        .map(|(document, hash)| (document, None, hash))
                        .collect(),
                    provenance,
                )
            }
            Some(set) => {
                let Envelope { value, provenance } = self.answered(instants, &wanted, set)?;
                let (read, each) = Envelope::sealing_each(value, provenance);
                let Envelope { value, provenance } = read;
                (
                    value
                        .into_iter()
                        .zip(each)
                        .map(|((document, reading), hash)| (document, Some(reading), hash))
                        .collect(),
                    provenance,
                )
            }
        };
        // One scan of Saturn for every chart, and none for a batch of none,
        // which `sade_sati_many` would refuse by a field this call has not.
        let mut periods = match inputs.sade_sati {
            Some(window) if !read.is_empty() => self
                .sade_sati_many(read.iter().map(|(document, _, _)| document), window)?
                .value
                .into_iter()
                .map(Some)
                .collect(),
            _ => Vec::new(),
        }
        .into_iter();
        let interpret = self.context.interpret();
        let mut charts = Vec::with_capacity(read.len());
        for (at, (document, reading, content_hash)) in read.into_iter().enumerate() {
            let sade_sati = periods.next().flatten();
            // One batch a chart, which places the grahas at every instant in
            // one request; a refusal says which chart of the batch it was.
            let gochar = inputs
                .gochar
                .map(|asked| {
                    self.gochar(&document, asked)
                        .map(|read| read.value)
                        .map_err(|error| error.with_hint(format!("chart {at}")))
                })
                .transpose()?;
            let mut answers = Answers::none();
            if let Some(reading) = reading.as_ref() {
                answers = answers.with_reading(reading);
            }
            if let Some(report) = sade_sati.as_ref() {
                answers = answers.with_sade_sati(report);
            }
            if let Some(readings) = gochar.as_deref() {
                answers = answers.with_gochar(readings);
            }
            let plans = interpret.plans(&document, answers, asked)?;
            charts.push(Interpreted {
                document,
                reading,
                sade_sati,
                gochar,
                plans,
                content_hash,
            });
        }
        // The words are a pack's as much as the SDK's.
        let mut provenance = provenance;
        provenance.packs = self.context.pack_stamps(provenance.catalogue_version);
        Ok(Envelope::new(charts, provenance))
    }

    /// One reading: the batch of one, unwrapped.
    ///
    /// # Errors
    ///
    /// As [`ChartArea::readings`].
    pub fn reading(
        self,
        instant: JulianDay<Utc>,
        request: &ChartRequest,
    ) -> Result<Envelope<Document>, Error> {
        let Envelope { value, provenance } = self.read(&[instant], request)?;
        let Some(one) = value.into_iter().next() else {
            return Err(Error::internal(
                "a batch of one instant read no document, which cannot happen",
            ));
        };
        Ok(Envelope::sealing(one, provenance))
    }

    /// One foundation, with the sections the request asked for.
    ///
    /// Every section is added through `Document`'s own builder, so a
    /// section this crate learns to compute is one `with_*` call and
    /// nothing else: the document decides what it holds and this decides
    /// what to ask for.
    fn sections_of(
        self,
        founder: &Founder<'_, dyn EphemerisProvider + '_>,
        foundation: &ChartFoundation,
        request: &ChartRequest,
        clock: &ReadClock,
    ) -> Result<Document, Error> {
        let settings = self.context.settings();
        // The offset at this birth, which a zone's batch reads chart by chart.
        let offset = clock.offset_at(foundation.instant);
        let mut document = Document::of(foundation.clone());
        for varga in request.vargas() {
            document =
                document.with_varga(varga_chart(foundation, Axis::chosen(*varga, settings)?)?);
        }
        if request.sections.has(Sections::STATE) {
            document = document.with_state(state(foundation, settings)?);
        }
        if request.sections.has(Sections::ASPECTS) {
            document = document.with_aspects(Aspects::of(foundation, settings)?);
        }
        if request.sections.has(Sections::HOUSES) {
            document = document.with_houses(Houses::of(foundation)?);
        }
        if request.sections.has(Sections::ASHTAKAVARGA) {
            document = document.with_ashtakavarga(Self::ashtakavarga_of(foundation, settings)?);
        }
        if request.sections.has(Sections::VIMSHOPAKA) {
            document = document.with_vimshopaka(Self::vimshopaka_of(foundation, settings)?);
        }
        if request.sections.has(Sections::VAISESHIKAMSA) {
            document = document.with_vaiseshikamsa(Self::vaiseshikamsa_of(foundation, settings)?);
        }
        if request.sections.has(Sections::SHADBALA) {
            document =
                document.with_shadbala(Self::shadbala_of(founder, foundation, settings, offset)?);
        }
        if request.sections.has(Sections::BHAVA_BALA) {
            let shadbala = match document.shadbala.clone() {
                Some(reading) => reading,
                None => Self::shadbala_of(founder, foundation, settings, offset)?,
            };
            document =
                document.with_bhava_bala(Self::bhava_bala_of(foundation, settings, &shadbala)?);
        }
        if request.sections.has(Sections::DASHA_PHALA) {
            document = document.with_dasha_phala(Self::dasha_phala_of(foundation, settings)?);
        }
        if request.sections.has(Sections::JAIMINI) {
            document = document.with_jaimini(self.jaimini_of(foundation)?);
        }
        if request.sections.has(Sections::AVAKAHADA) {
            document = document.with_avakahada(crate::matching_chart::avakahada_of(foundation)?);
        }
        if request.sections.has(Sections::POINTS) {
            document = document.with_points(Self::points_of(founder, foundation)?);
        }
        if request.sections.has(Sections::MOMENT) {
            document = document.with_moment(self.moment_of(founder, foundation)?);
        }
        for (index, asked) in request.drawings().iter().enumerate() {
            let at = format!("drawings[{index}]");
            let layout = asked.layout;
            let row = self.context.layouts().by_id(layout).ok_or_else(|| {
                Error::invalid_arg(format!(
                    "{layout} is not a layout this context knows; the shipped ones are the \
                     `chart_layout` catalogue, and a consumer's own is given to the builder"
                ))
                .with_field(at.clone())
            })?;
            let drawing = draw_chosen(row, foundation, asked.varga, asked.counts_from, settings)
                .map_err(|error| error.under(&at))?;
            document = document.with_drawing(drawing);
        }
        // A dasha begun from the strongest graha reads the chart's
        // shadbala: the document's when the request asked for it, and
        // computed only when such a dasha is asked for.
        let stored = document.shadbala.clone();
        let shadbala = || match &stored {
            Some(reading) => Ok(reading.clone()),
            None => Self::shadbala_of(founder, foundation, settings, offset),
        };
        for (index, system) in request.dashas().iter().enumerate() {
            let dasha = self
                .dasha_reading(&document, *system, request.lot_rules(), &shadbala)
                .map_err(|error| error.under(&format!("dashas[{index}]")))?;
            document = document.with_dasha(dasha);
        }
        if request.sections.has(Sections::PANCHANGA) {
            // The day the **chart** belongs to, which before sunrise is
            // not the day of the instant's civil date -- so it is read
            // off the foundation rather than reckoned again from the
            // instant -- on the clock it was founded on, so a zone's day
            // carries its own `clock`.
            let day = self.context.almanac().on(clock).day(
                &foundation.day.day.date,
                &foundation.place,
                offset,
            )?;
            document = document.with_panchanga(day.value);
        }
        Ok(document)
    }

    /// One dasha of a chart under the settings' rules, its periods to the
    /// settings' depth: a nakshatra-seeded one with its balance, a
    /// sign-based one with its signs, a time lord from the lots read under
    /// `lots`, a graha dasha begun from the strongest graha by `shadbala`.
    fn dasha_reading(
        self,
        chart: &Document,
        id: KeyId,
        lots: LotRequest,
        shadbala: &dyn Fn() -> Result<ShadbalaReading, Error>,
    ) -> Result<DashaReading, Error> {
        let foundation = &chart.foundation;
        let settings = self.context.settings();
        if let Some(definition) = self.context.dashas().by_id(id) {
            let rules = DashaRules::of_definition(&settings.dasha, definition);
            // Which kernel runs a consumer's system is the definition's to
            // say, never guessed from the fields it carries.
            if let Some(rashi) = definition.rashi() {
                let dasha = self.rashi_dasha_of_row(
                    foundation,
                    &rashi.row(),
                    rules,
                    RashiRules::of(settings),
                )?;
                return Ok(DashaReading::of_registered_rashi(&dasha, rashi, rules));
            }
            let Some(udu) = definition.udu() else {
                return Err(Error::internal("a definition names one of the two kernels"));
            };
            let moon_span = match rules.balance {
                Balance::Temporal => Some(self.moon_span(foundation, udu.wheel)?),
                _ => None,
            };
            let dasha = Dasha::new(&udu.row(), &Self::birth_of(foundation, moon_span)?, rules)?;
            return Ok(DashaReading::of_registered(&dasha, udu, moon_span));
        }
        let system = DashaSystem::try_from(id).map_err(|_| self.not_registered(id))?;
        let rules = DashaRules::of(&settings.dasha, system);
        let depth = settings
            .dasha
            .depth
            .get(&system)
            .copied()
            .unwrap_or(Depth::MIN);
        if teistro_dasha::rashi_row(system).is_some() {
            let dasha = self.rashi_dasha_of(foundation, system, rules, RashiRules::of(settings))?;
            return Ok(DashaReading::of_rashi(&dasha, rules, depth));
        }
        if system == DashaSystem::Karaka {
            let dasha = self.karaka_dasha_of(foundation, rules)?;
            return Ok(DashaReading::of_time_lord(system, &dasha, rules, depth));
        }
        if system == DashaSystem::Tara {
            let dasha = self.tara_dasha_of(foundation, rules, &shadbala()?)?;
            return Ok(DashaReading::of_time_lord(system, &dasha, rules, depth));
        }
        if system == DashaSystem::Naisargika {
            // Stored to its second level, as the ayurdaya dasha is, since
            // its antardashas may be the chart's.
            let dasha = self.naisargika_dasha_of(foundation, rules, shadbala)?;
            let depth = Depth::try_new(2).map_or(depth, |two| depth.max(two));
            return Ok(DashaReading::of_time_lord(system, &dasha, rules, depth));
        }
        if matches!(system, DashaSystem::Aayu | DashaSystem::Ashtakavarga) {
            // Its antardashas are the chart's, not a rule of its years, so
            // a reading always stores them, to be rebuilt from.
            let dasha = self.ayurdaya_dasha_of(chart, rules, &shadbala()?)?;
            let depth = Depth::try_new(2).map_or(depth, |two| depth.max(two));
            return Ok(DashaReading::of_time_lord(system, &dasha, rules, depth));
        }
        if let Some(cursor) = self.time_lord_of(chart, system, rules, lots)? {
            // A year is not divided, so a profection carries one level; a
            // firdar is divided once, into sevenths.
            let depth = match cursor {
                DashaCursor::Profection(_) => Depth::MIN,
                DashaCursor::Firdaria(_) => Depth::try_new(2).map_or(depth, |two| depth.min(two)),
                _ => depth,
            };
            return Ok(DashaReading::of_time_lord(system, &cursor, rules, depth));
        }
        let temporal = rules.balance == Balance::Temporal;
        if system == DashaSystem::Kalachakra {
            let moon_span = if temporal {
                Some(self.moon_span(foundation, Wheel::Nakshatras)?)
            } else {
                None
            };
            let dasha = Self::kalachakra_of(foundation, KalachakraRules::of(settings), moon_span)?;
            return Ok(DashaReading::of_kalachakra(&dasha, rules, depth, moon_span));
        }
        let row = teistro_dasha::row(system, rules.ashtottari_grouping)
            .ok_or_else(|| Self::not_built(system))?;
        // A system counted over its own wheel is read across its own
        // segment, Abhijit's included, not across the nakshatra.
        let moon_span = if temporal {
            Some(self.moon_span(foundation, row.wheel)?)
        } else {
            None
        };
        let dasha = Dasha::new(row, &Self::birth_of(foundation, moon_span)?, rules)?;
        Ok(DashaReading::of(&dasha, depth, moon_span))
    }

    /// A Hellenistic time lord of a chart, begun from the sign its system
    /// names (`03-design/hellenistic-time-lords.md`); nothing for a system
    /// of another kernel.
    fn time_lord_of(
        self,
        chart: &Document,
        system: DashaSystem,
        rules: DashaRules,
        lots: LotRequest,
    ) -> Result<Option<DashaCursor>, Error> {
        if system == DashaSystem::Firdaria {
            // The Sun begins a day birth's firdaria and the Moon a night
            // one's (`03-design/hellenistic-firdaria.md`).
            return FirdariaDasha::new(
                self.sect_luminary(chart, lots)?,
                chart.foundation.instant,
                rules.year_length,
                self.context.settings().dasha.firdaria_nodes,
            )
            .map(|dasha| Some(DashaCursor::Firdaria(dasha)));
        }
        if system == DashaSystem::Decennials {
            // The luminary of the sect is the apheta (VI.5,
            // `03-design/hellenistic-decennials.md`).
            let order = Self::decennial_order_of(chart, self.sect_luminary(chart, lots)?)?;
            return Self::decennials_in(chart, order, rules, self.decennial_division())
                .map(|dasha| Some(DashaCursor::Decennials(dasha)));
        }
        if !teistro_dasha::TIME_LORDS.contains(&system) {
            return Ok(None);
        }
        let start = self.time_lord_start(chart, system, lots)?;
        Ok(teistro_dasha::time_lord(
            system,
            start,
            chart.foundation.instant,
            rules.year_length,
        ))
    }

    /// The Karaka dasha of a founded chart (BPHS ch. 46 v. 178,
    /// `03-design/dasha-kernels.md`): the chara karakas of the settings'
    /// `jaimini.chara_karakas` scheme from the Atmakaraka down, each for the
    /// signs from the lagna to its own, divided as `dasha.karaka_division`
    /// says (crux C737).
    fn karaka_dasha_of(
        self,
        foundation: &ChartFoundation,
        rules: DashaRules,
    ) -> Result<GrahaDasha, Error> {
        let settings = self.context.settings();
        let states = state(foundation, settings)?;
        let karakas = crate::rules_bridge::ruled(foundation, &states, settings)?;
        let lagna = karakas.lagna();
        let eight = counts_eight(&karakas, settings.jaimini.chara_karakas);
        let lords = karakas
            .chara_karaka_ranking(eight)
            .into_iter()
            .map(|graha| {
                let sign = karakas.placement(teistro_rules::Body::Graha(graha)).sign;
                (graha, f64::from(teistro_dasha::karaka_years(lagna, sign)))
            })
            .collect();
        GrahaDasha::new(
            lords,
            foundation.instant,
            rules.year_length,
            settings.dasha.karaka_division,
            rules.after_cycle,
        )
    }

    /// The Tara dasha of a founded chart (BPHS ch. 46 vv. 207 to 209,
    /// `03-design/dasha-kernels.md`): Vimshottari's lords and years from the
    /// strongest of the seven in a kendra from the lagna, by `shadbala`
    /// under the settings' `dasha.strongest_graha` (crux C735), its
    /// antardashas Vimshottari's (ch. 51 v. 1) and with no balance at birth
    /// (C736).
    ///
    /// # Errors
    ///
    /// A chart with none of the seven in a kendra, `UNSUPPORTED`: v. 209
    /// gives the dasha only to a chart with one.
    fn tara_dasha_of(
        self,
        foundation: &ChartFoundation,
        rules: DashaRules,
        shadbala: &ShadbalaReading,
    ) -> Result<GrahaDasha, Error> {
        let settings = self.context.settings();
        let states = state(foundation, settings)?;
        let houses = crate::rules_bridge::ruled(foundation, &states, settings)?;
        let measure = settings.dasha.strongest_graha;
        let grahas: Vec<(Graha, teistro_core::house::House, f64)> = shadbala
            .grahas
            .iter()
            .map(|entry| {
                let strength = match measure {
                    StrongestGraha::ShadbalaRatio => entry.rupas / entry.required_rupas,
                    _ => entry.virupas,
                };
                let house = houses
                    .placement(teistro_rules::Body::Graha(entry.graha))
                    .house;
                (entry.graha, house, strength)
            })
            .collect();
        let lords = teistro_dasha::tara_lords(&grahas).ok_or_else(|| {
            Error::unsupported(
                "the Tara dasha is a chart's with a graha in a kendra from the lagna (BPHS \
                 ch. 46 v. 209), and none of the seven stands in one",
            )
            .with_field("system")
        })?;
        GrahaDasha::new(
            lords,
            foundation.instant,
            rules.year_length,
            GrahaDivision::Proportional,
            rules.after_cycle,
        )
    }

    /// The Naisargika dasha of a founded chart (BPHS ch. 43 vv. 16 and 17,
    /// `03-design/dasha-kernels.md`): the seven in their natural order, each
    /// for its natural years, from birth. Its antardashas are as the
    /// settings' `dasha.naisargika_division` says (crux C743): ch. 51 vv. 13
    /// to 16's shares by default, from the grahas' signs and their shadbala
    /// in rupas, which is computed only then.
    fn naisargika_dasha_of(
        self,
        foundation: &ChartFoundation,
        rules: DashaRules,
        shadbala: &dyn Fn() -> Result<ShadbalaReading, Error>,
    ) -> Result<GrahaDasha, Error> {
        let settings = self.context.settings();
        let lords = teistro_dasha::NAISARGIKA_LORDS.to_vec();
        let division = match settings.dasha.naisargika_division {
            NaisargikaDivision::Proportional => GrahaDivision::Proportional,
            NaisargikaDivision::Equal => GrahaDivision::Equal,
            _ => {
                let shadbala = shadbala()?;
                let states = state(foundation, settings)?;
                let chart = crate::rules_bridge::ruled(foundation, &states, settings)?;
                let givers: Vec<teistro_dasha::Giver> = lords
                    .iter()
                    .map(|&(graha, years)| teistro_dasha::Giver {
                        graha: Some(graha),
                        sign: chart.placement(teistro_rules::Body::Graha(graha)).sign,
                        years,
                        strength: shadbala
                            .grahas
                            .iter()
                            .find(|entry| entry.graha == graha)
                            .map_or(0.0, |entry| entry.rupas),
                    })
                    .collect();
                let shares = teistro_dasha::ayurdaya_shares(&givers, settings.dasha.ayurdaya_place);
                let seats = lords
                    .iter()
                    .map(|&(graha, years)| (graha, None, years))
                    .collect();
                return GrahaDasha::with_shares(
                    seats,
                    shares,
                    foundation.instant,
                    rules.year_length,
                    rules.after_cycle,
                );
            }
        };
        GrahaDasha::new(
            lords,
            foundation.instant,
            rules.year_length,
            division,
            rules.after_cycle,
        )
    }

    /// The ayurdaya dasha of a chart (BPHS ch. 46 vv. 201 to 203,
    /// `03-design/dasha-kernels.md`), which v. 201 names by its span and
    /// v. 203 the ashtavarga dasha: each giver's years of the span the
    /// settings' `dasha.ayurdaya_span` names, the strongest of the lagna,
    /// the Sun and the Moon's by default (ch. 43 vv. 30 to 32), under the
    /// reductions `dasha.ayurdaya_readings` reads (crux C742); from that
    /// strongest, then the kendras, panapharas and apoklimas from it by
    /// strength (v. 202); the antardashas ch. 51 vv. 13 to 16's shares,
    /// several in one place as `dasha.ayurdaya_place` reads it (C741). The
    /// strengths are C308's, the grahas' shadbala and the lagna's Bhava
    /// bala in rupas, as `longevity.choice` weighs them.
    ///
    /// # Errors
    ///
    /// The lagna, the Sun and the Moon equally strong, `UNSUPPORTED`: v.
    /// 202 begins from the one strongest.
    fn ayurdaya_dasha_of(
        self,
        chart: &Document,
        rules: DashaRules,
        shadbala: &ShadbalaReading,
    ) -> Result<GrahaDasha, Error> {
        use teistro_rules::longevity::{AyurdayaRules, Giver as Contributor};
        let settings = self.context.settings();
        let foundation = &chart.foundation;
        let bhava_bala = match &chart.bhava_bala {
            Some(reading) => reading.clone(),
            None => Self::bhava_bala_of(foundation, settings, shadbala)?,
        };
        let mut whole = chart.clone().with_shadbala(shadbala.clone());
        if whole.state.is_none() {
            whole = whole.with_state(state(foundation, settings)?);
        }
        let inputs = crate::rules_bridge::RuleInputs::of(&whole)?.under(settings)?;
        let evaluator = inputs.evaluator(teistro_rules::Readings::default());
        let readings = match settings.dasha.ayurdaya_readings {
            AyurdayaReadings::JatakaParijata => AyurdayaRules::PARIJATA,
            _ => AyurdayaRules::default(),
        };
        let spans = evaluator.ayurdaya(readings);
        let strengths = evaluator.strengths();
        let lagna_strength = bhava_bala
            .bhavas
            .first()
            .map(|first| first.virupas / 60.0)
            .ok_or_else(|| Error::internal("a Bhava bala reads the first bhava"))?;
        let strength_of = |giver: Contributor| match giver {
            Contributor::Graha(graha) => strengths
                .of
                .get(teistro_rules::Body::Graha(graha).index())
                .copied()
                .flatten(),
            Contributor::Lagna => Some(lagna_strength),
        };
        // v. 202's first, and ch. 43 vv. 30 to 32's span with it.
        let three = [
            (Contributor::Lagna, &spans.amsayu),
            (Contributor::Graha(Graha::Sun), &spans.pindayu),
            (Contributor::Graha(Graha::Moon), &spans.nisargayu),
        ];
        let mut weighed = three.map(|(giver, span)| (giver, span, strength_of(giver)));
        weighed.sort_by(|a, b| b.2.unwrap_or(f64::MIN).total_cmp(&a.2.unwrap_or(f64::MIN)));
        let [(first, named, best), (_, _, second), _] = weighed;
        if best.is_none() || best == second {
            return Err(Error::unsupported(
                "the ayurdaya dasha begins from the strongest of the lagna, the Sun and the \
                 Moon (BPHS ch. 46 v. 202), and two of them are equally strong",
            )
            .with_field("system"));
        }
        let span = match settings.dasha.ayurdaya_span {
            AyurdayaSpan::Pindayu => &spans.pindayu,
            AyurdayaSpan::Amsayu => &spans.amsayu,
            AyurdayaSpan::Nisargayu => &spans.nisargayu,
            _ => named,
        };
        let chart_of = evaluator.chart();
        let givers: Vec<teistro_dasha::Giver> = span
            .contributions
            .iter()
            .map(|contribution| {
                let body = match contribution.giver {
                    Contributor::Graha(graha) => teistro_rules::Body::Graha(graha),
                    Contributor::Lagna => teistro_rules::Body::Lagna,
                };
                teistro_dasha::Giver {
                    graha: match contribution.giver {
                        Contributor::Graha(graha) => Some(graha),
                        Contributor::Lagna => None,
                    },
                    sign: chart_of.placement(body).sign,
                    years: contribution.net,
                    strength: strength_of(contribution.giver).unwrap_or(0.0),
                }
            })
            .collect();
        let at = span
            .contributions
            .iter()
            .position(|contribution| contribution.giver == first)
            .ok_or_else(|| Error::internal("a span counts the lagna, the Sun and the Moon"))?;
        GrahaDasha::ayurdaya(
            &givers,
            at,
            settings.dasha.ayurdaya_place,
            foundation.instant,
            rules.year_length,
            rules.after_cycle,
        )
    }

    /// The luminary of a chart's sect, read under the request's lot rules
    /// as the lots are: the Sun by day, the Moon by night.
    fn sect_luminary(self, chart: &Document, lots: LotRequest) -> Result<Graha, Error> {
        Ok(match self.lots_with_request(chart, &[], lots)?.sect {
            Sect::Day => Graha::Sun,
            Sect::Night => Graha::Moon,
        })
    }

    /// The seven in the order the decennials run from `apheta`, by their
    /// longitudes on the chart.
    fn decennial_order_of(
        chart: &Document,
        apheta: Graha,
    ) -> Result<[Graha; teistro_dasha::DECENNIAL_STARS], Error> {
        let places = chart
            .foundation
            .grahas
            .iter()
            .filter(|position| CHALDEAN_ORDER.contains(&position.graha))
            .map(|position| (position.graha, position.longitude_deg))
            .collect::<Vec<_>>();
        teistro_dasha::decennial_order(apheta, &places)
    }

    /// The decennials of a chart in `order`, under `rules`' year.
    fn decennials_in(
        chart: &Document,
        order: [Graha; teistro_dasha::DECENNIAL_STARS],
        rules: DashaRules,
        division: DecennialDivision,
    ) -> Result<DecennialDasha, Error> {
        DecennialDasha::new(order, chart.foundation.instant, rules.year_length, division)
    }

    /// How the settings divide the decennials below the second level.
    fn decennial_division(self) -> DecennialDivision {
        self.context.settings().dasha.decennial_division
    }

    /// The sign a time lord starts from: the Ascendant's for the profected
    /// year (IV.11); the Lot of Fortune's or Daimon's for releasing, read
    /// under `lots`, and, when the two lots share a sign, the one the
    /// settings' `releasing_shared_sign` names (IV.4, crux C223).
    fn time_lord_start(
        self,
        chart: &Document,
        system: DashaSystem,
        lots: LotRequest,
    ) -> Result<Rashi, Error> {
        if system == DashaSystem::Profection {
            return Ok(Rashi::of_longitude(self.angles(chart)?.ascendant_deg));
        }
        let read = self.lots_with_request(chart, &[Lot::Fortune, Lot::Daimon], lots)?;
        let sign = |lot: Lot| {
            read.lots
                .iter()
                .find(|placed| placed.lot == lot)
                .map(|placed| placed.place.sign)
                .ok_or_else(|| Error::internal("the lots read leave out one asked for"))
        };
        let fortune = sign(Lot::Fortune)?;
        if system == DashaSystem::ReleasingFortune {
            return Ok(fortune);
        }
        let daimon = sign(Lot::Daimon)?;
        let shared = self.context.settings().dasha.releasing_shared_sign;
        Ok(
            if daimon == fortune && shared == ReleasingSharedSign::Next {
                step(daimon, Direction::Forward, 1)
            } else {
                daimon
            },
        )
    }

    /// An id that is neither a catalogued dasha system nor one this context
    /// registered, refused with the systems it can compute.
    fn not_registered(self, id: KeyId) -> Error {
        Error::invalid_arg(format!(
            "id {:#010x} is not a dasha system this context knows",
            id.bits()
        ))
        .with_detail(teistro_core::error::Detail::UnknownKey)
        .with_hint(format!(
            "the dashas built are {}",
            self.computable().join(", ")
        ))
    }

    /// Every system this context computes: the catalogued rows, then the
    /// registered ones.
    fn computable(self) -> Vec<String> {
        teistro_dasha::systems()
            .map(|system| system.key().to_owned())
            .chain(
                self.context
                    .dashas()
                    .iter()
                    .map(|(_, definition)| definition.key().to_owned()),
            )
            .collect()
    }

    /// The system a catalogue names and no row implements, refused with the
    /// systems this build does implement.
    fn not_built(system: DashaSystem) -> Error {
        let built: Vec<&str> = teistro_dasha::systems().map(DashaSystem::key).collect();
        Error::unsupported(format!(
            "{} is a dasha the catalogue names and this build does not compute yet",
            system.key()
        ))
        .with_hint(if Self::is_annual(system) {
            format!(
                "{} divides one year: read it with sdk.chart().annual_dasha",
                system.key()
            )
        } else {
            format!("the dashas built are {}", built.join(", "))
        })
    }

    /// Whether `system` divides one year, which `annual_dasha` reads; no
    /// system does in a build without Tajika.
    fn is_annual(system: DashaSystem) -> bool {
        #[cfg(feature = "tajika")]
        let annual = teistro_tajika::ANNUAL_DASHAS.contains(&system);
        #[cfg(not(feature = "tajika"))]
        let annual = {
            let _ = system;
            false
        };
        annual
    }

    /// The birth a nakshatra-seeded dasha reads: the instant, the Moon, and
    /// the Moon's span when the balance is temporal.
    fn birth_of(foundation: &ChartFoundation, moon_span: Option<Interval>) -> Result<Birth, Error> {
        let moon = foundation
            .graha(Graha::Moon)
            .ok_or_else(|| Error::internal("a founded chart places the Moon"))?;
        Ok(Birth {
            instant: foundation.instant,
            moon: Nas::try_from_degrees(moon.longitude_deg)?,
            moon_span,
        })
    }

    /// The nakshatra-seeded dasha of a founded chart, from its Moon, on the
    /// row its rules choose.
    fn dasha_of(
        foundation: &ChartFoundation,
        system: DashaSystem,
        rules: DashaRules,
        moon_span: Option<Interval>,
    ) -> Result<Dasha, Error> {
        let row = teistro_dasha::row(system, rules.ashtottari_grouping)
            .ok_or_else(|| Self::not_built(system))?;
        Dasha::new(row, &Self::birth_of(foundation, moon_span)?, rules)
    }

    /// The Kalachakra of a founded chart, from its Moon.
    fn kalachakra_of(
        foundation: &ChartFoundation,
        rules: KalachakraRules,
        moon_span: Option<Interval>,
    ) -> Result<KalachakraDasha, Error> {
        KalachakraDasha::new(&Self::birth_of(foundation, moon_span)?, rules)
    }

    /// The sign-based dasha of a founded chart, from the chart a rashi dasha
    /// reads: the lagna's sign, the grahas' signs and dignities under the
    /// settings, the navamsa lagna, and the arudha lagna.
    fn rashi_dasha_of(
        self,
        foundation: &ChartFoundation,
        system: DashaSystem,
        rules: DashaRules,
        rashi: RashiRules,
    ) -> Result<RashiDasha, Error> {
        let row = teistro_dasha::rashi_row(system).ok_or_else(|| Self::not_built(system))?;
        self.rashi_dasha_of_row(foundation, row, rules, rashi)
    }

    /// The sign-based dasha of a founded chart under a row, shipped or a
    /// consumer's.
    ///
    /// The chart a rashi dasha reads is the same either way — the lagna's
    /// sign, the grahas' signs and dignities under the settings, the navamsa
    /// lagna and the arudha lagna — so it is assembled once here and the
    /// row is the only thing that differs.
    /// What a sign dasha reads of a founded chart: the lagna's sign, the
    /// grahas' signs and dignities under the settings, the navamsa lagna
    /// and the arudha lagna. One assembly, for the dashas and for the
    /// Jaimini significators they start from.
    fn rashi_chart(self, foundation: &ChartFoundation) -> Result<RashiChart, Error> {
        self.rashi_chart_with(foundation, &state(foundation, self.context.settings())?)
    }

    /// [`rashi_chart`](Self::rashi_chart) over states already computed.
    fn rashi_chart_with(
        self,
        foundation: &ChartFoundation,
        states: &[GrahaState],
    ) -> Result<RashiChart, Error> {
        let lagna = Rashi::from_id(u16::from(foundation.lagna_sign_index()))
            .ok_or_else(|| Error::internal("a lagna in no sign"))?;
        let settings = self.context.settings();
        let mut chart = placed_chart(lagna, states, settings.jaimini.node_co_lordship)?;
        chart.navamsa_lagna = varga_chart(foundation, Axis::chosen(Varga::D9, settings)?)?
            .lagna
            .sign;
        // Brahma is read from the chart it then starts a dasha in, so the
        // chart is assembled first and the sign filled in after.
        chart.brahma = brahma(
            &chart,
            &degrees_in_sign(foundation)?,
            settings.jaimini.node_co_lordship,
            settings.jaimini.brahma,
        )
        .sign(&chart);
        Ok(chart)
    }

    /// A founded chart's Jaimini significators: its **karakamsha**, the
    /// Atmakaraka's navamsha sign with every graha's house from it in both
    /// charts, and its **Brahma graha**, the planet the Sthira dasa starts
    /// from, under the settings' `jaimini.brahma` rule and
    /// `jaimini.node_co_lordship` (`03-design/jaimini-significators.md`);
    /// with its graha arudhas, and BPHS ch. 32's **sthira karakas** and the
    /// **karaka bhavas** counted from them, the father's karaka the stronger
    /// of the Sun and Venus and the mother's of the Moon and Mars by the
    /// sign strength Brahma is chosen by (crux C408).
    ///
    /// The Atmakaraka is the one the settings' `jaimini.chara_karakas`
    /// scheme ranks first, seven karakas or eight.
    ///
    /// A document read with [`ChartRequest::with_jaimini`] answers with its
    /// own `jaimini` section, the reading under the settings it was cast
    /// with; any other is computed under this context's.
    ///
    /// ```
    /// # use teistro::{ChartRequest, Context, Ephemeris, UtcOffset};
    /// # use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
    /// let sdk = Context::builder().ephemeris([Ephemeris::Test]).build()?;
    /// let kathmandu = Place::new(
    ///     Latitude::literal(27.7172),
    ///     Longitude::literal(85.324),
    ///     Altitude::literal(1400.0),
    /// );
    /// let request = ChartRequest::at(kathmandu, UtcOffset::literal(5, 45, 0));
    /// let chart = sdk.chart().reading(JulianDay::<Utc>::literal(2_451_545.0), &request)?.value;
    /// let jaimini = sdk.chart().jaimini(&chart)?;
    /// // Every graha has a house from the karakamsha in both charts.
    /// assert!(jaimini.karakamsha.in_rasi.iter().all(|house| (1..=12).contains(house)));
    /// // Brahma is either found, or its absence says why.
    /// assert_eq!(jaimini.brahma.graha.is_none(), jaimini.brahma.none.is_some());
    /// // The father's sthira karaka is the Sun or Venus, whichever is stronger.
    /// let father = &jaimini.sthira_karakas[0];
    /// assert!(father.candidates.contains(&father.graha));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A chart whose states cannot be computed, or whose divisional charts
    /// cannot be cast.
    pub fn jaimini(
        self,
        chart: &Document,
    ) -> Result<teistro_dasha::jaimini::JaiminiReading, Error> {
        match &chart.jaimini {
            Some(reading) => Ok(reading.clone()),
            None => self.jaimini_of(&chart.foundation),
        }
    }

    /// A founded chart's Jaimini significators, which a reading's `jaimini`
    /// section and [`jaimini`](Self::jaimini) both answer: the states are
    /// computed once, for the karakas and for the chart Brahma is read in.
    fn jaimini_of(
        self,
        foundation: &ChartFoundation,
    ) -> Result<teistro_dasha::jaimini::JaiminiReading, Error> {
        let settings = self.context.settings();
        let states = state(foundation, settings)?;
        let ruled = crate::rules_bridge::ruled(foundation, &states, settings)?;
        let placed = |graha: Graha| ruled.placement(teistro_rules::Body::Graha(graha));
        let atmakaraka = holder(
            &ruled,
            settings.jaimini.chara_karakas,
            CharaKaraka::Atmakaraka,
        )?;
        let signs = GRAHAS_IN_ORDER.map(|graha| placed(graha).sign);
        let navamshas = GRAHAS_IN_ORDER.map(|graha| placed(graha).navamsha);
        let degrees = degrees_in_sign(foundation)?;
        let rashi = self.rashi_chart_with(foundation, &states)?;
        Ok(JaiminiReading {
            karakamsha: karakamsha(atmakaraka, &signs, &navamshas),
            brahma: brahma(
                &rashi,
                &degrees,
                settings.jaimini.node_co_lordship,
                settings.jaimini.brahma,
            ),
            graha_arudhas: graha_arudhas(
                &rashi,
                settings.jaimini.node_co_lordship,
                settings.jaimini.graha_arudha_exception,
            ),
            sthira_karakas: sthira_karakas(&rashi),
            karaka_bhavas: karaka_bhavas(&rashi),
        })
    }

    #[cfg(feature = "remedies")]
    /// The graha a founded chart's chara kāraka scheme names `karaka`, under
    /// the settings' `jaimini.chara_karakas`, as [`jaimini`](Self::jaimini)
    /// names the Atmakaraka.
    pub(crate) fn karaka_of(
        self,
        foundation: &ChartFoundation,
        karaka: CharaKaraka,
    ) -> Result<Graha, Error> {
        let settings = self.context.settings();
        let states = state(foundation, settings)?;
        let ruled = crate::rules_bridge::ruled(foundation, &states, settings)?;
        holder(&ruled, settings.jaimini.chara_karakas, karaka)
    }

    /// Each sign's pada lord in a read document under the settings'
    /// `jaimini.node_co_lordship` (crux C135), which the rules' padas count
    /// to: the catalogue's lords under its default.
    fn pada_lords_of(self, document: &Document) -> Result<[Graha; 12], Error> {
        let co_lordship = self.context.settings().jaimini.node_co_lordship;
        let lagna = Rashi::from_id(u16::from(document.foundation.lagna_sign_index()))
            .ok_or_else(|| Error::internal("a lagna in no sign"))?;
        // `RuleInputs::of` has refused a document without its states, so an
        // error here is the assembly's own and is not papered over.
        let states = document.state.as_deref().unwrap_or_default();
        let chart = placed_chart(lagna, states, co_lordship)?;
        Ok(pada_lords(&chart, co_lordship))
    }

    fn rashi_dasha_of_row(
        self,
        foundation: &ChartFoundation,
        row: &teistro_dasha::RashiRow,
        rules: DashaRules,
        rashi: RashiRules,
    ) -> Result<RashiDasha, Error> {
        let chart = self.rashi_chart(foundation)?;
        RashiDasha::new(
            row,
            &chart,
            foundation.instant,
            rules.year_length,
            rules.after_cycle,
            rashi,
        )
    }

    /// The natal document a stored [`GocharSidecar`](crate::GocharSidecar)
    /// opens to, for the transit operations — [`gochar`](Self::gochar),
    /// [`sade_sati`](Self::sade_sati), [`hits`](Self::hits) and
    /// [`sarvatobhadra`](Self::sarvatobhadra) — to read on any later day
    /// without the chart's input (`03-design/gochar-sidecar.md`).
    ///
    /// Refused unless this context's settings are the ones the chart was
    /// computed under: a transit is founded in this context's zodiac and
    /// counted against the sidecar's natal signs, and under another
    /// ayanamsha or frame the two would not be one zodiac.
    ///
    /// ```no_run
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// # use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
    /// # use teistro::{ChartRequest, Context, Ephemeris, GocharRequest, GocharSidecar, UtcOffset};
    /// let sdk = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
    /// let place = Place::new(Latitude::try_new(27.7)?, Longitude::try_new(85.3)?, Altitude::try_new(1400.0)?);
    /// let read = sdk.chart().reading(
    ///     JulianDay::literal(2_447_995.489_583_333_5),
    ///     &ChartRequest::at(place, UtcOffset::literal(5, 45, 0)).with_panchanga(),
    /// )?;
    /// // When the chart is computed: keep the sidecar's text and the chart's hash.
    /// let stored = GocharSidecar::cut(&read.value, &read.provenance)?.to_text();
    /// let chart = read.provenance.content_hash;
    ///
    /// // On any later day: read it back, check it is the chart's, open it.
    /// let sidecar = GocharSidecar::read(&stored)?;
    /// sidecar.check_chart(chart)?;
    /// let natal = sdk.chart().natal(&sidecar)?;
    /// let today = sdk.chart().gochar(&natal, &GocharRequest::at(JulianDay::<Utc>::literal(2_461_000.5)))?;
    /// # let _ = today;
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` naming `sidecar.settings` when the sidecar was cut under
    /// other settings than this context's.
    pub fn natal(self, sidecar: &crate::GocharSidecar) -> Result<Document, Error> {
        let settings = self.context.settings_hash();
        if sidecar.settings() != settings {
            return Err(Error::invalid_arg(format!(
                "the sidecar's chart was computed under the settings {}, and this context's \
                 are {settings}",
                sidecar.settings()
            ))
            .with_field("sidecar.settings")
            .with_hint(
                "open it with a context built with the settings the chart was computed under",
            ));
        }
        Ok(sidecar.natal())
    }

    /// Gochar: the grahas in transit at each instant asked for, each read
    /// from the natal chart's reference sign — its Moon's by Phaladeepika
    /// ch. 26 v. 1 — with its good houses, its vedha and who obstructs it,
    /// under the settings' `gochar` group (`03-design/gochar.md`).
    ///
    /// The transit charts are founded at the natal place in one batch, so a
    /// year of daily snapshots is one founder's work; a transit's sign and
    /// degrees do not depend on a clock, so none is asked for.
    ///
    /// ```no_run
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// # use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
    /// # use teistro::{ChartRequest, Context, Ephemeris, GocharRequest, UtcOffset};
    /// # use teistro::gochar::Verdict;
    /// let sdk = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
    /// let place = Place::new(Latitude::try_new(27.7)?, Longitude::try_new(85.3)?, Altitude::try_new(1400.0)?);
    /// let natal = sdk
    ///     .chart()
    ///     .reading(JulianDay::literal(2_447_995.489_583_333_5), &ChartRequest::at(place, UtcOffset::literal(5, 45, 0)))?
    ///     .value;
    /// let today = sdk.chart().gochar(&natal, &GocharRequest::at(JulianDay::<Utc>::literal(2_461_000.5)))?;
    /// let good = today.value[0].grahas.iter().filter(|g| g.verdict == Verdict::Good).count();
    /// # let _ = good;
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Whatever founding a transit chart refuses, such as an instant the
    /// ephemeris does not cover.
    pub fn gochar(
        self,
        natal: &Document,
        request: &crate::gochar_request::GocharRequest,
    ) -> Result<Envelope<Vec<teistro_gochar::GocharReading>>, Error> {
        let reference = crate::gochar_request::reference(&natal.foundation, request.from())?;
        let settings = self.context.settings();
        let rules = teistro_gochar::GocharRules::of(settings);
        // The natal prastara once for the batch, when the Ashtakavarga's
        // reading was asked for.
        let prastara = request
            .ashtakavarga()
            .then(|| {
                Self::ashtakavarga_chart_of(&natal.foundation).map(|chart| {
                    teistro_strength::ashtakavarga::prastara(
                        &chart,
                        settings.strength.moon_bindu_from_jupiter,
                    )
                })
            })
            .transpose()?;
        // The grahas' places alone, every instant in one request: a
        // reading reads nothing else of a transit chart, so founding one
        // (its day, houses and lagna) would be work thrown away.
        let place = natal.foundation.place;
        let read = self.transiting(|founder| founder.longitudes(request.instants(), &place))?;
        let readings = read
            .value
            .iter()
            .map(|longitudes| {
                crate::gochar_request::reading(longitudes, reference, rules, prastara.as_ref())
            })
            .collect();
        Ok(Envelope::sealing(
            readings,
            self.transit_stamped(read.provenance),
        ))
    }

    /// Every ingress, station and aspect to a natal point of a window,
    /// against a natal chart: the transit hit list
    /// (`03-design/transit-hit-list.md`), sorted by instant, then graha,
    /// then kind. A request naming them adds the kinds the list has gained
    /// since ([`HitKind::DEFAULT`](crate::HitKind::DEFAULT) are the four it
    /// began with): a graha entering a new sign of a divisional chart, the
    /// Moon's phases and its returns to the natal phase, and an eclipse
    /// falling on a natal point.
    ///
    /// Each sign and nakshatra is the one a chart founded at that instant
    /// would give — the search reads the chart's own zodiac, not a frame's
    /// mean-ayanamsha reading — and a retrograde re-entry is its own event,
    /// entering the sign before the line it crossed.
    ///
    /// ```no_run
    /// # use teistro::{Context, Document, Ephemeris, HitRequest};
    /// # use teistro::gochar::hits::HitEvent;
    /// # use teistro::quantity::{JulianDay, Utc};
    /// # fn main() -> Result<(), teistro::Error> {
    /// # let sdk = Context::builder().ephemeris([Ephemeris::None]).build()?;
    /// # let natal: Document = todo!();
    /// let year = HitRequest::between(JulianDay::<Utc>::literal(2_460_676.5), JulianDay::literal(2_461_041.5));
    /// for hit in sdk.chart().hits(&natal, &year)?.value {
    ///     if let HitEvent::SignIngress { into, .. } = hit.event {
    ///         println!("{:?} enters {into:?} at {}", hit.graha, hit.instant.get());
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// A request [`HitRequest::check`](crate::HitRequest::check) refuses; whatever the search refuses,
    /// such as a window the ephemeris does not cover.
    pub fn hits(
        self,
        natal: &Document,
        request: &crate::hit_request::HitRequest,
    ) -> Result<Envelope<Vec<teistro_gochar::hits::Hit>>, Error> {
        self.hits_many([natal], request).map(|found| {
            let provenance = found.provenance.clone();
            let one = found.value.into_iter().next().unwrap_or_default();
            Envelope::sealing(one, provenance)
        })
    }

    /// [`ChartArea::hits`] for many natal charts over one window, **searching
    /// the sky once**: each graha's longitude is scanned one time for every
    /// chart, its ingresses and stations — which are the sky's and not a
    /// chart's — are refined once and handed to each, and only the aspects
    /// to each chart's own points are refined per chart. One list per
    /// chart, in the order given.
    ///
    /// Under a topocentric frame the sky is the observer's, so the charts
    /// are searched once per place instead; the envelope's provenance is
    /// the first place's.
    ///
    /// ```no_run
    /// # use teistro::{Context, Document, Ephemeris, HitRequest};
    /// # use teistro::quantity::{JulianDay, Utc};
    /// # fn main() -> Result<(), teistro::Error> {
    /// # let sdk = Context::builder().ephemeris([Ephemeris::None]).build()?;
    /// # let family: Vec<Document> = todo!();
    /// let year = HitRequest::between(JulianDay::<Utc>::literal(2_460_676.5), JulianDay::literal(2_461_041.5));
    /// let lists = sdk.chart().hits_many(&family, &year)?.value;
    /// assert_eq!(lists.len(), family.len());
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// As [`ChartArea::hits`]; no chart at all is `INVALID_ARG` naming `natals`.
    pub fn hits_many<'d>(
        self,
        natals: impl IntoIterator<Item = &'d Document>,
        request: &crate::hit_request::HitRequest,
    ) -> Result<Envelope<Vec<Vec<teistro_gochar::hits::Hit>>>, Error> {
        use crate::hit_request::groups;
        use teistro_gochar::hits::{self, Hit, NatalPoint};

        request.check()?;
        let natals: Vec<&Document> = natals.into_iter().collect();
        if natals.is_empty() {
            return Err(
                Error::invalid_arg("no natal chart to search the transits against")
                    .with_field("natals"),
            );
        }
        let topocentric = self.transit_centre() == Centre::Topocentric;
        // The midheaven is no field of a chart, so it is read from each
        // chart's angles, and only when it is asked for.
        let midheavens = if request.points().contains(&NatalPoint::Midheaven) {
            natals
                .iter()
                .map(|natal| self.angles(natal).map(|angles| Some(angles.midheaven_deg)))
                .collect::<Result<Vec<_>, Error>>()?
        } else {
            vec![None; natals.len()]
        };
        // An eclipse is the Earth's and not a place's: found once for the
        // batch, and only its luminary's place read per group.
        let eclipses = self.hit_eclipses(request)?;
        let mut lists: Vec<Vec<Hit>> = vec![Vec::new(); natals.len()];
        let mut provenance = None;
        for (place, members) in groups(&natals, topocentric) {
            let (found, stamp) = self.group_hits(
                request,
                (&natals, &midheavens),
                (&place, &members),
                &eclipses,
            )?;
            for (only, hit) in found {
                // An event of the sky goes to every chart of the group; an
                // aspect, a phase return or an eclipse on a natal point to
                // its own chart alone.
                let to: &[usize] = match &only {
                    Some(chart) => std::slice::from_ref(chart),
                    None => &members,
                };
                for chart in to {
                    if let Some(list) = lists.get_mut(*chart) {
                        list.push(hit);
                    }
                }
            }
            provenance.get_or_insert(stamp);
        }
        for list in &mut lists {
            hits::sort(list);
        }
        let provenance = provenance
            .ok_or_else(|| Error::internal("a batch of charts was searched in no group"))?;
        Ok(Envelope::sealing(lists, self.transit_stamped(provenance)))
    }

    /// One group's hits, each with the one chart it belongs to, or `None`
    /// for an event of the sky every chart of the group shares: the
    /// graha's crossings and stations in one scan each, the Moon's
    /// elongation in one scan of its own, and the luminary's place at
    /// every eclipse of the window.
    fn group_hits(
        self,
        request: &crate::hit_request::HitRequest,
        (natals, midheavens): (&[&Document], &[Option<f64>]),
        (place, members): (&Place, &[usize]),
        eclipses: &[crate::hit_request::SkyEclipse],
    ) -> Result<crate::hit_request::GroupHits, Error> {
        use crate::hit_request::{
            HitKind, eclipse_hits, hit_of, lattices_of, phase_hit_of, phase_lattices_of,
        };
        use teistro_gochar::hits::Hit;

        let meanings = lattices_of(
            request,
            self.context.settings(),
            natals,
            midheavens,
            members,
        )?;
        let lattices: Vec<_> = meanings.iter().map(|(_, lattice)| *lattice).collect();
        // The Moon's phases and each chart's phase return are lines of its
        // elongation from the Sun, one scan of their own.
        let phase_meanings = phase_lattices_of(request, natals, members)?;
        let phase_lattices: Vec<_> = phase_meanings.iter().map(|(_, lattice)| *lattice).collect();
        let instants: Vec<JulianDay<Utc>> =
            eclipses.iter().map(|eclipse| eclipse.instant()).collect();
        let (found, phased, luminaries) = self.transiting(|founder| {
            let window = (request.from(), request.to());
            let found = founder.transit_events(
                place,
                request.grahas(),
                &lattices,
                request.asks(HitKind::Station),
                window,
            )?;
            let phased = if phase_lattices.is_empty() {
                Vec::new()
            } else {
                founder
                    .elongation_events(place, &phase_lattices, window)?
                    .value
            };
            // The luminaries in the chart's zodiac, as a chart founded at
            // the greatest moment places them.
            let luminaries = if instants.is_empty() {
                Vec::new()
            } else {
                founder.longitudes(&instants, place)?.value
            };
            Ok((found, phased, luminaries))
        })?;
        let as_hit = |event: &teistro_chart::foundation::TransitEvent, happened| Hit {
            instant: event.instant,
            graha: event.graha,
            event: happened,
        };
        let mut hits: Vec<(Option<usize>, Hit)> = found
            .value
            .iter()
            .filter_map(|event| {
                let (happened, only) = hit_of(event, &meanings, request)?;
                Some((only, as_hit(event, happened)))
            })
            .collect();
        hits.extend(phased.iter().filter_map(|event| {
            let (happened, only) = phase_hit_of(event, &phase_meanings)?;
            Some((only, as_hit(event, happened)))
        }));
        hits.extend(
            eclipse_hits(
                request,
                (natals, midheavens, members),
                eclipses,
                &luminaries,
            )?
            .into_iter()
            .map(|(chart, hit)| (Some(chart), hit)),
        );
        Ok((hits, found.provenance))
    }

    /// The eclipses whose greatest moment falls in a hit list's window,
    /// when the request asks for either kind (C421): the almanac's own
    /// search over the same window, geocentric, under
    /// `panchanga.eclipse_shadow`, the greatest moment's UT1 read as UTC as
    /// the almanac's eclipses read it.
    ///
    /// # Errors
    ///
    /// A context with no ephemeris, or a classical one, whose eclipse is
    /// its own method (C188), `UNSUPPORTED` naming `kinds`.
    fn hit_eclipses(
        self,
        request: &crate::hit_request::HitRequest,
    ) -> Result<Vec<crate::hit_request::SkyEclipse>, Error> {
        use crate::hit_request::{HitKind, SkyEclipse};
        if !request.asks_eclipses() {
            return Ok(Vec::new());
        }
        let provider = self.context.ephemeris().ok_or_else(no_ephemeris)?;
        let settings = self.context.settings();
        let delta_t = self.context.delta_t();
        let sky = self.context.completion_over(provider);
        if sky.capabilities().astronomy == Astronomy::Classical {
            return Err(Error::unsupported(
                "a classical astronomy's eclipse is its own method, which a hit list does not read",
            )
            .with_field("kinds"));
        }
        let search = Eclipses::new(&sky, delta_t)
            .with_shadow(ShadowRule::of_setting(settings.panchanga.eclipse_shadow)?);
        let (from, to) = (
            JulianDay::<Ut1>::literal(request.from().get()),
            JulianDay::<Ut1>::literal(request.to().get()),
        );
        let mut found = Vec::new();
        if request.asks(HitKind::SolarEclipse) {
            for eclipse in search.solar_between(from, to)? {
                found.push(SkyEclipse::Solar {
                    greatest: JulianDay::<Utc>::literal(eclipse.greatest.get()),
                    kind: eclipse.kind,
                });
            }
        }
        if request.asks(HitKind::LunarEclipse) {
            for eclipse in search.lunar_between(from, to)? {
                found.push(SkyEclipse::Lunar {
                    greatest: JulianDay::<Utc>::literal(eclipse.greatest.get()),
                    kind: eclipse.kind,
                });
            }
        }
        Ok(found)
    }

    /// Saturn's **Sade Sati** and smaller spells from the natal Moon over a
    /// window (`03-design/sade-sati.md`): every period reaching into it,
    /// **whole** — its first entry and last exit, however far outside the
    /// window — with each phase and every retrograde re-entry as a visit
    /// of its own.
    ///
    /// No classical verse names the seven and a half years, so this is
    /// practice's definition (C147): Saturn in the 12th, 1st and 2nd signs
    /// from the natal Moon, the phases rising, peak and setting; the
    /// request reckons by the Moon's degree instead, counts from the lagna,
    /// or names other smaller spells than the 4th and 8th.
    ///
    /// ```no_run
    /// # use teistro::{Context, Document, Ephemeris, SadeSatiRequest};
    /// # use teistro::quantity::{JulianDay, Utc};
    /// # fn main() -> Result<(), teistro::Error> {
    /// # let sdk = Context::builder().ephemeris([Ephemeris::None]).build()?;
    /// # let natal: Document = todo!();
    /// let now = JulianDay::<Utc>::literal(2_461_000.5);
    /// let report = sdk.chart().sade_sati(&natal, &SadeSatiRequest::at(now))?.value;
    /// if let Some(phase) = report.phase_at(now) {
    ///     let whole = &report.sade_sati[0];
    ///     println!("{phase:?}, from {:?} to {:?}", whole.begins(), whole.ends());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// A request [`SadeSatiRequest::check`](crate::SadeSatiRequest::check) refuses; whatever the search
    /// refuses, such as a window the ephemeris does not cover.
    pub fn sade_sati(
        self,
        natal: &Document,
        request: &crate::sade_sati_request::SadeSatiRequest,
    ) -> Result<Envelope<teistro_gochar::sade_sati::Report>, Error> {
        let found = self.sade_sati_many([natal], request)?;
        let provenance = found.provenance.clone();
        let one = found
            .value
            .into_iter()
            .next()
            .ok_or_else(|| Error::internal("one chart was asked about and none answered"))?;
        Ok(Envelope::sealing(one, provenance))
    }

    /// [`ChartArea::sade_sati`] for many natal charts over one window,
    /// scanning Saturn **once** for all of them: under whole signs every
    /// chart reads the same crossings, and under the degree reckoning
    /// each chart's own lattice is tested in the same scan. One report per
    /// chart, in the order given; a topocentric frame searches once per
    /// place.
    ///
    /// # Errors
    ///
    /// As [`ChartArea::sade_sati`]; no chart at all is `INVALID_ARG`
    /// naming `natals`.
    pub fn sade_sati_many<'d>(
        self,
        natals: impl IntoIterator<Item = &'d Document>,
        request: &crate::sade_sati_request::SadeSatiRequest,
    ) -> Result<Envelope<Vec<teistro_gochar::sade_sati::Report>>, Error> {
        use crate::hit_request::groups;
        use crate::sade_sati_request::lattices_of;
        use teistro_gochar::sade_sati::Report;

        request.check()?;
        let natals: Vec<&Document> = natals.into_iter().collect();
        if natals.is_empty() {
            return Err(
                Error::invalid_arg("no natal chart to read Saturn's spells against")
                    .with_field("natals"),
            );
        }
        let coverage = self
            .context
            .ephemeris()
            .ok_or_else(no_ephemeris)?
            .capabilities()
            .jd_range;
        let topocentric = self.transit_centre() == Centre::Topocentric;
        let mut reports: Vec<Option<Report>> = vec![None; natals.len()];
        let mut provenance = None;
        for (place, members) in groups(&natals, topocentric) {
            let (lattices, charts) = lattices_of(request, &natals, &members)?;
            let (periods, founded) =
                self.saturn_periods(&place, request, &lattices, &charts, coverage)?;
            for (chart, periods) in charts.iter().zip(periods) {
                if let Some(slot) = reports.get_mut(chart.index) {
                    *slot = Some(Report::new(chart.reference, request.reckoning(), periods));
                }
            }
            provenance.get_or_insert(founded);
        }
        let reports = reports
            .into_iter()
            .map(|report| report.ok_or_else(|| Error::internal("a chart was searched in no group")))
            .collect::<Result<Vec<_>, Error>>()?;
        let provenance = provenance
            .ok_or_else(|| Error::internal("a batch of charts was searched in no group"))?;
        Ok(Envelope::sealing(reports, self.transit_stamped(provenance)))
    }

    /// The periods of `request` for each of `charts`, from one scan of
    /// Saturn at `place`, widened until every one is whole or the
    /// ephemeris ends.
    fn saturn_periods(
        self,
        place: &Place,
        request: &crate::sade_sati_request::SadeSatiRequest,
        lattices: &[Lattice],
        charts: &[crate::sade_sati_request::Charted],
        coverage: (f64, f64),
    ) -> Result<(Vec<teistro_gochar::sade_sati::Periods>, Provenance), Error> {
        use crate::sade_sati_request::{Widening, crossings_of};
        use teistro_gochar::sade_sati::{self, Outcome, Searched};

        let asked = (request.start(), request.end());
        let mut widening = Widening::new(asked, coverage);
        loop {
            let window = widening.window();
            let found = self.transiting(|founder| {
                founder.transit_events(place, &[Graha::Saturn], lattices, false, window)
            })?;
            let crossings = crossings_of(&found.value, lattices.len());
            let (before, after) = widening.at_coverage();
            let mut periods = Vec::with_capacity(charts.len());
            let (mut wider_before, mut wider_after) = (false, false);
            for chart in charts {
                let searched = Searched::new(
                    crossings.get(chart.lattice).map_or(&[][..], Vec::as_slice),
                    chart.origin_deg,
                )
                .at_coverage(before, after);
                match sade_sati::periods(&searched, asked, request.spells())? {
                    Outcome::Found(found) => periods.push(found),
                    Outcome::Widen { before, after } => {
                        wider_before |= before;
                        wider_after |= after;
                    }
                }
            }
            if !(wider_before || wider_after) {
                return Ok((periods, found.provenance));
            }
            widening.widen(wider_before, wider_after)?;
        }
    }

    /// Saturn's spells over a window for each of the twelve signs taken as
    /// a janma rashi, Aries to Pisces, with no birth chart: each Sade Sati
    /// and each smaller spell reaching into the window, whole, with its
    /// phases' dates (#542). One scan of Saturn answers all twelve.
    ///
    /// The houses are counted from the sign, so the request's reference is
    /// the Moon's sign and its reckoning whole signs; a degree reckoning
    /// needs a birth chart, [`ChartArea::sade_sati`]'s.
    ///
    /// ```no_run
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// # use teistro::catalogue::Rashi;
    /// # use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place};
    /// # use teistro::{Context, Ephemeris, SadeSatiRequest};
    /// let sdk = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
    /// let kathmandu = Place::new(
    ///     Latitude::literal(27.7172),
    ///     Longitude::literal(85.324),
    ///     Altitude::literal(1400.0),
    /// );
    /// // 2020 to 2032.
    /// let window = SadeSatiRequest::between(
    ///     JulianDay::literal(2_458_849.5),
    ///     JulianDay::literal(2_463_232.5),
    /// );
    /// let signs = sdk.chart().sade_sati_of_signs(&kathmandu, &window)?.value;
    /// let pisces = &signs[Rashi::Pisces as usize];
    /// println!("{:?}", pisces.sade_sati[0].begins());
    /// # }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`ChartArea::sade_sati`]; a reckoning by degree, or a reference
    /// other than the Moon, is `INVALID_ARG` naming `reckoning` or
    /// `countedFrom`.
    pub fn sade_sati_of_signs(
        self,
        place: &Place,
        request: &crate::sade_sati_request::SadeSatiRequest,
    ) -> Result<Envelope<Vec<teistro_gochar::sade_sati::Report>>, Error> {
        use crate::sade_sati_request::Charted;
        use teistro_gochar::sade_sati::{Reckoning, Report};
        use teistro_gochar::{GocharFrom, Reference};

        request.check()?;
        if request.reckoning() != Reckoning::Sign {
            return Err(Error::invalid_arg(
                "a sign has no degree to reckon from: ask with a birth chart",
            )
            .with_field("reckoning"));
        }
        if request.from() != GocharFrom::Moon {
            return Err(
                Error::invalid_arg("a sign is read as the Moon's").with_field("countedFrom")
            );
        }
        let coverage = self
            .context
            .ephemeris()
            .ok_or_else(no_ephemeris)?
            .capabilities()
            .jd_range;
        let charts: Vec<Charted> = Rashi::ALL
            .iter()
            .enumerate()
            .map(|(index, rashi)| Charted {
                index,
                reference: Reference::moon(*rashi),
                origin_deg: f64::from(*rashi as u16) * 30.0,
                lattice: 0,
            })
            .collect();
        let (periods, provenance) =
            self.saturn_periods(place, request, &[Lattice::SIGNS], &charts, coverage)?;
        let reports = charts
            .iter()
            .zip(periods)
            .map(|(chart, periods)| Report::new(chart.reference, Reckoning::Sign, periods))
            .collect();
        Ok(Envelope::sealing(reports, self.transit_stamped(provenance)))
    }

    /// Where a founded chart places one of the grahas.
    fn longitude_of(chart: &Document, graha: Graha) -> Result<f64, Error> {
        chart
            .foundation
            .graha(graha)
            .map(|placed| placed.longitude_deg)
            .ok_or_else(|| Error::internal(format!("a founded chart places {graha:?}")))
    }

    /// A founded chart's angles — its ascendant, its midheaven and the
    /// obliquity they were built on — in its own zodiac, as it was founded.
    ///
    /// By the sphere from its instant and place, which needs no
    /// ephemeris; or, for a chart whose provider **defined** its angles (a
    /// classical text, whose Lagna and meridian are its own reckoning,
    /// `03-design/classical-chart.md` §5), from this context's provider,
    /// which must be that one. A module whose source names its own
    /// division reads the midheaven from here: the Tajika sahams read a
    /// house's Sripati mid-point whatever chalit the profile gives.
    ///
    /// ```
    /// # use teistro::{ChartRequest, Context, Ephemeris, UtcOffset};
    /// # use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
    /// let sdk = Context::builder().ephemeris([Ephemeris::Test]).build().unwrap();
    /// let kathmandu = Place::new(
    ///     Latitude::literal(27.7172),
    ///     Longitude::literal(85.324),
    ///     Altitude::literal(1400.0),
    /// );
    /// let request = ChartRequest::at(kathmandu, UtcOffset::literal(5, 45, 0));
    /// let chart = sdk.chart().reading(JulianDay::<Utc>::literal(2_451_545.0), &request).unwrap().value;
    /// let angles = sdk.chart().angles(&chart).unwrap();
    /// assert!((angles.ascendant_deg - chart.foundation.lagna_deg).abs() < 1e-9);
    /// ```
    ///
    /// # Errors
    ///
    /// An instant outside the Delta T model's range, a chart the polar
    /// policy refuses, or — for a chart whose angles were its provider's —
    /// a context with no ephemeris, or one whose provider does not define
    /// them.
    pub fn angles(self, chart: &Document) -> Result<ChartAngles, Error> {
        let foundation = &chart.foundation;
        if !foundation.angles_are_the_providers() {
            return angles_of(
                foundation,
                self.context.delta_t(),
                self.context.settings().houses.polar_policy,
            );
        }
        // The angles read no clock, so the zone the founder is given is
        // immaterial to them.
        let angles = self.founding(&UtcOffset::UTC, |founder| {
            founder.providers_angles_at(foundation.instant, &foundation.place, &foundation.zodiac)
        })?;
        Ok(angles)
    }

    /// The seven planets' **essential dignities** in a chart you founded:
    /// house, exaltation, triplicity, term and face, detriment and fall,
    /// each a flag, and a score (`03-design/essential-dignities.md`).
    ///
    /// The sect is read by the request's rule, Valens's horizon unless
    /// asked otherwise (crux C209), and the answer reports it with the
    /// rules and scores it was read under. The longitudes are the chart's
    /// own, in its zodiac: a tropical chart reads the Western dignities.
    /// The horizon is read from the chart's own angles ([`ChartArea::angles`]),
    /// so it needs **no ephemeris** unless they were its provider's.
    ///
    /// ```
    /// # use teistro::{ChartRequest, Context, Ephemeris, UtcOffset};
    /// # use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
    /// use teistro::catalogue::Graha;
    /// use teistro::{DignityRequest, Sect, SectRule};
    ///
    /// let sdk = Context::builder().ephemeris([Ephemeris::Test]).build().unwrap();
    /// let kathmandu = Place::new(
    ///     Latitude::literal(27.7172),
    ///     Longitude::literal(85.324),
    ///     Altitude::literal(1400.0),
    /// );
    /// let request = ChartRequest::at(kathmandu, UtcOffset::literal(5, 45, 0));
    /// // 12:00 UTC is 17:45 in Kathmandu, after a January sunset.
    /// let chart = sdk.chart().reading(JulianDay::<Utc>::literal(2_451_545.0), &request).unwrap().value;
    /// let read = sdk.chart().dignities(&chart, &DignityRequest::default()).unwrap();
    /// assert_eq!((read.sect, read.sect_rule), (Sect::Night, SectRule::Horizon));
    /// // The chart's own sunset agrees, a quarter of an hour on.
    /// let lit = DignityRequest::default().with_sect_rule(SectRule::Daylight);
    /// assert_eq!(sdk.chart().dignities(&chart, &lit).unwrap().sect, Sect::Night);
    /// let saturn = read.planets[0];
    /// assert_eq!(saturn.planet, Graha::Saturn);
    /// assert_eq!(saturn.score, saturn.dignity.score(&read.scores));
    /// ```
    ///
    /// # Errors
    ///
    /// A chart that does not place one of the seven, or whatever
    /// [`ChartArea::angles`] refuses.
    pub fn dignities(self, chart: &Document, request: &DignityRequest) -> Result<Dignities, Error> {
        request.read(&self.chart_sky(chart)?)
    }

    /// Every planet's **chain of dispositors** in a chart you founded, each
    /// the ruler of the sign the one before stands in, followed until one
    /// repeats; where each chain stops, a planet in its own sign or a cycle
    /// of planets reported whole; and the **final dispositor** when every
    /// chain stops at one planet in its own sign
    /// (`03-design/essential-dignities.md` §Dispositors, C413 to C416).
    ///
    /// The bodies are the seven, and Uranus, Neptune and Pluto when the
    /// chart placed them ([`ChartRequest::with_outer_planets`]); the nodes
    /// rule no sign and are not read. [`Rulers::Modern`] needs the outer
    /// three. The longitudes are the chart's own, in its zodiac, as
    /// [`ChartArea::dignities`] reads them, whose answer carries the
    /// traditional chains too. It needs **no ephemeris**.
    ///
    /// ```
    /// # use teistro::{ChartRequest, Context, Ephemeris, UtcOffset};
    /// # use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
    /// use teistro::Rulers;
    ///
    /// let sdk = Context::builder().ephemeris([Ephemeris::Test]).build().unwrap();
    /// let london = Place::new(Latitude::literal(51.5), Longitude::literal(-0.12), Altitude::literal(20.0));
    /// let request = ChartRequest::at(london, UtcOffset::literal(0, 0, 0));
    /// let chart = sdk.chart().reading(JulianDay::<Utc>::literal(2_451_545.0), &request).unwrap().value;
    /// let read = sdk.chart().dispositions(&chart, Rulers::Traditional).unwrap();
    /// assert_eq!(read.chains.len(), 7);
    /// if let Some(last) = read.final_dispositor {
    ///     assert!(read.chains.iter().all(|one| one.end.own_sign() == Some(last)));
    /// }
    /// // The modern rulers need the outer planets the chart did not place.
    /// assert!(sdk.chart().dispositions(&chart, Rulers::Modern).is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` naming `planets` when the rulers name a planet the
    /// chart does not place.
    pub fn dispositions(self, chart: &Document, rulers: Rulers) -> Result<Dispositions, Error> {
        let foundation = &chart.foundation;
        let bodies: Vec<(Graha, f64)> = foundation
            .grahas
            .iter()
            .chain(&foundation.outer)
            .filter(|at| !matches!(at.graha, Graha::Rahu | Graha::Ketu))
            .map(|at| (at.graha, at.longitude_deg))
            .collect();
        teistro_hellenistic::dispositions(&bodies, rulers).map_err(|why| {
            if rulers == Rulers::Modern && foundation.outer.is_empty() {
                why.with_hint(
                    "found the chart with the outer planets, `ChartRequest::with_outer_planets`",
                )
            } else {
                why
            }
        })
    }

    /// Both halves of Lilly's table in a chart you founded: the
    /// **essential dignities** and the **accidental fortitudes** — the
    /// house a planet is counted in, its motion, its place about the Sun,
    /// its partile aspects, a siege and three fixed stars
    /// (`03-design/essential-dignities.md` §Accidental fortitudes).
    ///
    /// The houses are Lilly's Regiomontanus unless the profile overrides
    /// the division under `houses.module_overrides.hellenistic`, and the
    /// answer carries the cusps and the division they are of, with
    /// everything else it was read from (`Fortitudes::sky`). Regulus, Spica and Algol are read at
    /// their apparent places of the chart's date, in its zodiac, by the
    /// SDK's own star catalogue. Like [`ChartArea::dignities`] it needs
    /// **no ephemeris**.
    ///
    /// ```
    /// # use teistro::{ChartRequest, Context, Ephemeris, UtcOffset};
    /// # use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
    /// use teistro::catalogue::{Graha, HouseSystem};
    /// use teistro::FortitudeRequest;
    ///
    /// let sdk = Context::builder().ephemeris([Ephemeris::Test]).build().unwrap();
    /// let london = Place::new(
    ///     Latitude::literal(51.5),
    ///     Longitude::literal(-0.12),
    ///     Altitude::literal(20.0),
    /// );
    /// let request = ChartRequest::at(london, UtcOffset::literal(0, 0, 0));
    /// let chart = sdk.chart().reading(JulianDay::<Utc>::literal(2_451_545.0), &request).unwrap().value;
    /// let read = sdk.chart().fortitudes(&chart, &FortitudeRequest::default()).unwrap();
    /// assert_eq!(read.sky.houses, HouseSystem::Regiomontanus);
    /// let sun = &read.planets[3];
    /// assert_eq!(sun.planet, Graha::Sun);
    /// assert!(read.net(Graha::Sun).is_some());
    /// // Lilly's almuten of the figure holds the greatest net.
    /// let greatest = read.almutens.figure.totals.iter().copied().max();
    /// for lord in read.almutens.figure.almutens() {
    ///     assert_eq!(read.net(lord), greatest);
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// As [`ChartArea::dignities`]; a chart that does not place the North
    /// Node; and `UNSUPPORTED` for a chart whose angles were its
    /// provider's own reckoning, whose cusps the sphere does not
    /// reproduce.
    pub fn fortitudes(
        self,
        chart: &Document,
        request: &FortitudeRequest,
    ) -> Result<Fortitudes, Error> {
        request.read(&self.chart_sky(chart)?, &self.accidental_sky(chart)?)
    }

    /// Lilly's **considerations before judgement** of a horary figure
    /// (*Christian Astrology* I.XIX): whether it is radical, the
    /// Ascendant's and the Moon's degrees, the Moon's course to the end of
    /// her sign, the seventh house and Alkindi's cautions, each reported as
    /// the facts it rests on and none folded into a verdict
    /// (`03-design/hellenistic-considerations.md`).
    ///
    /// The lord of the hour is the chart's own planetary hour, under the
    /// settings' `hora_reckoning`; everything else is read from
    /// [`ChartArea::fortitudes`] under `request`. Like it, it needs **no
    /// ephemeris**: the Moon's course is projected from the chart's places
    /// at their present speeds, within a hundredth of a degree over two
    /// days of a geocentric chart. Read a figure geocentrically, as
    /// Lilly's ephemerides were; a topocentric Moon swings with parallax
    /// by up to a degree a day, which the projection does not follow.
    ///
    /// ```
    /// # use teistro::{ChartRequest, Context, Ephemeris, UtcOffset};
    /// # use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
    /// use teistro::{ConsiderationRules, FortitudeRequest};
    ///
    /// let sdk = Context::builder().ephemeris([Ephemeris::Test]).build().unwrap();
    /// let london = Place::new(
    ///     Latitude::literal(51.5),
    ///     Longitude::literal(-0.12),
    ///     Altitude::literal(20.0),
    /// );
    /// let request = ChartRequest::at(london, UtcOffset::literal(0, 0, 0));
    /// let chart = sdk.chart().reading(JulianDay::<Utc>::literal(2_451_545.0), &request).unwrap().value;
    /// let read = sdk
    ///     .chart()
    ///     .considerations(&chart, &FortitudeRequest::default(), ConsiderationRules::LILLY)
    ///     .unwrap();
    /// // The figure is radical exactly when some ground holds.
    /// assert_eq!(read.radicality.radical(), !read.radicality.grounds.is_empty());
    /// // Void of course means no aspect perfects before she leaves her sign.
    /// assert_eq!(read.moon.course.void(), read.moon.course.next.is_none());
    /// ```
    ///
    /// # Errors
    ///
    /// As [`ChartArea::fortitudes`].
    pub fn considerations(
        self,
        chart: &Document,
        request: &FortitudeRequest,
        rules: ConsiderationRules,
    ) -> Result<Considerations, Error> {
        let fortitudes = self.fortitudes(chart, request)?;
        considerations(&fortitudes, chart.foundation.timing.hora.lord, rules)
    }

    /// Whether a horary matter is brought to pass
    /// (`03-design/hellenistic-perfection.md`): the relations between the
    /// querent's and the quesited's significators — named in `asked`, or
    /// the lords of the Ascendant and of the house of the matter — each
    /// reported with
    /// what it rests on and never summed into a verdict — the application
    /// and which of Lilly's three it is, the separation still inside the
    /// moieties, each prohibition, frustration and refranation before it,
    /// each translation of light and, when they do not apply, each
    /// collection.
    ///
    /// The timeline is searched on the ephemeris from the chart's instant
    /// to the rules' horizon (unset, until the swifter significator leaves
    /// its sign at its present motion, crux C232; never more than ten
    /// years): every pair of the seven's
    /// Ptolemaic aspects, and the significators' stations, so a
    /// refranation is seen where it happens. The dignities a reception
    /// reads are `request`'s. Read a horary figure geocentrically, as
    /// Lilly's ephemerides were.
    ///
    /// ```no_run
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// # use teistro::{ChartRequest, Context, Ephemeris, UtcOffset};
    /// # use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
    /// use teistro::{FortitudeRequest, House, PerfectionRequest};
    ///
    /// let sdk = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
    /// let london = Place::new(Latitude::try_new(51.5)?, Longitude::try_new(-0.12)?, Altitude::try_new(0.0)?);
    /// let figure = sdk
    ///     .chart()
    ///     .reading(JulianDay::<Utc>::literal(2_461_000.25), &ChartRequest::at(london, UtcOffset::UTC))?
    ///     .value;
    /// // "Shall I marry?": the Ascendant's lord and the seventh's.
    /// let marriage = PerfectionRequest::of_house(House::try_new(7)?);
    /// let matter = sdk.chart().perfection(&figure, &FortitudeRequest::default(), &marriage)?;
    /// if let Some(application) = matter.application {
    ///     println!("{:?} in {:.1} days, {} impediment(s) first", application.aspect, application.days, matter.impediments.len());
    /// }
    /// # }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`ChartArea::fortitudes`]; a request
    /// [`PerfectionRequest::from_json`] refuses; a significator outside
    /// the seven, or one planet for both, named `querent` or `quesited`;
    /// and the search's own, such as a window the ephemeris does not
    /// cover.
    pub fn perfection(
        self,
        chart: &Document,
        request: &FortitudeRequest,
        asked: &PerfectionRequest,
    ) -> Result<Matter, Error> {
        self.perfection_in(chart, &self.fortitudes(chart, request)?, asked)
    }

    /// [`ChartArea::perfection`] over fortitudes already read for the
    /// chart, so a caller holding them pays for the search alone.
    ///
    /// # Errors
    ///
    /// As [`ChartArea::perfection`], but for the fortitudes' own.
    pub fn perfection_in(
        self,
        chart: &Document,
        fortitudes: &Fortitudes,
        asked: &PerfectionRequest,
    ) -> Result<Matter, Error> {
        let (querent, quesited) = asked.significators(fortitudes)?;
        let rules = asked.rules;
        let dignities = &fortitudes.dignities;
        let places = dignities
            .planets
            .each_ref()
            .map(|planet| planet.longitude_deg);
        let speeds = fortitudes.sky.speeds_deg_per_day;
        let horizon = rules
            .horizon_for(&places, &speeds, querent, quesited)?
            .min(PERFECTION_HORIZON_CAP_DAYS);
        let foundation = &chart.foundation;
        let from = foundation.instant;
        let to = JulianDay::<Utc>::literal(from.get() + horizon);
        let found = self.founding(&UtcOffset::UTC, |founder| {
            founder.contact_events(
                &foundation.place,
                &CHALDEAN_ORDER,
                &[querent, quesited],
                (from, to),
            )
        })?;
        let days = |instant: JulianDay<Utc>| (instant.get() - from.get()).max(0.0);
        let mut contacts = Vec::new();
        for event in &found.value.contacts {
            if let Some(aspect) = teistro_hellenistic::aspect_at(event.separation_deg) {
                let [first, second] = event.planets;
                contacts.push(teistro_hellenistic::Contact::new(
                    first,
                    second,
                    aspect,
                    days(event.instant),
                )?);
            }
        }
        let mut stations = Vec::new();
        for event in &found.value.stations {
            if let TransitEventKind::Station { kind, .. } = event.kind {
                stations.push(teistro_hellenistic::Station::new(
                    event.graha,
                    days(event.instant),
                    kind == StationKind::Retrograde,
                )?);
            }
        }
        let timeline =
            teistro_hellenistic::AspectTimeline::new(places, speeds, horizon, contacts, stations)?;
        teistro_hellenistic::perfection(
            &timeline,
            querent,
            quesited,
            &teistro_hellenistic::Standing::of(fortitudes),
            &rules,
        )
    }

    /// The **lots** Valens gives, in a chart you founded: each the distance
    /// between two of its points counted from a third, the night's arc
    /// taken in a night chart (`03-design/hellenistic-lots.md`).
    ///
    /// Read under Valens's rules: his horizon for the sect, and Fortune
    /// reversed by night, as Daimon is counted the other way
    /// ([`ChartArea::lots_with_request`] reads them otherwise). Each lot is
    /// computed once however many read it, and each answer names its sign,
    /// that sign's lord and its place counted in whole signs from the
    /// ascendant. Like [`ChartArea::dignities`] it needs **no ephemeris**.
    ///
    /// ```
    /// # use teistro::{ChartRequest, Context, Ephemeris, UtcOffset};
    /// # use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
    /// use teistro::{Lot, Sect};
    ///
    /// let sdk = Context::builder().ephemeris([Ephemeris::Test]).build().unwrap();
    /// let kathmandu = Place::new(
    ///     Latitude::literal(27.7172),
    ///     Longitude::literal(85.324),
    ///     Altitude::literal(1400.0),
    /// );
    /// let request = ChartRequest::at(kathmandu, UtcOffset::literal(5, 45, 0));
    /// let chart = sdk.chart().reading(JulianDay::<Utc>::literal(2_451_545.0), &request).unwrap().value;
    /// let read = sdk.chart().lots(&chart, &[Lot::Fortune, Lot::Daimon]).unwrap();
    /// assert_eq!(read.sect, Sect::Night);
    /// assert!(read.fortune_reversed);
    /// // Daimon is Fortune reflected in the ascendant.
    /// let ascendant = sdk.chart().angles(&chart).unwrap().ascendant_deg;
    /// let (fortune, daimon) = (read.lots[0].place.longitude_deg, read.lots[1].place.longitude_deg);
    /// let gap = (fortune + daimon - 2.0 * ascendant).rem_euclid(360.0);
    /// assert!(gap < 1e-9 || gap > 360.0 - 1e-9);
    /// ```
    ///
    /// # Errors
    ///
    /// As [`ChartArea::dignities`].
    pub fn lots(self, chart: &Document, which: &[Lot]) -> Result<LotReading, Error> {
        self.lots_with_request(chart, which, LotRequest::VALENS)
    }

    /// The lots asked for, under a stated sect rule and Fortune's rule by
    /// night: Lilly's, the same by day and night, or Valens's own at
    /// *Anthologies* III.11, reversed while the Moon is up.
    ///
    /// # Errors
    ///
    /// As [`ChartArea::lots`].
    pub fn lots_with_request(
        self,
        chart: &Document,
        which: &[Lot],
        request: LotRequest,
    ) -> Result<LotReading, Error> {
        teistro_hellenistic::lots(&self.lot_sky(chart)?, which, request)
    }

    /// Where a lot of the caller's own falls: another author's, or one
    /// Valens gives by the native rather than the sect, over the same
    /// points and request.
    ///
    /// # Errors
    ///
    /// As [`ChartArea::lots`]; and a planet outside the seven or an
    /// unreadable fixed degree, named by the point it stands in.
    pub fn lot_place(
        self,
        chart: &Document,
        formula: &LotFormula,
        request: LotRequest,
    ) -> Result<LotPlace, Error> {
        teistro_hellenistic::lot_place(&self.lot_sky(chart)?, formula, request)
    }

    /// Where one point a lot is counted from falls on a chart: the
    /// Ascendant, a planet, a lot under `request`, an exaltation or a
    /// fixed degree, with its sign, lord and whole-sign house.
    ///
    /// # Errors
    ///
    /// As [`ChartArea::lots`]; and a planet outside the seven or an
    /// unreadable fixed degree, named `point`.
    pub fn point_place(
        self,
        chart: &Document,
        point: LotPoint,
        request: LotRequest,
    ) -> Result<LotPlace, Error> {
        teistro_hellenistic::point_place(&self.lot_sky(chart)?, point, request)
    }

    /// Valens's decennials begun from any of the seven: his apheta when
    /// the luminary of the sect is "badly situated", which he leaves to
    /// judgement (VI.5, crux C227), or any star a consumer reads from. The
    /// others follow by their longitudes on the chart, under the
    /// `DECENNIALS` system's year and the settings' division.
    ///
    /// ```
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// use teistro::catalogue::Graha;
    /// use teistro::dasha::Timeline;
    /// use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
    /// use teistro::{ChartRequest, Context, Ephemeris, UtcOffset};
    ///
    /// let sdk = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
    /// let place = Place::new(
    ///     Latitude::try_new(51.5)?,
    ///     Longitude::try_new(-0.12)?,
    ///     Altitude::try_new(0.0)?,
    /// );
    /// let birth = JulianDay::<Utc>::literal(2_451_545.25);
    /// let chart = sdk
    ///     .chart()
    ///     .reading(birth, &ChartRequest::at(place, UtcOffset::UTC))?
    ///     .value;
    /// // Begun from Jupiter, which takes the first 10 years 9 months.
    /// let decennials = sdk.chart().decennials_from(&chart, Graha::Jupiter)?;
    /// assert_eq!(decennials.order()[0], Graha::Jupiter);
    /// let first = decennials.mahadasha(0, 0).map(|period| period.lord);
    /// assert_eq!(first, Some(Graha::Jupiter));
    /// # }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// An `apheta` outside the seven, named `apheta`; a chart that does
    /// not place the seven, named `places`.
    pub fn decennials_from(self, chart: &Document, apheta: Graha) -> Result<DecennialDasha, Error> {
        let rules = DashaRules::of(&self.context.settings().dasha, DashaSystem::Decennials);
        let order = Self::decennial_order_of(chart, apheta)?;
        Self::decennials_in(chart, order, rules, self.decennial_division())
    }

    /// The profected year counted from any point of a chart rather than
    /// the Ascendant: Valens profects from "every point", the Sun, the
    /// Moon, Fortune and Daimon among them (*Anthologies* IV.11). It
    /// starts at the point's sign at birth, one sign a year, each year
    /// the `PROFECTION` system's year length in the context's settings;
    /// a lot is read under `request`. The catalogue's `PROFECTION`
    /// member is this from the Ascendant.
    ///
    /// ```
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// use teistro::catalogue::{Graha, Rashi};
    /// use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
    /// use teistro::{ChartRequest, Context, Ephemeris, LotPoint, LotRequest, UtcOffset};
    ///
    /// let sdk = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
    /// let place = Place::new(
    ///     Latitude::try_new(51.5)?,
    ///     Longitude::try_new(-0.12)?,
    ///     Altitude::try_new(0.0)?,
    /// );
    /// let birth = JulianDay::<Utc>::literal(2_451_545.25);
    /// let chart = sdk
    ///     .chart()
    ///     .reading(birth, &ChartRequest::at(place, UtcOffset::UTC))?
    ///     .value;
    /// let moon = LotPoint::Planet(Graha::Moon);
    /// let years = sdk.chart().profection_from(&chart, moon, LotRequest::VALENS)?;
    /// let at_birth = sdk.chart().point_place(&chart, moon, LotRequest::VALENS)?.sign;
    /// assert_eq!(years.start(), at_birth);
    /// // The 13th year comes back to the Moon's sign.
    /// assert_eq!(years.sign_of_year(13), Some(at_birth));
    /// # }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`ChartArea::point_place`]; and a year length of no days.
    pub fn profection_from(
        self,
        chart: &Document,
        point: LotPoint,
        request: LotRequest,
    ) -> Result<ProfectionDasha, Error> {
        let start = self.point_place(chart, point, request)?.sign;
        let rules = DashaRules::of(&self.context.settings().dasha, DashaSystem::Profection);
        Ok(ProfectionDasha::new(
            start,
            chart.foundation.instant,
            rules.year_length,
        ))
    }

    /// What a chart's dignities are read from: the seven's longitudes and
    /// the Sun's place about the horizon.
    fn chart_sky(self, chart: &Document) -> Result<ChartSky, Error> {
        let at = |graha: Graha| Self::longitude_of(chart, graha);
        Ok(ChartSky {
            saturn_deg: at(Graha::Saturn)?,
            jupiter_deg: at(Graha::Jupiter)?,
            mars_deg: at(Graha::Mars)?,
            sun_deg: at(Graha::Sun)?,
            venus_deg: at(Graha::Venus)?,
            mercury_deg: at(Graha::Mercury)?,
            moon_deg: at(Graha::Moon)?,
            sun_altitude_deg: self.altitude_deg(chart, Graha::Sun)?,
            moon_altitude_deg: self.altitude_deg(chart, Graha::Moon)?,
            daylight: chart.foundation.day.part.is_daylight(),
        })
    }

    /// What a chart's accidental fortitudes are read from beside its
    /// longitudes: the seven's motions, the cusps of the module's
    /// division, the angles, the North Node, and the three stars of date
    /// in the chart's zodiac.
    fn accidental_sky(self, chart: &Document) -> Result<AccidentalSky, Error> {
        let foundation = &chart.foundation;
        let settings = self.context.settings();
        let delta_t = self.context.delta_t();
        let system = override_of(settings, teistro_hellenistic::MODULE)
            .unwrap_or(HouseSystem::Regiomontanus);
        let (cusps_deg, houses) =
            cusps_of(foundation, system, delta_t, settings.houses.polar_policy)?;
        let mut speeds_deg_per_day = [0.0; 7];
        for (speed, planet) in speeds_deg_per_day.iter_mut().zip(CHALDEAN_ORDER) {
            *speed = foundation
                .graha(planet)
                .ok_or_else(|| Error::internal(format!("a founded chart places {planet:?}")))?
                .speed_deg_per_day;
        }
        let north_node_deg = foundation
            .graha(Graha::Rahu)
            .ok_or_else(|| {
                Error::invalid_arg("this chart does not place the North Node")
                    .with_field("chart")
                    .with_hint("found it with Rahu among its grahas")
            })?
            .longitude_deg;
        let (tt, _) = tt_of(JulianDay::<Ut1>::literal(foundation.instant.get()), delta_t)?;
        let star = |star: Star| -> Result<f64, Error> {
            let place = place_of(star, tt, &StarOptions::APPARENT)?;
            Ok(foundation.zodiac.of_tropical(place.lon_deg))
        };
        let angles = self.angles(chart)?;
        Ok(AccidentalSky {
            speeds_deg_per_day,
            houses,
            cusps_deg,
            ascendant_deg: angles.ascendant_deg,
            midheaven_deg: angles.midheaven_deg,
            north_node_deg,
            regulus_deg: star(Star::Regulus)?,
            spica_deg: star(Star::Spica)?,
            algol_deg: star(Star::Algol)?,
        })
    }

    /// A body's centre above the true horizon, geocentric and geometric,
    /// read from the chart's own midheaven: the chart's zodiac is shifted
    /// back to the equinox by the body's own two longitudes, so a sidereal
    /// chart reads the same sky.
    fn altitude_deg(self, chart: &Document, body: Graha) -> Result<f64, Error> {
        let placed = chart
            .foundation
            .graha(body)
            .ok_or_else(|| Error::internal(format!("a founded chart places {body:?}")))?;
        let angles = self.angles(chart)?;
        let to_equinox = placed.tropical_deg - placed.longitude_deg;
        Ok(altitude_by_midheaven_deg(
            Spherical {
                lon_deg: placed.tropical_deg,
                lat_deg: placed.latitude_deg,
            },
            angles.midheaven_deg + to_equinox,
            angles.obliquity_deg,
            chart.foundation.place.latitude.get(),
        ))
    }

    /// What a chart's lots are read from: its seven and their altitudes,
    /// and its angles.
    fn lot_sky(self, chart: &Document) -> Result<LotSky, Error> {
        let angles = self.angles(chart)?;
        Ok(LotSky {
            chart: self.chart_sky(chart)?,
            ascendant_deg: angles.ascendant_deg,
            midheaven_deg: angles.midheaven_deg,
        })
    }

    /// Runs a search on a founded chart's **own** sky: its frame,
    /// topocentric when the chart is, and its zodiac on the settings'
    /// ayanamsha basis, so what is found agrees with what the chart placed.
    fn in_chart_sky<R>(
        self,
        foundation: &ChartFoundation,
        search: impl FnOnce(
            &FrameLongitudes<'_, dyn EphemerisProvider + '_>,
            LimbZodiac,
        ) -> Result<R, Error>,
    ) -> Result<R, Error> {
        let provider = self.context.ephemeris().ok_or_else(no_ephemeris)?;
        let settings = self.context.settings();
        let completion = self.context.completion_over(provider);
        let searched = foundation.zodiac.search(
            &completion,
            settings.frame.ayanamsha_basis,
            (self.context.precession()?, self.context.delta_t()),
        )?;
        let (frame, zodiac) = (searched.frame, searched.zodiac);
        let mut longitudes = completion.longitudes(frame);
        if frame.centre == teistro_port_ephemeris::Centre::Topocentric {
            longitudes = longitudes.with_observer(foundation.place);
        }
        search(&longitudes, zodiac)
    }

    /// The Moon's stay in its segment of a wheel around the birth: its
    /// nakshatra on the twenty-seven, or its segment of the twenty-eight
    /// with Abhijit. Searched in the chart's own frame and zodiac:
    /// topocentric when the chart is, since a topocentric Moon can stand a
    /// degree from the geocentric one and move a segment's edge by hours.
    fn moon_span(self, foundation: &ChartFoundation, wheel: Wheel) -> Result<Interval, Error> {
        let moon = Self::birth_of(foundation, None)?.moon;
        self.in_chart_sky(foundation, |longitudes, zodiac| match wheel {
            Wheel::Nakshatras => Ok(nakshatra_at(longitudes, foundation.instant, zodiac)?.whole),
            Wheel::WithAbhijit => moon_between(
                longitudes,
                foundation.instant,
                zodiac,
                wheel.segment(moon).degrees(),
            ),
        })
    }

    /// A stored graha dasha rebuilt from the lords and the whole years its
    /// mahadashas store and the division its second level shows, or its
    /// own when it stores one level (the settings' for Karaka, Vimshottari's
    /// for Tara), so a change of the karaka scheme or the strength measure
    /// since does not move it; an ayurdaya or Naisargika dasha from its
    /// seats and the shares its second level stores.
    fn graha_dasha_from(
        self,
        document: &Document,
        reading: &DashaReading,
        system: DashaSystem,
    ) -> Result<GrahaDasha, Error> {
        if matches!(
            system,
            DashaSystem::Aayu | DashaSystem::Ashtakavarga | DashaSystem::Naisargika
        ) {
            // From the seats and shares its two levels store, which every
            // reading of it holds.
            let stored = reading.graha_shares().ok_or_else(|| {
                Error::invalid_arg(format!(
                    "the document's {} dasha stores fewer than its two levels, which hold \
                     the shares it is rebuilt from",
                    system.key()
                ))
                .with_field("system")
            })?;
            return GrahaDasha::with_shares(
                stored.seats,
                stored.shares,
                document.foundation.instant,
                reading.rules.year_length,
                reading.rules.after_cycle,
            );
        }
        let lords = reading.graha_lords(true).ok_or_else(|| {
            Error::invalid_arg(format!(
                "the document's {} dasha stores no period",
                system.key()
            ))
            .with_field("system")
        })?;
        let division = reading
            .graha_division()
            .unwrap_or(if system == DashaSystem::Tara {
                GrahaDivision::Proportional
            } else {
                self.context.settings().dasha.karaka_division
            });
        GrahaDasha::new(
            lords,
            document.foundation.instant,
            reading.rules.year_length,
            division,
            reading.rules.after_cycle,
        )
    }

    /// The cursor behind a document's dasha: to read deeper than the
    /// document's periods, or the chain running at an instant.
    ///
    /// Rebuilt from the document alone — the rules and the Moon's span it
    /// recorded and the foundation — so a stored document gives the same
    /// periods back whatever the context's settings are now. A sign-based
    /// dasha reads the grahas' dignities under this context's settings, which
    /// are the ones that produced the document unless they have changed.
    ///
    /// # Errors
    ///
    /// A system the document carries no dasha of, named `system`.
    pub fn dasha(
        self,
        document: &Document,
        system: impl Into<DashaName>,
    ) -> Result<DashaCursor, Error> {
        let name = system.into();
        let reading = document
            .dashas
            .iter()
            .find(|reading| reading.system == name)
            .ok_or_else(|| {
                Error::invalid_arg(format!("the document carries no {name} dasha"))
                    .with_field("system")
                    .with_hint("ask for it with ChartRequest::with_dashas")
            })?;
        if let Some(definition) = &reading.definition {
            // A consumer's system rebuilds from the definition the document
            // carries, whatever this context has registered — and from the
            // kernel that definition names, so a sign-based one is not run
            // through the nakshatra-seeded kernel and refused for having no
            // lords.
            if let Some(rashi) = definition.rashi() {
                let rules = reading.rashi.unwrap_or(RashiRules::RECORDING_ENGINE);
                return self
                    .rashi_dasha_of_row(&document.foundation, &rashi.row(), reading.rules, rules)
                    .map(DashaCursor::Rashi);
            }
            let Some(udu) = definition.udu() else {
                return Err(Error::internal("a definition names one of the two kernels"));
            };
            return Dasha::new(
                &udu.row(),
                &Self::birth_of(&document.foundation, reading.moon_span)?,
                reading.rules,
            )
            .map(DashaCursor::Nakshatra);
        }
        let Some(system) = name.catalogued() else {
            return Err(Error::invalid_arg(format!(
                "the document's {name} dasha carries no definition to rebuild it from"
            ))
            .with_field("system"));
        };
        if matches!(
            system,
            DashaSystem::Karaka
                | DashaSystem::Tara
                | DashaSystem::Aayu
                | DashaSystem::Ashtakavarga
                | DashaSystem::Naisargika
        ) {
            return self
                .graha_dasha_from(document, reading, system)
                .map(DashaCursor::Graha);
        }
        if let Some(start) = reading.start_sign() {
            // A time lord rebuilds from the sign its first period names.
            if let Some(cursor) = teistro_dasha::time_lord(
                system,
                start,
                document.foundation.instant,
                reading.rules.year_length,
            ) {
                return Ok(cursor);
            }
        }
        if system == DashaSystem::Decennials {
            // The decennials rebuild from the order their first periods
            // run in and the division their third level shows, or the
            // settings' when they store no third level.
            let order = reading.decennial_order().ok_or_else(|| {
                Error::invalid_arg("the document's decennials store fewer than seven periods")
                    .with_field("system")
            })?;
            let division = reading
                .decennial_division()
                .unwrap_or_else(|| self.decennial_division());
            return Self::decennials_in(document, order, reading.rules, division)
                .map(DashaCursor::Decennials);
        }
        if system == DashaSystem::Firdaria {
            // The firdaria rebuild from the luminary that begins them and
            // the nodes' place their stored round shows.
            return FirdariaDasha::new(
                reading.first_lord,
                document.foundation.instant,
                reading.rules.year_length,
                reading.firdaria_nodes(),
            )
            .map(DashaCursor::Firdaria);
        }
        if teistro_dasha::rashi_row(system).is_some() {
            // A document from before the readings were recorded was computed
            // under the recording engine's.
            let rashi = reading.rashi.unwrap_or(RashiRules::RECORDING_ENGINE);
            return self
                .rashi_dasha_of(&document.foundation, system, reading.rules, rashi)
                .map(DashaCursor::Rashi);
        }
        if let Some(rules) = reading.kalachakra {
            return Self::kalachakra_of(&document.foundation, rules, reading.moon_span)
                .map(DashaCursor::Kalachakra);
        }
        Self::dasha_of(
            &document.foundation,
            system,
            reading.rules,
            reading.moon_span,
        )
        .map(DashaCursor::Nakshatra)
    }

    /// The Ashtakavarga of a founded chart under the settings' reading.
    fn ashtakavarga_of(
        foundation: &ChartFoundation,
        settings: &teistro_core::settings::Settings,
    ) -> Result<AshtakavargaReading, Error> {
        Ok(AshtakavargaReading::of(
            &Self::ashtakavarga_chart_of(foundation)?,
            AshtakavargaRules::of(settings),
        ))
    }

    /// What an Ashtakavarga reads of a founded chart: the lagna's sign and
    /// the seven's.
    fn ashtakavarga_chart_of(foundation: &ChartFoundation) -> Result<AshtakavargaChart, Error> {
        let sign = |index: u8| {
            Rashi::from_id(u16::from(index)).ok_or_else(|| Error::internal("a sign past Pisces"))
        };
        let mut signs = [Rashi::Aries; 7];
        for (slot, graha) in signs.iter_mut().zip(teistro_strength::ashtakavarga::GRAHAS) {
            let position = foundation.graha(graha).ok_or_else(|| {
                Error::internal(format!("a founded chart places {}", graha.key()))
            })?;
            *slot = sign(position.sign_index())?;
        }
        Ok(AshtakavargaChart {
            lagna: sign(foundation.lagna_sign_index())?,
            signs,
        })
    }

    /// The seven strength grahas' signs in each of `vargas`, Sun to Saturn,
    /// each chart under the scheme the settings choose for it
    /// (`vargas.schemes`).
    fn varga_signs<const N: usize, const M: usize>(
        foundation: &ChartFoundation,
        settings: &teistro_core::settings::Settings,
        vargas: [Varga; N],
        grahas: [Graha; M],
    ) -> Result<[[Rashi; M]; N], Error> {
        let mut signs = [[Rashi::Aries; M]; N];
        for (row, varga) in signs.iter_mut().zip(vargas) {
            let placed = varga_chart(foundation, Axis::chosen(varga, settings)?)?;
            for (slot, graha) in row.iter_mut().zip(grahas) {
                *slot = placed.graha(graha).map(|at| at.sign).ok_or_else(|| {
                    Error::internal(format!("a founded chart places {}", graha.key()))
                })?;
            }
        }
        Ok(signs)
    }

    /// The Vimshopaka of a founded chart under the settings' scoring, from
    /// the seven grahas' signs in the sixteen vargas it reads.
    fn vimshopaka_of(
        foundation: &ChartFoundation,
        settings: &teistro_core::settings::Settings,
    ) -> Result<VimshopakaReading, Error> {
        let chart = VimshopakaChart {
            signs: Self::varga_signs(
                foundation,
                settings,
                teistro_strength::vimshopaka::VARGAS,
                teistro_strength::ashtakavarga::GRAHAS,
            )?,
        };
        Ok(VimshopakaReading::of(&chart, settings.strength.vimshopaka))
    }

    /// The dasha phala of a founded chart: the nine grahas' places, dignities
    /// and motions from the state, and their signs in the seven vargas.
    fn dasha_phala_of(
        foundation: &ChartFoundation,
        settings: &teistro_core::settings::Settings,
    ) -> Result<DashaPhalaReading, Error> {
        let states = state(foundation, settings)?;
        let nine = teistro_strength::bhava_bala::NINE;
        let mut grahas = [DashaPhalaGraha {
            longitude: 0.0,
            house: 1,
            dignity: teistro_core::catalogue::Dignity::Neutral,
            retrograde: false,
        }; 9];
        for (slot, graha) in grahas.iter_mut().zip(nine) {
            let position = foundation
                .grahas
                .iter()
                .find(|p| p.graha == graha)
                .ok_or_else(|| {
                    Error::internal(format!("a founded chart places {}", graha.key()))
                })?;
            let at = states
                .iter()
                .find(|s| s.graha == graha)
                .ok_or_else(|| Error::internal(format!("a state for {}", graha.key())))?;
            *slot = DashaPhalaGraha {
                longitude: position.longitude_deg,
                house: at.house,
                dignity: at.dignity,
                retrograde: at.motion.retrograde,
            };
        }
        let chart = DashaPhalaChart {
            grahas,
            vargas: Self::varga_signs(
                foundation,
                settings,
                teistro_strength::shadbala::SAPTAVARGAJA_VARGAS,
                nine,
            )?,
        };
        Ok(DashaPhalaReading::of(&chart, settings.dasha.shanta_sign))
    }

    /// The Vaiseshikamsa of a founded chart: its grahas' signs in the sixteen
    /// vargas, the arudha lagna, and which grahas are combust or defeated.
    fn vaiseshikamsa_of(
        foundation: &ChartFoundation,
        settings: &teistro_core::settings::Settings,
    ) -> Result<VaiseshikamsaReading, Error> {
        let states = state(foundation, settings)?;
        let lagna = Rashi::from_id(u16::from(foundation.lagna_sign_index()))
            .ok_or_else(|| Error::internal("a lagna in no sign"))?;
        let arudha_lagna =
            placed_chart(lagna, &states, settings.jaimini.node_co_lordship)?.arudha_lagna;
        let mut impaired = [false; 7];
        for (slot, graha) in impaired
            .iter_mut()
            .zip(teistro_strength::ashtakavarga::GRAHAS)
        {
            *slot = states
                .iter()
                .find(|s| s.graha == graha)
                .is_some_and(|s| s.is_combust() || s.lost_its_war() || s.is_shayana());
        }
        let chart = VaiseshikamsaChart {
            signs: VimshopakaChart {
                signs: Self::varga_signs(
                    foundation,
                    settings,
                    teistro_strength::vimshopaka::VARGAS,
                    teistro_strength::ashtakavarga::GRAHAS,
                )?,
            },
            arudha_lagna,
            impaired,
        };
        Ok(VaiseshikamsaReading::of(&chart))
    }

    /// The Shadbala of a founded chart under the settings' readings.
    ///
    /// Everything but the angles, the obliquity and a sankranti is on the
    /// foundation already: the grahas, the Hindu day and its vara, and the
    /// hora. The angles come from the founder, so the Dig bala measures this
    /// chart's own midheaven; the Mesha sankranti is searched only when the
    /// settings ask for the engine's year lord.
    fn shadbala_of(
        founder: &Founder<'_, dyn EphemerisProvider + '_>,
        foundation: &ChartFoundation,
        settings: &teistro_core::settings::Settings,
        offset: UtcOffset,
    ) -> Result<ShadbalaReading, Error> {
        let rules = ShadbalaRules::of(settings)?;
        let mut grahas = [ShadbalaGraha {
            longitude: 0.0,
            tropical: 0.0,
            latitude: 0.0,
            house: 1,
        }; 7];
        for (slot, graha) in grahas
            .iter_mut()
            .zip(teistro_strength::ashtakavarga::GRAHAS)
        {
            let at = foundation.graha(graha).ok_or_else(|| {
                Error::internal(format!("a founded chart places {}", graha.key()))
            })?;
            *slot = ShadbalaGraha {
                longitude: at.longitude_deg,
                tropical: at.tropical_deg,
                latitude: at.latitude_deg,
                house: at.house.bhava,
            };
        }
        let angles =
            founder.angles_at(foundation.instant, &foundation.place, &foundation.zodiac)?;
        let day = &foundation.day.day;
        // A civil date by the request's clock: the day's sunrise always falls
        // on its own.
        let days = offset.days();
        #[allow(
            clippy::cast_possible_truncation,
            reason = "a Julian day number fits an i64 many times over"
        )]
        let civil = |jd: f64| (jd + days + 0.5).floor() as i64;
        let civil_day = civil(day.sunrise.get());
        let sankranti_lord = if rules.kaala_lords == teistro_core::settings::KaalaLords::Sankranti {
            Some(Self::sankranti_lord(founder, foundation.instant)?)
        } else {
            None
        };
        let chart = ShadbalaChart {
            grahas,
            rahu: foundation.graha(Graha::Rahu).map(|at| at.longitude_deg),
            vargas: Self::varga_signs(
                foundation,
                settings,
                SAPTAVARGAJA_VARGAS,
                teistro_strength::ashtakavarga::GRAHAS,
            )?,
            instant: foundation.instant.get(),
            sunrise: day.sunrise.get(),
            sunset: day.sunset.get(),
            next_sunrise: day.next_sunrise.get(),
            after_midnight: civil(foundation.instant.get()) > civil_day,
            civil_day,
            weekday_lord: day.vara.attributes().lord,
            hora_lord: foundation.timing.hora.lord,
            sankranti_lord,
            ascendant: angles.ascendant_deg,
            midheaven: angles.midheaven_deg,
            ayanamsha: foundation.zodiac.offset_deg,
            obliquity: angles.obliquity_deg,
        };
        Ok(ShadbalaReading::of(&chart, rules))
    }

    /// The Bhava bala of a founded chart under the settings' readings, from its
    /// own bhavas and the Shadbala already read.
    fn bhava_bala_of(
        foundation: &ChartFoundation,
        settings: &teistro_core::settings::Settings,
        shadbala: &ShadbalaReading,
    ) -> Result<BhavaBalaReading, Error> {
        let bhavas = match settings.strength.bhava_division {
            BhavaBalaDivision::Placement => &foundation.houses,
            _ => &foundation.chalit,
        };
        let mut grahas = [BhavaGraha {
            longitude: 0.0,
            house: 1,
        }; 9];
        for (slot, graha) in grahas.iter_mut().zip(teistro_strength::bhava_bala::NINE) {
            let at = foundation.graha(graha).ok_or_else(|| {
                Error::internal(format!("a founded chart places {}", graha.key()))
            })?;
            *slot = BhavaGraha {
                longitude: at.longitude_deg,
                house: bhavas.place(at.longitude_deg).bhava,
            };
        }
        let day = &foundation.day.day;
        let chart = BhavaBalaChart {
            madhya: bhavas.madhya,
            grahas,
            shadbala: BhavaBalaChart::strengths(shadbala),
            instant: foundation.instant.get(),
            day: (day.sunrise.get(), day.sunset.get(), day.next_sunrise.get()),
        };
        Ok(BhavaBalaReading::of(&chart, BhavaBalaRules::of(settings)))
    }

    /// The weekday lord of the last Mesha sankranti at or before an
    /// instant, the weekday taken in UT as the recording engine takes it.
    fn sankranti_lord(
        founder: &Founder<'_, dyn EphemerisProvider + '_>,
        at: JulianDay<Utc>,
    ) -> Result<Graha, Error> {
        use teistro_calendar::solar::sankranti::find_sankranti;
        // A sankranti recurs every sidereal year, so the first one after a
        // year back is at or before the instant, and at most one more is.
        const YEAR: f64 = 366.0;
        const MOST_OF_A_YEAR: f64 = 300.0;
        let model = founder.solar_model();
        let mut found = find_sankranti(model, 0, JulianDay::try_new(at.get() - YEAR)?)?;
        let next = find_sankranti(
            model,
            0,
            JulianDay::try_new(found.instant.get() + MOST_OF_A_YEAR)?,
        )?;
        if next.instant.get() <= at.get() {
            found = next;
        }
        weekday_lord(found.instant.get())
    }

    /// The derived points, which are the one section that needs more
    /// than the foundation and the settings.
    ///
    /// Saturn's eighth divides the day's arc and asks for the ascendant
    /// at each division, and the ascendant it must ask for is **this
    /// chart's** — the same house system, the same polar policy, the
    /// same zodiac — which is what `Founder::ascendant_at` answers and
    /// why the founder is threaded this far.
    /// What the instant falls in: the rising sign's span, from the lagna
    /// at instants around it, and the eclipse seen at the place.
    fn moment_of(
        self,
        founder: &Founder<'_, dyn EphemerisProvider + '_>,
        foundation: &ChartFoundation,
    ) -> Result<Moment, Error> {
        let (place, zodiac) = (&foundation.place, &foundation.zodiac);
        let rising = rising(foundation.instant, |at| {
            founder.ascendant_at(at, place, zodiac)
        })?;
        let nakshatra = if zodiac.is_sidereal() {
            let span = self.moon_span(foundation, Wheel::Nakshatras)?;
            Some(MoonStay::of(span, foundation.instant)?)
        } else {
            None
        };
        let provider = self.context.ephemeris().ok_or_else(no_ephemeris)?;
        let settings = self.context.settings();
        let delta_t = self.context.delta_t();
        let sky = self.context.completion_over(provider);
        if sky.capabilities().astronomy == Astronomy::Classical {
            return Ok(Moment {
                rising,
                nakshatra,
                eclipse: BirthEclipse::Unjudged,
            });
        }
        // UT1 read as UTC, as the almanac's eclipses read it; the greatest
        // moment of any eclipse seen at the instant lies within half a day.
        let at = foundation.instant.get();
        let found = Eclipses::new(&sky, delta_t)
            .with_shadow(ShadowRule::of_setting(settings.panchanga.eclipse_shadow)?)
            .here_between(
                JulianDay::<Ut1>::literal(at - ECLIPSE_REACH_DAYS),
                JulianDay::<Ut1>::literal(at + ECLIPSE_REACH_DAYS),
                *place,
                &Horizon::of(settings.panchanga.eclipse_horizon, settings),
            )?;
        let covers = |seen: Option<Visible>| {
            seen.is_some_and(|span| span.from.get() <= at && at <= span.to.get())
        };
        let lunar = found
            .lunar
            .iter()
            .find(|lunar| covers(lunar.here.umbral_seen))
            .map(|lunar| BirthEclipse::Lunar {
                greatest: lunar.eclipse.greatest,
            });
        let solar = found
            .solar
            .iter()
            .find(|solar| covers(solar.here.and_then(|view| view.seen)))
            .map(|solar| BirthEclipse::Solar {
                greatest: solar.eclipse.greatest,
            });
        Ok(Moment {
            rising,
            nakshatra,
            eclipse: lunar.or(solar).unwrap_or(BirthEclipse::None),
        })
    }

    fn points_of(
        founder: &Founder<'_, dyn EphemerisProvider + '_>,
        foundation: &ChartFoundation,
    ) -> Result<Points, Error> {
        let (from, to) = foundation.day.part_bounds();
        let arc = Interval::new(from, to)?;
        let zodiac = &foundation.zodiac;
        let place = &foundation.place;
        Points::of(
            foundation,
            foundation.day.day.vara,
            arc,
            foundation.day.part == DayPart::Daylight,
            &|at| founder.ascendant_at(at, place, zodiac),
        )
    }
}

/// Whether a chart withholds a point (a polar birth's time lagnas), so
/// that a rule reading one cannot answer, as on a chart with no points.
fn withholds_points(document: &Document) -> bool {
    document
        .points
        .as_ref()
        .is_some_and(|points| !points.withheld().is_empty())
}

/// One chart of a batch [`ChartArea::interpreted`] sealed: its document,
/// what it answers by rule, and its own content hash.
type SealedChart<'r> = (Document, Option<RulesReading<'r>>, Hash);

/// One chart as [`ChartArea::interpreted`] answers it: the reading, what
/// it answers by rule when rules were asked for, and what it says.
#[derive(Clone, Debug, PartialEq)]
pub struct Interpreted<'r> {
    /// The chart's reading, with the sections asked for and the ones the
    /// composers read.
    pub document: Document,
    /// What the chart answers by rule; `None` when no rules were asked
    /// for.
    pub reading: Option<RulesReading<'r>>,
    /// Saturn's periods from the chart's Moon over the window asked;
    /// `None` when no Sade Sati window was asked for. It is not part of
    /// [`Interpreted::content_hash`], which seals the chart's own value.
    pub sade_sati: Option<teistro_gochar::sade_sati::Report>,
    /// The chart's transits, one reading an instant of the gochar request;
    /// `None` when none was asked for. Like the Sade Sati report it is
    /// not part of [`Interpreted::content_hash`].
    pub gochar: Option<Vec<teistro_gochar::GocharReading>>,
    /// The plans asked for, each `None` where it was not.
    pub plans: Plans,
    /// The hash of this chart's own value — its document, with what it
    /// answers by rule where rules were asked — which the batch's
    /// provenance, hashing the list, does not carry: what a caller holding
    /// this chart alone stamps it with.
    pub content_hash: Hash,
}

/// The lord of the weekday a Julian day falls on, the day read on
/// whichever clock the day number is already shifted to.
fn weekday_lord(jd: f64) -> Result<Graha, Error> {
    // Julian day 0.5 began a Monday; counted from Sunday it is day 1.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "rem_euclid of 7 is 0 to 6"
    )]
    let weekday = ((jd + 1.5).floor().rem_euclid(7.0)) as u8;
    Vara::ALL
        .into_iter()
        .find(|vara| vara.attributes().weekday == weekday)
        .map(|vara| vara.attributes().lord)
        .ok_or_else(|| Error::internal("a weekday past Saturday"))
}
