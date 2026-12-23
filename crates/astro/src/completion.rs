//! Frame completion: from the frame a provider returns to the frame the
//! caller asked for, with the override policy deciding whether a declared
//! native override or the SDK's own routine does each step, and every step
//! stamped on the result (`docs/03-design/ephemeris-port-and-adapters.md`,
//! §5; ADR-0013).
//!
//! Three differences are completed today: the centre (geocentric to
//! topocentric, through [`crate::topocentric`]), coordinates (equatorial
//! to ecliptic and back, through the obliquity) and the zodiac (tropical
//! to sidereal, through an ayanamsha). The differences that remain — a
//! heliocentric or barycentric centre, the equinox, and the corrections
//! that turn a geometric position into an apparent one — are refused
//! with the step named, and arrive with the built-in ephemeris, which is
//! the first provider that returns a geometric J2000 frame.

use core::fmt;
use std::sync::OnceLock;
use teistro_core::math;

use serde::Serialize;
use teistro_core::angle::{difference_deg, normalise_deg};
use teistro_core::catalogue::Ayanamsha;
use teistro_core::coverage::Coverage;
use teistro_core::envelope::TimeStamp;
use teistro_core::error::Error;
use teistro_core::quantity::{JulianDay, Tt, Ut1};
use teistro_core::settings::{FrameBias, Nutation, OverridePolicy, SiderealTime};
use teistro_port_ephemeris::{
    Astronomy, Body, Capabilities, Cell, CellStatus, Centre, Conventions, Coordinates, Corrections,
    DeltaTEstimate, DistanceUnit, EphemerisProvider, Equinox, Frame, HorizonRequest, Models,
    Obliquity, Overrides, PositionColumns, PositionRequest, ProviderError, SpeedModel, TimeScale,
    Zodiac, ask_positions,
};

use crate::ayanamsha::{self, Basis};
use crate::delta_t::{DeltaT, DeltaTModel};
use crate::iau;
use crate::precession::{self, PrecessionModel};
use crate::scale::{tt_from_ut1, tt_of, ut1_from_tt};
use crate::sky::{self, Apparent, ApparentPositions, Spherical};
use crate::topocentric::{self, Station};

/// Who computed a step.
///
/// ```
/// # use teistro_astro::completion::Completion;
/// # use teistro_astro::delta_t::DeltaTModel;
/// # use teistro_core::settings::OverridePolicy;
/// # use teistro_port_ephemeris::TestProvider;
/// #
/// # let provider = TestProvider::new();
/// # let sky = Completion::new(&provider, OverridePolicy::PreferNative, DeltaTModel::TableThenModel);
///
/// use teistro_astro::completion::Implementation;
/// use teistro_port_ephemeris::{Body, Coordinates, Frame, PositionRequest, TimeScale};
///
/// let jds = [2_460_483.4];
/// let request = PositionRequest::new(&jds, TimeScale::Ut1, &[Body::Sun], Frame::CANONICAL);
/// // The test provider answers the canonical frame itself: nothing to do.
/// let done = sky.positions(&request)?;
/// assert_eq!(done.steps[0].implementation, Implementation::PassThrough);
/// # Ok::<(), teistro_astro::completion::CompletionError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Implementation {
    /// The provider's declared override.
    Native,
    /// The SDK's own routine.
    Sdk,
    /// Nothing to do: the provider returned the requested frame.
    PassThrough,
}

impl Implementation {
    /// The key it is spelled by wherever it is serialised — `NATIVE`,
    /// `SDK`, `PASS_THROUGH` — and so the spelling every binding reads.
    ///
    /// ```
    /// use teistro_astro::completion::Implementation;
    ///
    /// assert_eq!(Implementation::Native.key(), "NATIVE");
    /// assert_eq!(serde_json::to_string(&Implementation::PassThrough)?, format!("\"{}\"", Implementation::PassThrough.key()));
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Implementation::Native => "NATIVE",
            Implementation::Sdk => "SDK",
            Implementation::PassThrough => "PASS_THROUGH",
        }
    }
}

/// One completion step and who did it.
///
/// ```
/// # use teistro_astro::completion::Completion;
/// # use teistro_astro::delta_t::DeltaTModel;
/// # use teistro_core::settings::OverridePolicy;
/// # use teistro_port_ephemeris::TestProvider;
/// #
/// # let provider = TestProvider::new();
/// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
///
/// use teistro_astro::completion::Implementation;
/// use teistro_port_ephemeris::{Body, Coordinates, Frame, PositionRequest, TimeScale};
///
/// let jds = [2_460_483.4];
/// let request = PositionRequest::new(&jds, TimeScale::Ut1, &[Body::Sun], Frame::CANONICAL.with_coordinates(Coordinates::Equatorial));
/// // Equatorial coordinates the provider does not give: the SDK rotates them
/// // by its own obliquity.
/// let done = sky.positions(&request)?;
/// assert!(done.steps.iter().any(|step| step.name == "obliquity" && step.implementation == Implementation::Sdk));
/// # Ok::<(), teistro_astro::completion::CompletionError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Step {
    /// The step's name.
    pub name: &'static str,
    /// Who computed it.
    pub implementation: Implementation,
}

impl Step {
    /// The step as a stamp spells it, `positions:NATIVE`: its name and
    /// who computed it by [`Implementation::key`], so a chart's steps and
    /// a positions result's read alike in every binding.
    ///
    /// ```
    /// use teistro_astro::completion::{Implementation, Step};
    ///
    /// let step = Step { name: "delta-t", implementation: Implementation::Sdk };
    /// assert_eq!(step.key(), "delta-t:SDK");
    /// ```
    #[must_use]
    pub fn key(&self) -> String {
        format!("{}:{}", self.name, self.implementation.key())
    }
}

/// A completed response: the columns in the requested frame and the
/// steps that produced them, in order.
///
/// ```
/// # use teistro_astro::completion::Completion;
/// # use teistro_astro::delta_t::DeltaTModel;
/// # use teistro_core::settings::OverridePolicy;
/// # use teistro_port_ephemeris::TestProvider;
/// #
/// # let provider = TestProvider::new();
/// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
///
/// use teistro_port_ephemeris::{Body, Coordinates, Frame, PositionRequest, TimeScale};
///
/// let jds = [2_460_483.4];
/// let request = PositionRequest::new(&jds, TimeScale::Ut1, &[Body::Sun], Frame::CANONICAL.with_coordinates(Coordinates::Equatorial));
/// let done = sky.positions(&request)?;
/// // One cell, the Sun's, now in right ascension and declination.
/// assert_eq!(done.columns.cells().count(), 1);
/// assert!(!done.steps.is_empty());
/// # Ok::<(), teistro_astro::completion::CompletionError>(())
/// ```
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Completed {
    /// The columns, in the requested frame.
    pub columns: PositionColumns,
    /// The steps applied.
    pub steps: Vec<Step>,
}

impl Completed {
    /// The steps as `name:IMPLEMENTATION` for a stamp, each its
    /// [`Step::key`].
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::PreferNative, DeltaTModel::TableThenModel);
    ///
    /// use teistro_port_ephemeris::{Body, Coordinates, Frame, PositionRequest, TimeScale};
    ///
    /// let jds = [2_460_483.4];
    /// let request = PositionRequest::new(&jds, TimeScale::Ut1, &[Body::Sun], Frame::CANONICAL);
    /// // The provider owns no Delta T: the SDK carried the UT1 instant to TT.
    /// assert_eq!(sky.positions(&request)?.step_keys(), ["positions:PASS_THROUGH", "delta-t:SDK"]);
    /// # Ok::<(), teistro_astro::completion::CompletionError>(())
    /// ```
    #[must_use]
    pub fn step_keys(&self) -> Vec<String> {
        self.steps.iter().map(Step::key).collect()
    }
}

/// Why completion could not be done.
///
/// ```
/// # use teistro_astro::completion::Completion;
/// # use teistro_astro::delta_t::DeltaTModel;
/// # use teistro_core::settings::OverridePolicy;
/// # use teistro_port_ephemeris::TestProvider;
/// #
/// # let provider = TestProvider::new();
/// # let sky = Completion::new(&provider, OverridePolicy::NativeOnly, DeltaTModel::TableThenModel);
///
/// use teistro_astro::completion::CompletionError;
/// use teistro_port_ephemeris::{Body, Coordinates, Frame, PositionRequest, TimeScale};
///
/// let jds = [2_460_483.4];
/// let request = PositionRequest::new(&jds, TimeScale::Ut1, &[Body::Sun], Frame::CANONICAL.with_coordinates(Coordinates::Equatorial));
/// // The test provider declares no obliquity of its own, and native-only
/// // forbids the SDK's.
/// let refused = sky.positions(&request).unwrap_err();
/// assert!(matches!(refused, CompletionError::PolicyRefused { step: "obliquity", .. }));
/// assert_eq!(refused.to_string(), "the NATIVE_ONLY override policy refuses the available implementation of `obliquity`");
/// ```
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CompletionError {
    /// The provider failed.
    Provider {
        /// Its error.
        error: ProviderError,
    },
    /// A step the completion cannot perform yet.
    Unsupported {
        /// The step.
        step: &'static str,
    },
    /// The policy forbids the only implementation available.
    PolicyRefused {
        /// The step.
        step: &'static str,
        /// The policy.
        policy: OverridePolicy,
    },
    /// The SDK's own routine failed (a Delta T model that cannot answer).
    Sdk {
        /// The error.
        error: Error,
    },
}

impl From<ProviderError> for CompletionError {
    fn from(error: ProviderError) -> CompletionError {
        CompletionError::Provider { error }
    }
}

impl From<Error> for CompletionError {
    fn from(error: Error) -> CompletionError {
        CompletionError::Sdk { error }
    }
}

impl fmt::Display for CompletionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompletionError::Provider { error } => write!(f, "{error}"),
            CompletionError::Unsupported { step } => {
                write!(f, "completion step `{step}` is not implemented")
            }
            CompletionError::PolicyRefused { step, policy } => write!(
                f,
                "the {} override policy refuses the available implementation of `{step}`",
                policy.key()
            ),
            CompletionError::Sdk { error } => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for CompletionError {}

impl From<CompletionError> for Error {
    fn from(error: CompletionError) -> Error {
        match error {
            CompletionError::Provider { error } => error.into(),
            CompletionError::Sdk { error } => error,
            CompletionError::Unsupported { step } => {
                Error::unsupported(format!("frame completion step `{step}` is not implemented"))
                    .with_hint("ask the provider for a frame it returns natively")
            }
            CompletionError::PolicyRefused { step, policy } => Error::new(
                teistro_core::error::Status::Capability,
                format!(
                    "the {} override policy refuses the available implementation of `{step}`",
                    policy.key()
                ),
            )
            .with_field("provider.overrides"),
        }
    }
}

/// The completion engine over one provider, one policy and one set of
/// conventions: the Delta T model a UT1 instant is carried to TT by, and
/// the precession, nutation, frame bias and sidereal time every step is
/// computed under (boundary audit, ranks 2 and 3).
///
/// The conventions are stated on every question the completion asks the
/// provider, so an engine answers under them or refuses; the SDK's own
/// steps implement Vondrák 2011, IAU 2006, IAU 1976 and Newcomb precession,
/// IAU 2000B nutation, the IAU 2006 frame bias and the IERS 2010 sidereal
/// time, and refuse any other model by the step's name rather than
/// substitute their own.
///
/// **One owner of Delta T.** A UT1 instant is carried to TT by whoever
/// the policy chooses for `DELTA_T`: a provider that declares it and
/// implements the model asked answers in UT1 itself, and every other
/// provider is asked in TT, converted by the SDK under the model — so a
/// provider is never left to apply its own default. A classical astronomy
/// reckons civil time and is asked in UT1 as given.
///
/// ```
/// use teistro_astro::{Completion, DeltaTModel, Implementation};
/// use teistro_core::settings::OverridePolicy;
/// use teistro_port_ephemeris::{Body, Coordinates, Frame, PositionRequest, TestProvider, TimeScale};
///
/// let provider = TestProvider::new();
/// let completion = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
/// let jds = [2_451_545.0];
/// let request = PositionRequest::new(&jds, TimeScale::Ut1, &[Body::Sun], Frame::CANONICAL.with_coordinates(Coordinates::Equatorial));
/// let done = completion.positions(&request).expect("completed by the SDK");
/// assert!(done.steps.iter().any(|s| s.name == "obliquity" && s.implementation == Implementation::Sdk));
/// assert_eq!(done.columns.frame.coordinates, Coordinates::Equatorial);
/// ```
#[derive(Debug)]
pub struct Completion<'p, P: EphemerisProvider + ?Sized> {
    provider: &'p P,
    capabilities: Capabilities,
    policy: OverridePolicy,
    conventions: Conventions,
    precession: PrecessionModel,
    ayanamsha_basis: Basis,
    derived_speeds: bool,
    /// Whether the provider implements the Delta T model asked, once it
    /// has been asked.
    native_delta_t: OnceLock<bool>,
    /// [`Completion::coverage`], reckoned once.
    coverage: OnceLock<Coverage>,
}

impl<'p, P: EphemerisProvider + ?Sized> Completion<'p, P> {
    /// Binds a provider under a policy; the capabilities are read once.
    /// The SDK's ayanamshas are carried by the default precession model
    /// until [`Completion::with_precession`] says otherwise, and are the
    /// true value, nutation included, until
    /// [`Completion::with_ayanamsha_basis`] says otherwise, both being what
    /// the root profile sets (the true basis since SR-100: the positions
    /// are of the true equinox of date).
    ///
    /// ```
    /// use teistro_astro::completion::Completion;
    /// use teistro_astro::delta_t::DeltaTModel;
    /// use teistro_core::settings::OverridePolicy;
    /// use teistro_port_ephemeris::TestProvider;
    ///
    /// let provider = TestProvider::new();
    /// let sky = Completion::new(&provider, OverridePolicy::PreferNative, DeltaTModel::TableThenModel);
    /// assert_eq!(sky.policy(), OverridePolicy::PreferNative);
    /// assert_eq!(sky.ayanamsha_basis(), teistro_core::settings::AyanamshaBasis::True);
    /// ```
    pub fn new(provider: &'p P, policy: OverridePolicy, delta_t: DeltaTModel) -> Completion<'p, P> {
        Completion {
            provider,
            capabilities: provider.capabilities(),
            policy,
            conventions: Conventions::STANDARD.with_delta_t(delta_t),
            precession: PrecessionModel::default(),
            ayanamsha_basis: Basis::True,
            derived_speeds: false,
            native_delta_t: OnceLock::new(),
            coverage: OnceLock::new(),
        }
    }

    /// The same completion under a context's models: the precession, the
    /// nutation, the frame bias and the sidereal time, which every
    /// question to the provider states and every SDK step either
    /// implements or refuses.
    ///
    /// ```
    /// use teistro_astro::{Completion, DeltaTModel};
    /// use teistro_core::settings::{OverridePolicy, Precession};
    /// use teistro_port_ephemeris::{Models, TestProvider};
    ///
    /// let provider = TestProvider::new();
    /// let models = Models { precession: Precession::Iau2006, ..Models::STANDARD };
    /// let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel).with_models(models);
    /// assert_eq!(sky.conventions().models, models);
    /// assert_eq!(sky.precession(), teistro_astro::precession::PrecessionModel::Iau2006);
    /// ```
    #[must_use]
    pub fn with_models(mut self, models: Models) -> Self {
        self.conventions.models = models;
        if let Some(model) = PrecessionModel::from_knob(models.precession) {
            self.precession = model;
        }
        self
    }

    /// The conventions every question is asked under.
    ///
    /// ```
    /// use teistro_astro::{Completion, DeltaTModel};
    /// use teistro_core::settings::OverridePolicy;
    /// use teistro_port_ephemeris::{Conventions, TestProvider};
    ///
    /// let provider = TestProvider::new();
    /// let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::EspenakMeeus2006);
    /// assert_eq!(sky.conventions(), Conventions::STANDARD.with_delta_t(DeltaTModel::EspenakMeeus2006));
    /// ```
    #[must_use]
    pub const fn conventions(&self) -> Conventions {
        self.conventions
    }

    /// Speeds that are **reported** rather than stepped by: through a
    /// step that is more than a rotation — the equinox, the light's path,
    /// the observer's place — each speed is the derivative of the completed
    /// places, taken across the places completed either side of the
    /// instant in one more request.
    ///
    /// Without it a speed is the provider's rate carried through each
    /// step, which is what a search wants of a rate — a Newton step
    /// converges on the place whatever its derivative's last digits — at a
    /// third of the cost. With it a chart's speed is the rate of the
    /// longitude it sits beside: carried, it missed the aberration's and
    /// the light time's own rates, which the conformance corpus found as
    /// 7e-4 degrees a day in Mercury at a station. A provider whose speeds
    /// follow a rule keeps its rule's either way.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// use teistro_port_ephemeris::{Body, Coordinates, Frame, PositionRequest, TimeScale};
    ///
    /// let jds = [2_460_483.4];
    /// let request = PositionRequest::new(&jds, TimeScale::Ut1, &[Body::Sun], Frame::CANONICAL);
    /// // Speeds read off the longitudes as completed, at a third more cost.
    /// let derived = sky.deriving_speeds();
    /// assert!(derived.positions(&request)?.columns.cells().all(|cell| cell.lon_speed.is_finite()));
    /// # Ok::<(), teistro_astro::completion::CompletionError>(())
    /// ```
    #[must_use]
    pub const fn deriving_speeds(mut self) -> Self {
        self.derived_speeds = true;
        self
    }

    /// The precession model the SDK's ayanamshas are carried by.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// use teistro_astro::precession::PrecessionModel;
    ///
    /// assert_eq!(sky.with_precession(PrecessionModel::Iau1976).precession(), PrecessionModel::Iau1976);
    /// ```
    #[must_use]
    pub const fn with_precession(mut self, model: PrecessionModel) -> Self {
        self.precession = model;
        self.conventions.models.precession = model.knob();
        self
    }

    /// Which equinox the SDK's ayanamsha is measured from: the mean
    /// value, or the true value with the nutation in longitude added.
    ///
    /// It must match the equinox the longitude it is subtracted from is
    /// referred to. A longitude corrected for nutation is of the true
    /// equinox, so it wants the true basis; subtracting the mean value
    /// from it leaves the whole nutation in longitude behind — measured
    /// against the baseline engine, up to 18.5 arcseconds on every body
    /// at once.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// use teistro_astro::ayanamsha::Basis;
    ///
    /// assert_eq!(sky.with_ayanamsha_basis(Basis::True).ayanamsha_basis(), Basis::True);
    /// ```
    #[must_use]
    pub const fn with_ayanamsha_basis(mut self, basis: Basis) -> Self {
        self.ayanamsha_basis = basis;
        self
    }

    /// The ayanamsha basis in force.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// use teistro_astro::ayanamsha::Basis;
    ///
    /// let mean = sky.with_ayanamsha_basis(Basis::Mean);
    /// assert_eq!(mean.ayanamsha_basis(), Basis::Mean);
    /// ```
    #[must_use]
    pub const fn ayanamsha_basis(&self) -> Basis {
        self.ayanamsha_basis
    }

    /// The policy in force.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// assert_eq!(sky.policy(), OverridePolicy::SdkOnly);
    /// ```
    #[must_use]
    pub const fn policy(&self) -> OverridePolicy {
        self.policy
    }

    /// The precession model in force for the SDK's ayanamshas.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// use teistro_astro::precession::PrecessionModel;
    ///
    /// let model = sky.precession();
    /// assert_eq!(sky.with_precession(model).precession(), model);
    /// ```
    #[must_use]
    pub const fn precession(&self) -> PrecessionModel {
        self.precession
    }

    /// Who carries a UT1 instant to TT under the model asked: the
    /// provider, when it declares Delta T, the policy lets it answer and
    /// it implements the model; the SDK otherwise. Asked of the provider
    /// once, at the first instant a question needs it.
    ///
    /// The SDK's conversion is the context's named model, not a routine
    /// standing in for the provider's, so no policy refuses it: under
    /// `native-only` a provider that declares no Delta T, or lacks the
    /// model, is asked in TT as under any other policy.
    ///
    /// # Errors
    ///
    /// The provider's own failure at the instant under `native-only`.
    fn delta_t_by(&self, jd_ut1: f64) -> Result<Implementation, CompletionError> {
        if !self.capabilities.has(Overrides::DELTA_T) || self.policy == OverridePolicy::SdkOnly {
            return Ok(Implementation::Sdk);
        }
        let answers = match self.native_delta_t.get() {
            Some(answers) => *answers,
            None => match self.provider.delta_t(jd_ut1, self.conventions.delta_t) {
                Ok(estimate) => *self.native_delta_t.get_or_init(|| estimate.is_valid()),
                Err(ProviderError::Unsupported { .. }) => {
                    *self.native_delta_t.get_or_init(|| false)
                }
                // An instant the engine's model does not reach is not a
                // model it lacks, so nothing is remembered.
                Err(_) if self.policy != OverridePolicy::NativeOnly => false,
                Err(error) => return Err(error.into()),
            },
        };
        Ok(if answers {
            Implementation::Native
        } else {
            Implementation::Sdk
        })
    }

    /// Delta T at a UT1 instant from whoever owns it (the engine when it
    /// declares `DELTA_T`, the policy chooses it and it implements the
    /// model; else the SDK, `03-design/ephemeris-port-and-adapters.md`
    /// §12.2), with its uncertainty and which implementation answered: what
    /// a stamp records of the instant an answer was computed at.
    ///
    /// ```
    /// use teistro_astro::{Completion, DeltaTModel, Implementation};
    /// use teistro_core::quantity::{JulianDay, Ut1};
    /// use teistro_core::settings::OverridePolicy;
    /// use teistro_port_ephemeris::{DeltaTBand, TestProvider};
    ///
    /// let provider = TestProvider::new();
    /// let sky = Completion::new(&provider, OverridePolicy::PreferNative, DeltaTModel::TableThenModel);
    /// let (applied, by) = sky.delta_t_at(JulianDay::<Ut1>::literal(2_451_544.5))?;
    /// // The SDK's: the provider declares none. Inside the IERS table, measured.
    /// assert_eq!((by, applied.band()), (Implementation::Sdk, DeltaTBand::Measured));
    /// assert!(applied.seconds > 63.0 && applied.seconds < 64.5);
    /// # Ok::<(), teistro_astro::completion::CompletionError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The provider's refusal, a policy refusal, or a model that cannot
    /// answer at the instant.
    pub fn delta_t_at(
        &self,
        jd_ut1: JulianDay<Ut1>,
    ) -> Result<(DeltaT, Implementation), CompletionError> {
        let model = self.conventions.delta_t;
        match self.delta_t_by(jd_ut1.get())? {
            Implementation::Native => {
                let estimate: DeltaTEstimate = self.provider.delta_t(jd_ut1.get(), model)?;
                Ok((
                    DeltaT::from_provider(model, estimate),
                    Implementation::Native,
                ))
            }
            _ => Ok((crate::delta_t::delta_t(jd_ut1, model)?, Implementation::Sdk)),
        }
    }

    /// States in an answer's time stamp the conventions it was computed
    /// under: the Delta T model and the models always, and Delta T's value,
    /// uncertainty, band and owner at an instant of the answer when one is
    /// given (the first birth, the first day's noon).
    ///
    /// ```
    /// use teistro_astro::{Completion, DeltaTModel};
    /// use teistro_core::envelope::TimeStamp;
    /// use teistro_core::quantity::{JulianDay, Ut1};
    /// use teistro_core::settings::OverridePolicy;
    /// use teistro_port_ephemeris::TestProvider;
    ///
    /// let provider = TestProvider::new();
    /// let sky = Completion::new(&provider, OverridePolicy::PreferNative, DeltaTModel::TableThenModel);
    /// let mut time = TimeStamp::default();
    /// sky.stamp_time(&mut time, Some(JulianDay::<Ut1>::literal(2_451_544.5)));
    /// assert_eq!(time.delta_t_model, "TABLE_THEN_MODEL");
    /// assert_eq!(time.models.as_deref(), Some("VONDRAK_2011/IAU_2000B/IAU_2006/IERS_2010"));
    /// assert_eq!((time.delta_t_by.as_deref(), time.delta_t_band.as_deref()), (Some("SDK"), Some("MEASURED")));
    /// assert!(time.delta_t_seconds > 63.0 && time.delta_t_seconds < 64.5);
    /// ```
    pub fn stamp_time(&self, time: &mut TimeStamp, at: Option<JulianDay<Ut1>>) {
        self.conventions
            .delta_t
            .key()
            .clone_into(&mut time.delta_t_model);
        time.models = Some(self.conventions.models.key());
        // An instant the answer was computed at has a Delta T already: a
        // refusal here would be the answer's own, which it did not meet.
        if let Some(Ok((applied, by))) = at.map(|at| self.delta_t_at(at)) {
            time.delta_t_seconds = applied.seconds;
            time.uncertainty_seconds = applied.uncertainty_seconds;
            time.delta_t_band = Some(applied.band().key().to_owned());
            time.delta_t_by = Some(by.key().to_owned());
        }
    }

    /// The TT instant of a UT1 one from Delta T's owner, stamping who.
    fn tt_of_ut1(
        &self,
        ut1: JulianDay<Ut1>,
        steps: &mut Vec<Step>,
    ) -> Result<JulianDay<Tt>, CompletionError> {
        let (applied, implementation) = self.delta_t_at(ut1)?;
        push_once(
            steps,
            Step {
                name: "delta-t",
                implementation,
            },
        );
        Ok(tt_from_ut1(ut1, &applied))
    }

    /// The TT instant of a request's instant, converting from UT1 through
    /// the Delta T model's owner and stamping the step.
    fn tt_at(
        &self,
        jd: f64,
        scale: TimeScale,
        steps: &mut Vec<Step>,
    ) -> Result<JulianDay<Tt>, CompletionError> {
        match scale {
            TimeScale::Tt => Ok(JulianDay::try_new(jd).map_err(Error::from)?),
            TimeScale::Ut1 => self.tt_of_ut1(JulianDay::try_new(jd).map_err(Error::from)?, steps),
        }
    }

    /// The SDK's precession model for the one the conventions name, or
    /// the step refused by name.
    fn sdk_precession(&self) -> Result<PrecessionModel, CompletionError> {
        if PrecessionModel::from_knob(self.conventions.models.precession).is_some() {
            Ok(self.precession)
        } else {
            Err(CompletionError::Unsupported { step: "precession" })
        }
    }

    /// Refuses an SDK step that would sum a nutation, a frame bias or a
    /// sidereal time other than the ones it implements (IAU 2000B, IAU
    /// 2006, IERS 2010): the step is named rather than answered under the
    /// SDK's own model.
    /// The SDK's own ayanamsha at `tt` on the context's basis, under the
    /// models it computes (its precession, and IAU 2000B for the true
    /// basis's nutation); another model is `Unsupported`.
    fn sdk_ayanamsha_deg(
        &self,
        ayanamsha: Ayanamsha,
        tt: JulianDay<Tt>,
    ) -> Result<f64, CompletionError> {
        if self.ayanamsha_basis == Basis::True {
            self.sdk_models(true, false, false)?;
        }
        Ok(ayanamsha::value_deg(
            &ayanamsha.into(),
            tt,
            self.ayanamsha_basis,
            self.sdk_precession()?,
            self.conventions.delta_t,
        )?)
    }

    fn sdk_models(
        &self,
        nutation: bool,
        frame_bias: bool,
        sidereal_time: bool,
    ) -> Result<(), CompletionError> {
        let models = self.conventions.models;
        if nutation && models.nutation != Nutation::Iau2000B {
            return Err(CompletionError::Unsupported { step: "nutation" });
        }
        if frame_bias && models.frame_bias != FrameBias::Iau2006 {
            return Err(CompletionError::Unsupported { step: "frame-bias" });
        }
        if sidereal_time && models.sidereal_time != SiderealTime::Iers2010 {
            return Err(CompletionError::Unsupported {
                step: "sidereal-time",
            });
        }
        Ok(())
    }

    /// The UT1 and the TT instant of a request's instant, whichever it
    /// was given in: the station's place needs the Earth's rotation,
    /// which is UT1, and the sky around it needs TT.
    fn both_scales(
        &self,
        jd: f64,
        scale: TimeScale,
        steps: &mut Vec<Step>,
    ) -> Result<(JulianDay<Ut1>, JulianDay<Tt>), CompletionError> {
        match scale {
            TimeScale::Ut1 => {
                let ut1 = JulianDay::try_new(jd).map_err(Error::from)?;
                Ok((ut1, self.tt_of_ut1(ut1, steps)?))
            }
            TimeScale::Tt => {
                // A TT instant's UT1 is the SDK's inversion of the model.
                let tt = JulianDay::try_new(jd).map_err(Error::from)?;
                let (ut1, _) = ut1_from_tt(tt, self.conventions.delta_t)?;
                push_once(
                    steps,
                    Step {
                        name: "delta-t",
                        implementation: Implementation::Sdk,
                    },
                );
                Ok((ut1, tt))
            }
        }
    }

    /// The instants this completion answers, on UT1 (SR-136, C2243): the
    /// provider's declared range ([`Capabilities::coverage`]) where the
    /// completion asks it on UT1 (a classical astronomy, or an engine
    /// owning its Delta T), and that range carried from TT to UT1 where the
    /// completion carries every instant to TT itself, so an instant
    /// inside is never refused for the minutes of Delta T between the
    /// scales. Each end is moved a millisecond inward, under the
    /// rounding of the carry.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// use teistro_port_ephemeris::{EphemerisProvider, TestProvider};
    ///
    /// let provider = TestProvider::new();
    /// let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    /// let (from, to) = TestProvider::JD_RANGE;
    /// // UT1 runs behind TT: by hours at year 0, by an hour at 3000.
    /// let coverage = sky.coverage();
    /// assert!(from - coverage.from > 0.1 && (0.04..0.06).contains(&(to - coverage.to)));
    /// ```
    #[must_use]
    pub fn coverage(&self) -> Coverage {
        *self.coverage.get_or_init(|| self.carried_coverage())
    }

    /// [`Completion::coverage`], reckoned.
    fn carried_coverage(&self) -> Coverage {
        // A millisecond: some twenty-five steps of a Julian day's last
        // bit, so the carried end rounds inside the declared one.
        const INWARD_DAYS: f64 = 1.0e-3 / 86_400.0;
        let declared = self.capabilities.coverage();
        if !declared.is_bounded() || self.capabilities.astronomy == Astronomy::Classical {
            return declared;
        }
        let native =
            |jd: f64| jd.is_finite() && matches!(self.delta_t_by(jd), Ok(Implementation::Native));
        if native(declared.from) || native(declared.to) {
            return declared;
        }
        let carried = |tt: f64, inward: f64| -> f64 {
            if !tt.is_finite() {
                return tt;
            }
            JulianDay::<Tt>::try_new(tt)
                .ok()
                .and_then(|at| ut1_from_tt(at, self.conventions.delta_t).ok())
                .map_or(tt, |(ut1, _)| ut1.get() + inward)
        };
        Coverage {
            from: carried(declared.from, INWARD_DAYS),
            to: carried(declared.to, -INWARD_DAYS),
        }
    }

    /// The provider's capabilities, as read at construction.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// use teistro_port_ephemeris::{Astronomy, Overrides};
    ///
    /// // A modern astronomy that overrides nothing: the SDK completes every step.
    /// assert_eq!(sky.capabilities().astronomy, Astronomy::Modern);
    /// assert_eq!(sky.capabilities().overrides, Overrides::NONE);
    /// ```
    #[must_use]
    pub const fn capabilities(&self) -> &Capabilities {
        &self.capabilities
    }

    /// The provider.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// use teistro_port_ephemeris::EphemerisProvider;
    ///
    /// assert!(sky.provider().capabilities().describe().starts_with("test-provider"));
    /// ```
    #[must_use]
    pub const fn provider(&self) -> &'p P {
        self.provider
    }

    /// Decides who implements a step the provider may override.
    pub(crate) fn choose(
        &self,
        declared: Overrides,
        step: &'static str,
    ) -> Result<Implementation, CompletionError> {
        let native = self.capabilities.has(declared);
        match (self.policy, native) {
            (OverridePolicy::PreferNative | OverridePolicy::NativeOnly, true) => {
                Ok(Implementation::Native)
            }
            (OverridePolicy::PreferNative | OverridePolicy::SdkOnly, false)
            | (OverridePolicy::SdkOnly, true) => Ok(Implementation::Sdk),
            (OverridePolicy::NativeOnly, false) => Err(CompletionError::PolicyRefused {
                step,
                policy: self.policy,
            }),
            // A policy core adds before this crate learns it.
            (other, _) => Err(CompletionError::PolicyRefused {
                step,
                policy: other,
            }),
        }
    }

    /// Whether the provider **defines** an ayanamsha member's value,
    /// rather than approximating the SDK's: a classical astronomy that
    /// lists the member, under a policy that lets it answer.
    ///
    /// A modern provider's ayanamsha is the same quantity computed
    /// another way, gated to agree with the catalogue's; a classical
    /// text's is its own definition, with no catalogue value to agree
    /// with (`03-design/classical-chart.md` §2). So a chart takes its
    /// zodiac from the provider only here, and the catalogue otherwise.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::PreferNative, DeltaTModel::TableThenModel);
    ///
    /// use teistro_core::catalogue::Ayanamsha;
    ///
    /// // A modern provider approximates the catalogue's ayanamsha; it never
    /// // defines one.
    /// assert!(!sky.defines_ayanamsha(Ayanamsha::Lahiri)?);
    /// # Ok::<(), teistro_astro::completion::CompletionError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `native-only` over a provider that does not list the member,
    /// naming the step, as the positions' own shift refuses.
    pub fn defines_ayanamsha(&self, member: Ayanamsha) -> Result<bool, CompletionError> {
        Ok(self.capabilities.astronomy == Astronomy::Classical
            && self.choose_ayanamsha(Some(member))? == Implementation::Native)
    }

    /// Whether the provider **defines** a step it declares an override
    /// for, rather than approximating the SDK's: a classical astronomy,
    /// under a policy that lets it answer. The same rule as
    /// [`Completion::defines_ayanamsha`], for a step with no member to
    /// list — the sunrise (`RISE_SET`), the angles.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::PreferNative, DeltaTModel::TableThenModel);
    ///
    /// use teistro_port_ephemeris::Overrides;
    ///
    /// // The sunrise is the SDK's: the provider is modern and declares none.
    /// assert!(!sky.defines(Overrides::RISE_SET, "rise-set")?);
    /// # Ok::<(), teistro_astro::completion::CompletionError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `native-only` over a provider that does not declare the step,
    /// naming it.
    pub fn defines(
        &self,
        declared: Overrides,
        step: &'static str,
    ) -> Result<bool, CompletionError> {
        Ok(self.capabilities.astronomy == Astronomy::Classical
            && self.choose(declared, step)? == Implementation::Native)
    }

    /// Who gives an ayanamsha's value: the provider when the policy lets
    /// it and it **lists that member**, the SDK's catalogue otherwise.
    ///
    /// The override is declared once and the members it covers are listed
    /// beside it (`Capabilities::ayanamshas`), so a provider that knows only
    /// its own — a classical text's — declares the override and lists one.
    /// Chosen by the declaration alone, `prefer-native` asked it for
    /// Lahiri and refused the whole chart, where the policy's meaning is to
    /// use the native value when there is one and the SDK's when there is
    /// not; the kit's `sdk-only` check found it over the Surya Siddhanta
    /// provider. `native-only` still refuses, naming the step.
    ///
    /// The basis is part of the question the port asks
    /// (`ayanamsha_deg(.., basis)`), so a provider answers the frame's
    /// basis itself, from its own nutation; one that cannot answers
    /// `UNSUPPORTED`, and [`Completion::shift_zodiac`] takes the
    /// catalogue's value under `prefer-native` and refuses under
    /// `native-only`. Until SR-100 the port asked the mean value alone and
    /// the true basis set every modern provider aside (Q40, C1750).
    fn choose_ayanamsha(
        &self,
        member: Option<Ayanamsha>,
    ) -> Result<Implementation, CompletionError> {
        let chosen = self.choose(Overrides::AYANAMSHA, "ayanamsha")?;
        let listed = member.is_none_or(|member| self.capabilities.ayanamshas.contains(&member));
        match (chosen, listed, self.policy) {
            (Implementation::Native, false, OverridePolicy::NativeOnly) => {
                Err(CompletionError::PolicyRefused {
                    step: "ayanamsha",
                    policy: self.policy,
                })
            }
            (Implementation::Native, false, _) => Ok(Implementation::Sdk),
            (chosen, _, _) => Ok(chosen),
        }
    }

    /// The obliquity at an instant, by the policy.
    fn obliquity(
        &self,
        jd: f64,
        scale: TimeScale,
        steps: &mut Vec<Step>,
    ) -> Result<Obliquity, CompletionError> {
        self.obliquity_by(jd, scale, steps).map(|(value, _)| value)
    }

    /// [`Completion::obliquity`] and which implementation answered it: an
    /// SDK obliquity carries the IAU 2000B nutation in longitude the
    /// corrections step adds, summed once rather than twice an instant (the
    /// series was half of a month of calendar cells' time).
    fn obliquity_by(
        &self,
        jd: f64,
        scale: TimeScale,
        steps: &mut Vec<Step>,
    ) -> Result<(Obliquity, Implementation), CompletionError> {
        let implementation = self.choose(Overrides::OBLIQUITY, "obliquity")?;
        let value = if implementation == Implementation::Native {
            self.provider.obliquity(jd, scale, self.conventions)?
        } else {
            self.sdk_models(true, false, false)?;
            let tt = self.tt_at(jd, scale, steps)?;
            sky::obliquity(tt)
        };
        push_once(
            steps,
            Step {
                name: "obliquity",
                implementation,
            },
        );
        Ok((value, implementation))
    }

    /// The provider's positions, asked as the port asks: validated, and
    /// only for the instants it covers, under the completion's
    /// conventions. Every call this completion makes goes through here.
    ///
    /// A UT1 request reaches the provider in UT1 only when it owns Delta T
    /// ([`Self::delta_t_by`]); otherwise its instants are carried to TT by
    /// the SDK under the model and the provider is asked in TT, so no
    /// provider applies a Delta T the context did not name. The rows are
    /// the request's, in its order, whichever scale was asked.
    fn ask(
        &self,
        request: &PositionRequest<'_>,
        steps: &mut Vec<Step>,
    ) -> Result<PositionColumns, CompletionError> {
        let stated = request.under(self.conventions);
        let first = stated.jds.first().copied();
        let civil =
            stated.scale == TimeScale::Ut1 && self.capabilities.astronomy == Astronomy::Classical;
        match first {
            Some(jd) if stated.scale == TimeScale::Ut1 && !civil => {
                if self.delta_t_by(jd)? == Implementation::Native {
                    push_once(
                        steps,
                        Step {
                            name: "delta-t",
                            implementation: Implementation::Native,
                        },
                    );
                    return Ok(ask_positions(self.provider, &self.capabilities, &stated)?);
                }
                // One allocation whatever the grid: the column is sized
                // before it is filled.
                let mut tt = Vec::with_capacity(stated.jds.len());
                for jd in stated.jds {
                    let ut1 = JulianDay::<Ut1>::try_new(*jd).map_err(Error::from)?;
                    tt.push(tt_of(ut1, self.conventions.delta_t)?.0.get());
                }
                push_once(
                    steps,
                    Step {
                        name: "delta-t",
                        implementation: Implementation::Sdk,
                    },
                );
                Ok(ask_positions(
                    self.provider,
                    &self.capabilities,
                    &PositionRequest {
                        jds: &tt,
                        scale: TimeScale::Tt,
                        ..stated
                    },
                )?)
            }
            _ => Ok(ask_positions(self.provider, &self.capabilities, &stated)?),
        }
    }

    /// Positions in the requested frame, completed from the provider's
    /// native frame where they differ.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// use teistro_port_ephemeris::{Body, Coordinates, Frame, PositionRequest, TimeScale};
    ///
    /// let jds = [2_460_483.4];
    /// let request = PositionRequest::new(&jds, TimeScale::Ut1, &[Body::Sun], Frame::CANONICAL.with_coordinates(Coordinates::Equatorial));
    /// # use teistro_port_ephemeris::EphemerisProvider;
    /// let native = sky.provider().positions(&request.in_frame(Frame::CANONICAL)).map_err(teistro_astro::completion::CompletionError::from)?;
    /// let done = sky.positions(&request)?;
    /// // The solstice Sun, rotated onto the equator: about 23.4° north.
    /// let sun = done.columns.cell(0).expect("one cell");
    /// assert!((sun.lat - 23.4).abs() < 0.1);
    /// // Natively it is ecliptic, near 90° of longitude: the analytic Sun
    /// // runs a couple of degrees from the real one.
    /// assert!(native.cell(0).is_some_and(|cell| (cell.lon - 90.0).abs() < 3.0));
    /// # Ok::<(), teistro_astro::completion::CompletionError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The provider's error, an unsupported step, a policy refusal, or a
    /// Delta T model that cannot answer.
    pub fn positions(&self, request: &PositionRequest<'_>) -> Result<Completed, CompletionError> {
        let native = self.capabilities.native_frame;
        let wanted = request.frame;
        // A property of the request rather than of any provider, so it is
        // answered here and answered the same way under every policy.
        if wanted.centre == Centre::Topocentric && request.observer.is_none() {
            return Err(CompletionError::Sdk {
                error: Error::new(
                    teistro_core::error::Status::InvalidArg,
                    "a topocentric frame needs the place the observer stands at",
                )
                .with_field("observer")
                .with_hint("build the request with `PositionRequest::from_place`"),
            });
        }
        if wanted == native {
            let mut steps = vec![Step {
                name: "positions",
                implementation: Implementation::PassThrough,
            }];
            let columns = self.ask(request, &mut steps)?;
            return Ok(Completed { columns, steps });
        }
        // A provider that can produce the frame natively answers itself;
        // one that refuses with `Unsupported` is asked for its native frame
        // and completed. Under `sdk-only` it is not asked at all: a
        // provider that answers a whole frame has done several of the
        // steps itself, and the policy is that the SDK's own routines do
        // them (ADR-0013). Until the centre step there was nothing a
        // shipped adapter would have answered here, so this changes what
        // `sdk-only` means for the first time.
        // A sidereal frame names its ayanamsha and not its basis
        // (`Zodiac::Sidereal { ayanamsha }`), so a modern provider asked
        // for one whole answers on whichever basis it keeps: the Teimeris
        // adapter on the mean one, whatever `frame.ayanamsha_basis` said
        // (SR-100; the boundary audit's A1, B2 and A6). The rest of the
        // frame is asked of it, whole when it can, and the zodiac is
        // shifted by the ayanamsha step, which asks the basis
        // (`ayanamsha_deg(.., basis)`) and keeps the policy. A classical
        // sky has no nutation, so its basis is moot and it keeps its own
        // whole answer.
        // Equatorial sidereal columns are completed from the native frame.
        let shifted = wanted.zodiac != native.zodiac
            && matches!(wanted.zodiac, Zodiac::Sidereal { .. })
            && self.capabilities.astronomy != Astronomy::Classical;
        if shifted
            && wanted.coordinates == Coordinates::Ecliptic
            && self.policy != OverridePolicy::SdkOnly
        {
            let tropical = request.in_frame(Frame {
                zodiac: native.zodiac,
                ..wanted
            });
            let mut done = self.positions(&tropical)?;
            self.shift_zodiac(
                &mut done.columns,
                request,
                (native.zodiac, wanted.zodiac),
                Coordinates::Ecliptic,
                &mut done.steps,
            )?;
            done.columns.frame = wanted;
            return Ok(done);
        }
        if self.policy != OverridePolicy::SdkOnly && !shifted {
            let mut steps = vec![Step {
                name: "positions",
                implementation: Implementation::Native,
            }];
            match self.ask(request, &mut steps) {
                Ok(columns) => return Ok(Completed { columns, steps }),
                Err(CompletionError::Provider {
                    error: ProviderError::Unsupported { .. },
                }) => {}
                Err(error) => return Err(error),
            }
        }

        // A reported speed through a step that is more than a rotation is
        // the derivative of the completed places
        // ([`Completion::deriving_speeds`]); a provider whose speeds
        // follow a rule keeps its rule's, which is its tradition's answer
        // and not an approximation of the sky's.
        let moving = wanted.equinox != native.equinox
            || wanted.corrections != native.corrections
            || wanted.centre != native.centre;
        if self.derived_speeds
            && request.speeds
            && moving
            && self.capabilities.speed_model == SpeedModel::Derivative
        {
            return self.differenced(request, native);
        }
        self.complete(request, native)
    }

    /// The places completed, and their speeds taken across the places
    /// completed either side of each instant, in one more request.
    ///
    /// Both are completed **with** the provider's own rates, because the
    /// light time steps back along the body's velocity: completed without
    /// it, the Sun stood 21 arcseconds from itself. Only the speed the
    /// steps carry is replaced.
    fn differenced(
        &self,
        request: &PositionRequest<'_>,
        native: Frame,
    ) -> Result<Completed, CompletionError> {
        let mut completed = self.complete(request, native)?;
        let around: Vec<f64> = request
            .jds
            .iter()
            .flat_map(|jd| [jd - SPEED_STEP_DAYS, jd + SPEED_STEP_DAYS])
            .collect();
        let either_side = self.complete(
            &PositionRequest {
                jds: &around,
                ..*request
            },
            native,
        )?;
        for jd_index in 0..completed.columns.jd_count {
            for body_index in 0..completed.columns.body_count {
                let cells = (
                    completed.columns.at(jd_index, body_index),
                    either_side.columns.at(2 * jd_index, body_index),
                    either_side.columns.at(2 * jd_index + 1, body_index),
                );
                let (Some(here), Some(behind), Some(ahead)) = cells else {
                    continue;
                };
                if !(here.is_ok() && behind.is_ok() && ahead.is_ok()) {
                    continue;
                }
                let span = 2.0 * SPEED_STEP_DAYS;
                completed.columns.set_at(
                    jd_index,
                    body_index,
                    Cell {
                        lon_speed: difference_deg(ahead.lon, behind.lon) / span,
                        lat_speed: (ahead.lat - behind.lat) / span,
                        dist_speed: (ahead.dist - behind.dist) / span,
                        ..here
                    },
                );
            }
        }
        push_once(
            &mut completed.steps,
            Step {
                name: "speeds",
                implementation: Implementation::Sdk,
            },
        );
        Ok(completed)
    }

    /// The steps from the provider's native frame to the requested one.
    fn complete(
        &self,
        request: &PositionRequest<'_>,
        native: Frame,
    ) -> Result<Completed, CompletionError> {
        let wanted = request.frame;
        let mut steps = vec![Step {
            name: "positions",
            implementation: Implementation::Native,
        }];
        let native_request = request.in_frame(native);
        let mut columns = self.ask(&native_request, &mut steps)?;
        // The equinox before the centre, and before everything else.
        //
        // Every other step is a rotation or a shift within one epoch, and
        // carries a displacement as it carries anything. The equinox is
        // not: it changes which epoch the axes belong to, and the
        // observer's station is built in the equator **of date**. A
        // topocentric correction applied to J2000 columns would subtract
        // an of-date vector from a J2000 one, which is a wrong answer
        // rather than a refused one.
        //
        // `held` is the frame the columns are in as each step finishes, and
        // a later step is given that rather than the provider's native
        // frame: the centre step reads which corrections the columns carry
        // to decide how to take the observer's own displacement and
        // aberration. Given the native frame after the corrections step
        // had made the columns apparent, it took a geometric provider's
        // columns as still geometric and dropped the diurnal aberration,
        // 0.3 arcseconds turning once a day, which the conformance corpus
        // found as half a thousandth of a degree a day in every speed.
        let mut held = native;
        // The light time steps back along each body's rate, so the
        // rates are carried into it whether or not the caller asked for
        // speeds. Precessed without them, as an apparent place without
        // speeds once was, the Sun stood 20.7 arcseconds ahead of itself
        // and the Moon 9.3 from where it is seen.
        let rates =
            request.speeds || (wanted.corrections.light_time && !native.corrections.light_time);
        // A J2000 request that is corrected or seen from a place goes by
        // the equinox of date and comes back: the Earth's vectors the
        // corrections read and the observer's station are both of date,
        // so neither may meet J2000 columns (`03-design/frame-knobs.md`
        // §3.3).
        let via_date = wanted.equinox == Equinox::J2000
            && native.equinox == Equinox::J2000
            && (wanted.corrections != native.corrections || wanted.centre == Centre::Topocentric);
        let working = if via_date {
            Equinox::OfDate
        } else {
            wanted.equinox
        };
        if working == Equinox::OfDate && native.equinox == Equinox::J2000 {
            self.precess(
                &mut columns,
                request,
                held,
                Equinox::OfDate,
                rates,
                &mut steps,
            )?;
            held.equinox = Equinox::OfDate;
        }
        // The corrections next, while the columns are still geocentric:
        // light time, deflection and aberration are all about the path
        // light took to the **Earth's centre**, and the observer's own
        // displacement is a separate question that comes after them.
        //
        // A classical astronomy's place is its own definition: the text's
        // true place is the one the tradition reads, and it has no light
        // time, aberration or nutation to add. Correcting it would move
        // it by the SDK's Earth and the IAU's nutation, and take the light
        // time from a distance that is a fraction of the body's mean
        // rather than astronomical units — the text's Moon moved 0.08°,
        // its light time read as an astronomical unit's
        // (`03-design/classical-chart-measured.md`). So the provider's
        // place stands, stamped as the provider's.
        if wanted.corrections != native.corrections {
            if self.capabilities.astronomy == Astronomy::Classical {
                push_once(
                    &mut steps,
                    Step {
                        name: "corrections",
                        implementation: Implementation::Native,
                    },
                );
            } else {
                self.correct(&mut columns, request, native, &mut steps)?;
            }
            held.corrections = wanted.corrections;
        }
        if wanted.centre != native.centre {
            self.recentre(&mut columns, request, held, &mut steps)?;
        }
        // Back to the equinox asked for, last of the steps of one epoch.
        if held.equinox != wanted.equinox {
            self.precess(
                &mut columns,
                request,
                held,
                wanted.equinox,
                rates,
                &mut steps,
            )?;
        }
        // The zodiac is a shift of ecliptic longitude, so it is applied
        // while the columns are ecliptic: before a rotation out of the
        // ecliptic, after a rotation into it. A rotation to the equator
        // takes the tropical longitude, so a sidereal native frame is
        // shifted first.
        let shift = wanted.zodiac != native.zodiac;
        let native_ecliptic = native.coordinates == Coordinates::Ecliptic;
        if shift && native_ecliptic {
            self.shift_zodiac(
                &mut columns,
                request,
                (native.zodiac, wanted.zodiac),
                native.coordinates,
                &mut steps,
            )?;
        }
        if wanted.coordinates != native.coordinates {
            self.rotate(&mut columns, request, wanted.coordinates, &mut steps)?;
        }
        if shift && !native_ecliptic {
            self.shift_zodiac(
                &mut columns,
                request,
                (native.zodiac, wanted.zodiac),
                wanted.coordinates,
                &mut steps,
            )?;
        }
        columns.frame = wanted;
        Ok(Completed { columns, steps })
    }

    /// The columns carried from the equinox the provider answered in to
    /// the one the request asks for.
    ///
    /// J2000 to the equinox of date is the direction every chart needs: a
    /// theory is stated at a fixed epoch and a chart is cast in the
    /// equinox of its own moment. The mean equinox of date back to J2000
    /// is its inverse, for a position asked on J2000 (SR-111); columns
    /// that carry the nutation are refused by the same name, since the
    /// precession alone would leave it in.
    ///
    /// Precession is defined on the equator, so an ecliptic frame is
    /// turned to the equator of J2000, precessed, and turned back to the
    /// ecliptic **of date** — with each end's own mean obliquity, taken
    /// from the precession model itself so the frame and the rotation
    /// that reaches it cannot come from two different theories.
    fn precess(
        &self,
        columns: &mut PositionColumns,
        request: &PositionRequest<'_>,
        held: Frame,
        to: Equinox,
        rates: bool,
        steps: &mut Vec<Step>,
    ) -> Result<(), CompletionError> {
        let direction = match (held.equinox, to) {
            (Equinox::J2000, Equinox::OfDate) => Precessing::ToDate,
            (Equinox::OfDate, Equinox::J2000) if !held.corrections.nutation => Precessing::ToJ2000,
            _ => return Err(CompletionError::Unsupported { step: "equinox" }),
        };
        if self.policy == OverridePolicy::NativeOnly {
            return Err(CompletionError::PolicyRefused {
                step: "equinox",
                policy: self.policy,
            });
        }
        let model = self.sdk_precession()?;
        let epoch = Turn::at_j2000(model);
        for (jd_index, jd) in request.jds.iter().enumerate() {
            let tt = self.tt_at(*jd, request.scale, steps)?;
            let carrier = Carrier::new((model, direction), epoch, tt, held.coordinates, rates);
            for body_index in 0..columns.body_count {
                let Some(cell) = columns.at(jd_index, body_index) else {
                    continue;
                };
                if cell.is_ok() {
                    columns.set_at(jd_index, body_index, precess_cell(cell, &carrier));
                }
            }
        }
        push_once(
            steps,
            Step {
                name: "equinox",
                implementation: Implementation::Sdk,
            },
        );
        Ok(())
    }

    /// Geometric positions turned into apparent ones: light time,
    /// gravitational deflection by the Sun, annual aberration, and
    /// nutation.
    ///
    /// Only geometric to apparent is done — the direction a provider that
    /// answers a theory needs. Undoing corrections is a different
    /// question and is refused by the same name.
    ///
    /// **Why after the equinox rather than before it.** The textbook
    /// chain corrects in the barycentric frame of J2000 and rotates
    /// afterwards. Correcting after the rotation gives the same answer
    /// provided every vector is expressed in the frame the columns are
    /// in, and [`sky::earth_at`] returns the Earth's velocity and
    /// heliocentric position already rotated to the equator of date. So
    /// the pipeline keeps one order — rotate, then correct, then
    /// recentre — rather than two that have to be kept in step.
    ///
    /// **Light time without a second call.** Seeing a body where it was
    /// `distance / c` ago normally means asking the provider again at a
    /// retarded instant. It does not here: the columns carry the body's
    /// own rate, so the retarded place is one step back along it. The
    /// step is 8 minutes for the Sun and 1.3 seconds for the Moon, over
    /// which the second-order term is far below the arcsecond.
    ///
    /// A body that is a **direction** — a node, an apogee — takes none of
    /// this. Nothing is there for light to leave, nothing occupies a
    /// place for the Sun to deflect, and the port says so
    /// ([`Body::is_placed`]).
    fn correct(
        &self,
        columns: &mut PositionColumns,
        request: &PositionRequest<'_>,
        native: Frame,
        steps: &mut Vec<Step>,
    ) -> Result<(), CompletionError> {
        let wanted = request.frame.corrections;
        if native.corrections != Corrections::GEOMETRIC {
            return Err(CompletionError::Unsupported {
                step: "corrections",
            });
        }
        // Light time is a distance over the speed of light, so a distance
        // in any unit but the astronomical one would give a wrong answer
        // rather than a refused one.
        if self.capabilities.distance_unit != DistanceUnit::AstronomicalUnits {
            return Err(CompletionError::Unsupported {
                step: "corrections over distances not in astronomical units",
            });
        }
        if self.policy == OverridePolicy::NativeOnly {
            return Err(CompletionError::PolicyRefused {
                step: "corrections",
                policy: self.policy,
            });
        }
        // The Earth's place is carried by the IAU 2006 bias-precession and
        // the nutation summed is IAU 2000B.
        self.sdk_models(wanted.nutation, true, false)?;
        for (jd_index, jd) in request.jds.iter().enumerate() {
            let tt = self.tt_at(*jd, request.scale, steps)?;
            let earth = sky::earth_at_fitted(tt);
            let (obliquity, implementation) = self.obliquity_by(*jd, request.scale, steps)?;
            // Nutation in longitude, which on the ecliptic is added to the
            // longitude directly. The obliquity alone carries only the
            // nutation in obliquity, and a step that applied one and not
            // the other would be wrong by up to seventeen arcseconds. The
            // SDK's obliquity summed the same series at the same instant
            // and kept it, to the bit; a provider's obliquity is its own,
            // so the series is summed here.
            let nutation_lon_deg = if implementation == Implementation::Sdk {
                obliquity.nutation_lon_deg
            } else {
                let (date1, date2) = tt.split();
                iau::nutation(date1, date2).dpsi.to_degrees()
            };
            for (body_index, body) in request.bodies.iter().enumerate() {
                let Some(cell) = columns.at(jd_index, body_index) else {
                    continue;
                };
                if !cell.is_ok() {
                    continue;
                }
                columns.set_at(
                    jd_index,
                    body_index,
                    correct_cell(
                        cell,
                        *body,
                        wanted,
                        &earth,
                        (obliquity.mean_deg, obliquity.true_deg),
                        nutation_lon_deg,
                        native.coordinates,
                    ),
                );
            }
        }
        push_once(
            steps,
            Step {
                name: "corrections",
                implementation: Implementation::Sdk,
            },
        );
        Ok(())
    }

    /// The columns as seen from the request's place rather than from the
    /// centre of the Earth, which is what a chart cast for a place asks
    /// for and what every recorded chart in the conformance corpus is
    /// (`docs/03-design/topocentric-measured.md`).
    ///
    /// Only geocentric to topocentric is done. A heliocentric or
    /// barycentric centre is a different question — it needs the Earth's
    /// own place in the solar system rather than the observer's on the
    /// Earth — and is refused by the same name, as is a sidereal native
    /// frame, whose longitudes are not the ecliptic's.
    fn recentre(
        &self,
        columns: &mut PositionColumns,
        request: &PositionRequest<'_>,
        native: Frame,
        steps: &mut Vec<Step>,
    ) -> Result<(), CompletionError> {
        if native.centre == Centre::Geocentric && request.frame.centre == Centre::Heliocentric {
            return self.heliocentre(columns, request, native, steps);
        }
        if native.centre != Centre::Geocentric || request.frame.centre != Centre::Topocentric {
            return Err(CompletionError::Unsupported { step: "centre" });
        }
        if native.zodiac != Zodiac::Tropical {
            return Err(CompletionError::Unsupported {
                step: "sidereal-topocentric",
            });
        }
        // The provider was asked for the topocentric frame above and could
        // not give it — or was not asked, because the policy is
        // `sdk-only` — so the SDK's own routine is the only implementation
        // left, and `native-only` refuses it.
        if self.policy == OverridePolicy::NativeOnly {
            return Err(CompletionError::PolicyRefused {
                step: "centre",
                policy: self.policy,
            });
        }
        // `positions` refuses a topocentric request with no place before
        // any of this, so a request that reaches here carries one.
        let Some(place) = request.observer else {
            return Err(CompletionError::Unsupported { step: "centre" });
        };
        // The station turns with the IERS 2010 sidereal time.
        self.sdk_models(false, false, true)?;
        for (jd_index, jd) in request.jds.iter().enumerate() {
            let (ut1, tt) = self.both_scales(*jd, request.scale, steps)?;
            let mut station = Station::at(place, ut1, tt);
            if native.coordinates == Coordinates::Ecliptic {
                // The station is built in the equator of date; the columns
                // are ecliptic, so it is turned once rather than every
                // cell being turned twice.
                let obliquity = self.obliquity(*jd, request.scale, steps)?;
                station = station.in_ecliptic(if native.corrections.nutation {
                    obliquity.true_deg
                } else {
                    obliquity.mean_deg
                });
            }
            for (body_index, body) in request.bodies.iter().enumerate() {
                let Some(cell) = columns.at(jd_index, body_index) else {
                    continue;
                };
                columns.set_at(
                    jd_index,
                    body_index,
                    station.seen(cell, *body, native.corrections, request.speeds),
                );
            }
        }
        push_once(
            steps,
            Step {
                name: "centre",
                implementation: Implementation::Sdk,
            },
        );
        Ok(())
    }

    /// Geocentric columns seen from the Sun's centre: each body's place
    /// less the geocentric Sun's, in the frame the columns hold
    /// (`03-design/frame-knobs.md` §3.3). Any provider's geocentric sky
    /// answers it, so no provider needs a heliocentric theory of its own.
    ///
    /// Geometric places only: light time, aberration and deflection are
    /// all about the light reaching the Earth, and a heliocentric place
    /// corrected by them would mix two observers. The Sun itself and the
    /// lunar points, which have no heliocentric place, are refused cell by
    /// cell. The barycentre is refused: no theory here holds the Sun's
    /// offset from it.
    fn heliocentre(
        &self,
        columns: &mut PositionColumns,
        request: &PositionRequest<'_>,
        held: Frame,
        steps: &mut Vec<Step>,
    ) -> Result<(), CompletionError> {
        let corrections = held.corrections;
        if corrections.light_time || corrections.aberration || corrections.deflection {
            return Err(CompletionError::Unsupported {
                step: "heliocentric corrections",
            });
        }
        if self.policy == OverridePolicy::NativeOnly {
            return Err(CompletionError::PolicyRefused {
                step: "centre",
                policy: self.policy,
            });
        }
        // The Sun in the very frame the columns hold, by the same steps.
        let sun = self.complete(
            &PositionRequest {
                bodies: &[Body::Sun],
                frame: Frame {
                    centre: Centre::Geocentric,
                    ..held
                },
                observer: None,
                ..*request
            },
            self.capabilities.native_frame,
        )?;
        for jd_index in 0..columns.jd_count {
            let Some(origin) = sun.columns.at(jd_index, 0) else {
                continue;
            };
            for (body_index, body) in request.bodies.iter().enumerate() {
                let Some(cell) = columns.at(jd_index, body_index) else {
                    continue;
                };
                let seen = if *body == Body::Sun || !body.is_placed() {
                    Cell::failed(CellStatus::UnsupportedBody)
                } else if !cell.is_ok() {
                    cell
                } else if !origin.is_ok() {
                    Cell::failed(origin.status)
                } else {
                    topocentric::seen_from(cell, origin, request.speeds)
                };
                columns.set_at(jd_index, body_index, seen);
            }
        }
        push_once(
            steps,
            Step {
                name: "centre",
                implementation: Implementation::Sdk,
            },
        );
        Ok(())
    }

    /// Rotates every cell between the ecliptic and the equator with the
    /// true obliquity (the frames here carry nutation) or the mean one.
    fn rotate(
        &self,
        columns: &mut PositionColumns,
        request: &PositionRequest<'_>,
        to: Coordinates,
        steps: &mut Vec<Step>,
    ) -> Result<(), CompletionError> {
        let name = match to {
            Coordinates::Ecliptic => "rotate-equatorial-to-ecliptic",
            Coordinates::Equatorial => "rotate-ecliptic-to-equatorial",
        };
        for (jd_index, jd) in request.jds.iter().enumerate() {
            let obliquity = self.obliquity(*jd, request.scale, steps)?;
            let eps = if request.frame.corrections.nutation {
                obliquity.true_deg
            } else {
                obliquity.mean_deg
            };
            for body_index in 0..columns.body_count {
                let Some(cell) = columns.at(jd_index, body_index) else {
                    continue;
                };
                if cell.is_ok() {
                    columns.set_at(
                        jd_index,
                        body_index,
                        rotate_cell(cell, to, eps, request.speeds),
                    );
                }
            }
        }
        push_once(
            steps,
            Step {
                name,
                implementation: Implementation::Sdk,
            },
        );
        Ok(())
    }

    /// Moves longitudes between the tropical and a sidereal zodiac; the
    /// columns hold `coordinates`, which must be ecliptic.
    fn shift_zodiac(
        &self,
        columns: &mut PositionColumns,
        request: &PositionRequest<'_>,
        (from, to): (Zodiac, Zodiac),
        coordinates: Coordinates,
        steps: &mut Vec<Step>,
    ) -> Result<(), CompletionError> {
        if coordinates != Coordinates::Ecliptic {
            return Err(CompletionError::Unsupported {
                step: "sidereal-equatorial",
            });
        }
        // The provider's override when the policy allows and it declares
        // one, else the SDK's catalogue under the precession model in
        // force, on the basis asked. Each side's member is chosen for
        // itself: a provider native in its own sidereal zodiac, asked for
        // another, gives its own value and takes the SDK's for the other.
        let [from_side, to_side] = [from, to].map(|zodiac| match zodiac {
            Zodiac::Sidereal { ayanamsha } => self
                .choose_ayanamsha(Some(ayanamsha))
                .map(|implementation| Some((ayanamsha, implementation))),
            Zodiac::Tropical => Ok(None),
        });
        let (from_side, to_side) = (from_side?, to_side?);
        let mut ayanamsha_steps = Vec::new();
        // A side whose provider declined the basis asked: the catalogue
        // answered it instead, which the stamp then says.
        let mut declined = [false; 2];
        let mut value = |side: Option<(Ayanamsha, Implementation)>,
                         which: usize,
                         jd: f64|
         -> Result<f64, CompletionError> {
            let Some((ayanamsha, implementation)) = side else {
                return Ok(0.0);
            };
            if implementation == Implementation::Native {
                match self.provider.ayanamsha_deg(
                    jd,
                    request.scale,
                    ayanamsha,
                    self.ayanamsha_basis,
                    self.conventions,
                ) {
                    Ok(value) => return Ok(value),
                    Err(ProviderError::Unsupported { .. })
                        if self.policy != OverridePolicy::NativeOnly =>
                    {
                        if let Some(flag) = declined.get_mut(which) {
                            *flag = true;
                        }
                    }
                    Err(ProviderError::Unsupported { .. }) => {
                        return Err(CompletionError::PolicyRefused {
                            step: "ayanamsha",
                            policy: self.policy,
                        });
                    }
                    Err(error) => return Err(error.into()),
                }
            }
            let tt = self.tt_at(jd, request.scale, &mut ayanamsha_steps)?;
            self.sdk_ayanamsha_deg(ayanamsha, tt)
        };
        for (jd_index, jd) in request.jds.iter().enumerate() {
            let shift = value(from_side, 0, *jd)? - value(to_side, 1, *jd)?;
            for body_index in 0..columns.body_count {
                let Some(cell) = columns.at(jd_index, body_index) else {
                    continue;
                };
                if cell.is_ok() {
                    columns.set_at(
                        jd_index,
                        body_index,
                        Cell {
                            lon: normalise_deg(cell.lon + shift),
                            ..cell
                        },
                    );
                }
            }
        }
        for step in ayanamsha_steps {
            push_once(steps, step);
        }
        for (which, side) in [from_side, to_side].into_iter().enumerate() {
            let Some((_, implementation)) = side else {
                continue;
            };
            let implementation = if declined.get(which).copied().unwrap_or(false) {
                Implementation::Sdk
            } else {
                implementation
            };
            push_once(
                steps,
                Step {
                    name: "ayanamsha",
                    implementation,
                },
            );
        }
        push_once(
            steps,
            Step {
                name: "zodiac-shift",
                implementation: Implementation::Sdk,
            },
        );
        Ok(())
    }
}

impl<P: EphemerisProvider + ?Sized> Completion<'_, P> {
    /// The frame "apparent" means for this provider: the geocentric
    /// equator of date with every correction for a modern ephemeris,
    /// whatever frame it states its theory in, and a classical text's own
    /// frame, whose sunrise and places are its definitions, in equatorial
    /// coordinates. Taking a modern provider's native frame instead read
    /// the built-in ephemeris on the J2000 equator without light time or
    /// aberration: 1.3° of right ascension in 1900, a minute of every
    /// sunrise in 2025.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// use teistro_port_ephemeris::{Coordinates, Frame, Zodiac};
    ///
    /// let frame = sky.apparent_frame();
    /// assert_eq!(frame, Frame::CANONICAL.with_coordinates(Coordinates::Equatorial).with_zodiac(Zodiac::Tropical));
    /// ```
    #[must_use]
    pub fn apparent_frame(&self) -> Frame {
        let base = match self.capabilities.astronomy {
            Astronomy::Classical => self.capabilities.native_frame,
            Astronomy::Modern => Frame::CANONICAL,
        };
        base.with_coordinates(Coordinates::Equatorial)
            .with_zodiac(Zodiac::Tropical)
    }
}

impl<P: EphemerisProvider + ?Sized> ApparentPositions for Completion<'_, P> {
    fn coverage(&self) -> Coverage {
        Completion::coverage(self)
    }

    fn apparent(&self, body: Body, ut1: JulianDay<Ut1>) -> Result<Apparent, Error> {
        let jds = [ut1.get()];
        let bodies = [body];
        let request = PositionRequest::new(&jds, TimeScale::Ut1, &bodies, self.apparent_frame())
            .without_speeds();
        let done = self.positions(&request)?;
        apparent_cell(&done, 0, body, ut1, self.capabilities.distance_unit)
    }

    fn apparent_many(
        &self,
        body: Body,
        ut1: &[JulianDay<Ut1>],
        out: &mut Vec<Apparent>,
    ) -> Result<(), Error> {
        out.clear();
        if ut1.is_empty() {
            return Ok(());
        }
        let jds: Vec<f64> = ut1.iter().map(|at| at.get()).collect();
        let bodies = [body];
        let request = PositionRequest::new(&jds, TimeScale::Ut1, &bodies, self.apparent_frame())
            .without_speeds();
        let done = self.positions(&request)?;
        out.reserve(ut1.len());
        for (row, at) in ut1.iter().enumerate() {
            out.push(apparent_cell(
                &done,
                row,
                body,
                *at,
                self.capabilities.distance_unit,
            )?);
        }
        Ok(())
    }

    fn describe(&self) -> String {
        format!(
            "{} through the ephemeris port ({} overrides)",
            self.capabilities.identity,
            self.policy.key()
        )
    }

    /// A modern engine's own rise and set search, under a policy that
    /// lets it answer (boundary audit, rank 6). A classical astronomy's
    /// sunrise is its definition and is asked where the text's day is
    /// reckoned, not here; an engine that declines the request's horizon
    /// under `prefer-native` hands it back to the SDK's solver.
    fn native_horizon_event(
        &self,
        request: &HorizonRequest,
    ) -> Option<Result<Option<JulianDay<Ut1>>, Error>> {
        if self.capabilities.astronomy != Astronomy::Modern
            || self.choose(Overrides::RISE_SET, "rise-set").ok()? != Implementation::Native
        {
            return None;
        }
        let request = HorizonRequest {
            conventions: self.conventions,
            ..*request
        };
        match self.provider.horizon_event(&request) {
            Ok(found) => Some(Ok(found)),
            Err(ProviderError::Unsupported { .. })
                if self.policy == OverridePolicy::PreferNative =>
            {
                None
            }
            Err(error) => Some(Err(CompletionError::from(error).into())),
        }
    }
}

/// One row of a completed grid as an equatorial position, or the
/// provider's refusal for that cell.
///
/// The distance is in astronomical units whatever the provider counts
/// in: a classical astronomy's distance is a ratio to the body's mean
/// (`DistanceUnit::MeanDistances`), and read as astronomical units it put
/// the Moon as far off as the Sun, so her phase came out of two parallel
/// vectors and her parallax was lost (SR-127). It is scaled by the body's
/// mean distance ([`crate::rise_set::mean_distance_au`]).
pub(crate) fn apparent_cell(
    done: &Completed,
    row: usize,
    body: Body,
    ut1: JulianDay<Ut1>,
    unit: DistanceUnit,
) -> Result<Apparent, Error> {
    let cell = done
        .columns
        .at(row, 0)
        .ok_or_else(|| Error::internal("a grid has a cell for every instant"))?;
    if !cell.is_ok() {
        return Err(Error::new(
            cell.status.status(),
            format!(
                "{} at {ut1}: the provider answered {:?}",
                body.key(),
                cell.status
            ),
        )
        .with_field("jd"));
    }
    Ok(Apparent {
        ra_deg: cell.lon,
        dec_deg: cell.lat,
        distance_au: distance_in_au(body, cell.dist, unit),
    })
}

/// A provider's distance in astronomical units: unchanged when it counts
/// in them, its ratio times the body's mean distance when it counts in
/// mean distances, and unchanged for a body with no mean distance, which
/// no classical astronomy offers at a distance.
///
/// ```
/// use teistro_astro::completion::distance_in_au;
/// use teistro_astro::rise_set::AU_KM;
/// use teistro_port_ephemeris::{Body, DistanceUnit};
///
/// assert_eq!(distance_in_au(Body::Moon, 0.0025, DistanceUnit::AstronomicalUnits), 0.0025);
/// // A Moon at her mean distance is 384 400 km off, not one au.
/// let moon = distance_in_au(Body::Moon, 1.0, DistanceUnit::MeanDistances);
/// assert!((moon * AU_KM - 384_400.0).abs() < 1e-6);
/// ```
#[must_use]
pub fn distance_in_au(body: Body, dist: f64, unit: DistanceUnit) -> f64 {
    match unit {
        DistanceUnit::AstronomicalUnits => dist,
        DistanceUnit::MeanDistances => {
            crate::rise_set::mean_distance_au(body).map_or(dist, |mean| dist * mean)
        }
    }
}

/// A cell's rate as a rectangular velocity in the equatorial frame,
/// astronomical units a day.
///
/// The product rule over the three spherical factors, then the same
/// rotation the position takes. The obliquity's own rate is neglected;
/// it is under half an arcsecond a year.
fn rectangular_rate(cell: Cell, coordinates: Coordinates, obliquity_deg: f64) -> [f64; 3] {
    let lon = cell.lon.to_radians();
    let lat = cell.lat.to_radians();
    let d_lon = cell.lon_speed.to_radians();
    let d_lat = cell.lat_speed.to_radians();
    let (sin_lat, cos_lat) = math::sin_cos(lat);
    let (sin_lon, cos_lon) = math::sin_cos(lon);
    let r = cell.dist;
    let d_r = cell.dist_speed;
    let rate = [
        d_r * cos_lat * cos_lon - r * sin_lat * d_lat * cos_lon - r * cos_lat * sin_lon * d_lon,
        d_r * cos_lat * sin_lon - r * sin_lat * d_lat * sin_lon + r * cos_lat * cos_lon * d_lon,
        d_r * sin_lat + r * cos_lat * d_lat,
    ];
    match coordinates {
        Coordinates::Equatorial => rate,
        // A velocity rotates like a position, so it takes the same
        // rotation rather than a second copy of its matrix; the sign is
        // held by `the_rate_takes_the_same_rotation_as_the_position`.
        Coordinates::Ecliptic => {
            iau::vector::rxp(&ecliptic_to_equatorial_matrix(obliquity_deg), &rate)
        }
    }
}

/// The rotation that carries an ecliptic vector to the equator: about
/// the x axis, by the obliquity, in ERFA's sense of the word.
fn ecliptic_to_equatorial_matrix(obliquity_deg: f64) -> iau::vector::Matrix3 {
    let mut matrix = iau::vector::ir();
    iau::vector::rx(-obliquity_deg.to_radians(), &mut matrix);
    matrix
}

/// A vector scaled to unit length; zero stays zero.
fn unit(v: [f64; 3]) -> [f64; 3] {
    let length = v.iter().map(|c| c * c).sum::<f64>().sqrt();
    if length == 0.0 {
        return v;
    }
    [v[0] / length, v[1] / length, v[2] / length]
}

/// A direction as a unit vector, and back.
fn to_vector(p: Spherical) -> [f64; 3] {
    let lon = p.lon_deg.to_radians();
    let lat = p.lat_deg.to_radians();
    let (sin_lon, cos_lon) = math::sin_cos(lon);
    let (sin_lat, cos_lat) = math::sin_cos(lat);
    [cos_lat * cos_lon, cos_lat * sin_lon, sin_lat]
}

fn to_spherical(v: [f64; 3]) -> Spherical {
    let flat = math::hypot(v[0], v[1]);
    Spherical {
        lon_deg: math::atan2(v[1], v[0]).to_degrees().rem_euclid(360.0),
        lat_deg: math::atan2(v[2], flat).to_degrees(),
    }
}

/// Precesses one cell.
///
/// The speeds are carried the way [`rotate_cell`] carries them — the
/// transform applied a short step either side — so the precession
/// matrix's own rate is neglected. It turns by about fifty arcseconds a
/// year, which over the step used here is under a microarcsecond.
/// Which way the equinox step carries the columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Precessing {
    /// From J2000 to the mean equinox of date.
    ToDate,
    /// From the mean equinox of date to J2000.
    ToJ2000,
}

/// A mean obliquity as a turn between the ecliptic and the equator: its
/// sine and its cosine, taken once for every place turned by it.
#[derive(Clone, Copy, Debug)]
struct Turn(f64, f64);

impl Turn {
    fn by(obliquity_deg: f64) -> Turn {
        let (sine, cosine) = math::sin_cos(obliquity_deg * iau::DEG2RAD);
        Turn(sine, cosine)
    }

    /// J2000.0's own, which every instant of a request shares.
    fn at_j2000(model: PrecessionModel) -> Turn {
        Turn::by(precession::mean_obliquity_deg(
            model,
            JulianDay::<Tt>::literal(2_451_545.0),
        ))
    }
}

/// The change of equinox at one instant, built once for every body asked
/// at it: the precession matrix and each end's mean obliquity at the
/// instant and, for a speed, a step either side of it. A cell carried
/// through it is the same bits as one that built its own, and the Sun and
/// the Moon of one instant no longer build the matrix twice each.
struct Carrier {
    direction: Precessing,
    coordinates: Coordinates,
    /// At the instant, then `PRECESSION_STEP_DAYS` ahead and behind when
    /// speeds are asked: the matrix, and the obliquity carried from and
    /// to.
    frames: [(iau::vector::Matrix3, Turn, Turn); 3],
    /// Whether `frames` holds the two steps.
    speeds: bool,
}

/// The half-width a precessed speed is differenced across, days.
const PRECESSION_STEP_DAYS: f64 = 1e-3;

impl Carrier {
    fn new(
        (model, direction): (PrecessionModel, Precessing),
        epoch: Turn,
        tt: JulianDay<Tt>,
        coordinates: Coordinates,
        speeds: bool,
    ) -> Carrier {
        // Each end's own mean obliquity: J2000's, and the instant's.
        let frame = |at: JulianDay<Tt>| {
            let (matrix, obliquity_deg) = precession::matrix_and_obliquity_deg(model, at);
            let of_date = Turn::by(obliquity_deg);
            let (from, to) = match direction {
                Precessing::ToDate => (epoch, of_date),
                Precessing::ToJ2000 => (of_date, epoch),
            };
            (matrix, from, to)
        };
        let here = frame(tt);
        let frames = if speeds {
            let step = |days: f64| frame(JulianDay::<Tt>::literal(tt.get() + days));
            [
                here,
                step(PRECESSION_STEP_DAYS),
                step(-PRECESSION_STEP_DAYS),
            ]
        } else {
            [here; 3]
        };
        Carrier {
            direction,
            coordinates,
            frames,
            speeds,
        }
    }

    /// A place carried through the frame `which` (0 the instant, 1 ahead,
    /// 2 behind).
    fn carry(&self, which: usize, p: Spherical) -> Spherical {
        let Some((matrix, from, to)) = self.frames.get(which) else {
            return p;
        };
        let equatorial = match self.coordinates {
            Coordinates::Ecliptic => sky::ecliptic_to_equatorial_by(p, (from.0, from.1)),
            Coordinates::Equatorial => p,
        };
        let v = to_vector(equatorial);
        let moved = match self.direction {
            Precessing::ToDate => iau::vector::rxp(matrix, &v),
            Precessing::ToJ2000 => iau::vector::trxp(matrix, &v),
        };
        let of_date = to_spherical(moved);
        match self.coordinates {
            Coordinates::Ecliptic => sky::equatorial_to_ecliptic_by(of_date, (to.0, to.1)),
            Coordinates::Equatorial => of_date,
        }
    }
}

fn precess_cell(cell: Cell, carrier: &Carrier) -> Cell {
    // The frame of date moves, so a place carried into it is carried with
    // the matrix and the obliquity **of its own instant**: a speed taken
    // through the matrix of the middle instant alone is the speed in a
    // frame that stood still, and lost the precession's own 50 arcseconds
    // a year from every body, which the conformance corpus found as
    // 3.8e-5 degrees a day in each.
    let here = carrier.carry(
        0,
        Spherical {
            lon_deg: cell.lon,
            lat_deg: cell.lat,
        },
    );
    let (lon_speed, lat_speed) = if carrier.speeds {
        let h = PRECESSION_STEP_DAYS;
        let step = |which: usize, days: f64| {
            carrier.carry(
                which,
                Spherical {
                    lon_deg: cell.lon + cell.lon_speed * days,
                    lat_deg: cell.lat + cell.lat_speed * days,
                },
            )
        };
        let (ahead, behind) = (step(1, h), step(2, -h));
        (
            difference_deg(ahead.lon_deg, behind.lon_deg) / (2.0 * h),
            (ahead.lat_deg - behind.lat_deg) / (2.0 * h),
        )
    } else {
        (0.0, 0.0)
    };
    Cell {
        lon: here.lon_deg,
        lat: here.lat_deg,
        lon_speed,
        lat_speed,
        ..cell
    }
}

/// The half-width a completed speed is differenced across, days: short
/// enough that the Moon's topocentric curvature, its fastest, costs under
/// 1e-6 degrees a day, and long enough that a place's last bits cost less.
const SPEED_STEP_DAYS: f64 = 1e-4;

/// Light's own speed, astronomical units a day.
const AU_PER_DAY_LIGHT: f64 = 173.144_632_674_240_5;

/// Turns one geometric cell into an apparent one.
///
/// The order is the one the corrections physically happen in: the light
/// left the body first, was bent by the Sun on the way, and arrived at a
/// moving Earth. Nutation is last because it is a change of frame rather
/// than a change of what is seen.
fn correct_cell(
    cell: Cell,
    body: Body,
    wanted: Corrections,
    earth: &sky::EarthAt,
    obliquities: (f64, f64),
    nutation_longitude_deg: f64,
    coordinates: Coordinates,
) -> Cell {
    let (mean_deg, true_deg) = obliquities;
    // Everything below is done on the equator, because that is the frame
    // ERFA's routines and the Earth's state are expressed in.
    let to_equatorial = |p: Spherical| match coordinates {
        Coordinates::Ecliptic => sky::ecliptic_to_equatorial(p, mean_deg),
        Coordinates::Equatorial => p,
    };

    // Light time: the body is seen where it was `distance / c` ago, and
    // "where it was" means in a frame that does not itself move.
    //
    // Stepping back along the body's **geocentric** rate is wrong and
    // wrong by exactly the amount that matters. The Sun's geocentric
    // motion is the Earth's own orbital motion seen from the other end,
    // so a step back along it duplicates the aberration applied
    // afterwards: measured, the two cancelled and left the Sun 20.9
    // arcseconds from the engine, which is the whole of the correction.
    //
    // The body's barycentric motion is its geocentric motion plus the
    // Earth's, and the Earth's is already to hand. For the Sun that sum
    // is nearly nothing — the Sun hardly moves about the barycentre —
    // which is why the Sun's apparent place is aberration and almost no
    // light time at all.
    //
    // The step is taken on the scaled vector and the direction taken
    // back from it, never the other way about: a node or an apogee is a
    // *direction*, carrying no distance at all, and scaling one by its
    // zero distance destroys the only thing it has. The guard below
    // keeps such a cell on its unit vector untouched.
    let mut direction = to_vector(to_equatorial(Spherical {
        lon_deg: cell.lon,
        lat_deg: cell.lat,
    }));
    // The distance is the light-time corrected one as well: the body is
    // as far away as where it was seen, not as where it is now. Keeping the
    // geometric distance put a planet 1e-4 AU from the corpus's apparent
    // one, as far out as its radial speed times the light time, and the
    // Sun, which hardly moves about the barycentre, within 6e-8.
    let mut distance = cell.dist;
    if wanted.light_time && body.is_placed() && cell.dist > 0.0 {
        let tau = cell.dist / AU_PER_DAY_LIGHT;
        let rate = rectangular_rate(cell, coordinates, mean_deg);
        let mut geocentric = direction.map(|component| component * cell.dist);
        for (index, slot) in geocentric.iter_mut().enumerate() {
            let barycentric = rate.get(index).copied().unwrap_or(0.0)
                + earth.velocity_au_per_day.get(index).copied().unwrap_or(0.0);
            *slot -= barycentric * tau;
        }
        distance = geocentric.iter().map(|c| c * c).sum::<f64>().sqrt();
        direction = unit(geocentric);
    }

    if body.is_placed() {
        if wanted.deflection {
            // **Not** `ldsun`. That routine assumes the source is at
            // infinity and so takes the direction from the Sun to it as
            // the direction from the observer to it — true of a star,
            // false of a planet, and catastrophically false near
            // conjunction, where the two are opposite and the routine's
            // own limiter is all that keeps the answer finite. Measured
            // against the engine it put the Moon 719 arcseconds out.
            //
            // The Sun-to-body direction is available rather than
            // approximated: the observer's heliocentric vector plus the
            // body's geocentric one. The vectors it takes are unit
            // vectors, which is the other half of what `ldsun` was
            // hiding — a position in astronomical units is near enough
            // to unit to look right and is not.
            let em = earth.sun_distance_au;
            let to_body = [
                earth.heliocentric_au[0] + cell.dist * direction[0],
                earth.heliocentric_au[1] + cell.dist * direction[1],
                earth.heliocentric_au[2] + cell.dist * direction[2],
            ];
            direction = iau::apparent::ld(
                1.0,
                &direction,
                &unit(to_body),
                &unit(earth.heliocentric_au),
                em,
                1e-6 / (em * em).max(1.0),
            );
        }
        if wanted.aberration {
            let v = [
                earth.velocity_au_per_day[0] / AU_PER_DAY_LIGHT,
                earth.velocity_au_per_day[1] / AU_PER_DAY_LIGHT,
                earth.velocity_au_per_day[2] / AU_PER_DAY_LIGHT,
            ];
            let speed_squared: f64 = v.iter().map(|c| c * c).sum();
            direction = iau::apparent::ab(
                &direction,
                &v,
                earth.sun_distance_au,
                (1.0 - speed_squared).sqrt(),
            );
        }
    }

    let corrected = to_spherical(direction);
    // Nutation is a frame change rather than a change in what is seen,
    // and it is a change of the **equator** rather than of the ecliptic.
    // That decides both branches below, and getting it wrong is invisible
    // in a longitude.
    //
    // On the ecliptic: the ecliptic of date is the *mean* ecliptic,
    // because the ecliptic plane is not what nutates. So the conversion
    // out takes the mean obliquity whether nutation was asked for or not,
    // and what nutation does is slide the equinox along that ecliptic —
    // the nutation in longitude added to the longitude, with the latitude
    // untouched. Converting with the *true* obliquity instead tilts the
    // latitude by the nutation in obliquity, which measured against the
    // engine was 9.9 arcseconds on every body at once, the Sun included
    // — and the Sun has no ecliptic latitude to be wrong about, which is
    // what gave it away. The longitudes agreed to a fifth of an
    // arcsecond throughout.
    //
    // On the equator: the whole nutation matrix, not half of it. The
    // vector arrives in the mean equator and equinox of date and apparent
    // equatorial coordinates are of the true one.
    let here = match coordinates {
        Coordinates::Ecliptic => {
            let mut here = sky::equatorial_to_ecliptic(corrected, mean_deg);
            if wanted.nutation {
                here.lon_deg = (here.lon_deg + nutation_longitude_deg).rem_euclid(360.0);
            }
            here
        }
        Coordinates::Equatorial if wanted.nutation => to_spherical(iau::vector::rxp(
            &iau::apparent::numat(
                mean_deg.to_radians(),
                nutation_longitude_deg.to_radians(),
                (true_deg - mean_deg).to_radians(),
            ),
            &direction,
        )),
        Coordinates::Equatorial => corrected,
    };
    Cell {
        lon: here.lon_deg,
        lat: here.lat_deg,
        dist: distance,
        ..cell
    }
}

/// Rotates one cell's coordinates; speeds are rotated by a central
/// difference over a short step, so the obliquity's own rate is neglected
/// (it is under 0.5 arcsecond per year).
fn rotate_cell(cell: Cell, to: Coordinates, eps_deg: f64, speeds: bool) -> Cell {
    let rotate = |p: Spherical| match to {
        Coordinates::Ecliptic => sky::equatorial_to_ecliptic(p, eps_deg),
        Coordinates::Equatorial => sky::ecliptic_to_equatorial(p, eps_deg),
    };
    let here = rotate(Spherical {
        lon_deg: cell.lon,
        lat_deg: cell.lat,
    });
    let (lon_speed, lat_speed) = if speeds {
        let h = 1e-3;
        let ahead = rotate(Spherical {
            lon_deg: cell.lon + cell.lon_speed * h,
            lat_deg: cell.lat + cell.lat_speed * h,
        });
        let behind = rotate(Spherical {
            lon_deg: cell.lon - cell.lon_speed * h,
            lat_deg: cell.lat - cell.lat_speed * h,
        });
        (
            difference_deg(ahead.lon_deg, behind.lon_deg) / (2.0 * h),
            (ahead.lat_deg - behind.lat_deg) / (2.0 * h),
        )
    } else {
        (0.0, 0.0)
    };
    Cell {
        lon: here.lon_deg,
        lat: here.lat_deg,
        lon_speed,
        lat_speed,
        ..cell
    }
}

fn push_once(steps: &mut Vec<Step>, step: Step) {
    if !steps.contains(&step) {
        steps.push(step);
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(clippy::panic, clippy::unwrap_used, reason = "tests fail by panicking")]

    use teistro_core::catalogue::Ayanamsha;
    use teistro_port_ephemeris::{Equinox, Frame, TestProvider};

    use super::*;

    fn completion(policy: OverridePolicy) -> Completion<'static, TestProvider> {
        static PROVIDER: TestProvider = TestProvider;
        Completion::new(&PROVIDER, policy, DeltaTModel::TableThenModel)
    }

    /// UT1 instants carried to TT under the default model: what a
    /// provider without the Delta T override is asked at.
    fn tt(jds: &[f64]) -> Vec<f64> {
        jds.iter()
            .map(|jd| {
                tt_of(JulianDay::literal(*jd), DeltaTModel::TableThenModel)
                    .unwrap()
                    .0
                    .get()
            })
            .collect()
    }

    /// The test provider's answer to `request` asked as the completion
    /// asks it: in TT, the SDK carrying the instants.
    fn at_tt(request: &PositionRequest<'_>) -> PositionColumns {
        let tt = tt(request.jds);
        TestProvider
            .positions(&PositionRequest {
                jds: &tt,
                scale: TimeScale::Tt,
                ..*request
            })
            .unwrap()
    }

    #[test]
    fn the_settings_read_back_and_each_error_names_its_step() {
        let completion = completion(OverridePolicy::SdkOnly)
            .with_precession(PrecessionModel::Iau2006)
            .with_ayanamsha_basis(Basis::Mean);
        assert_eq!(completion.precession(), PrecessionModel::Iau2006);
        assert_eq!(completion.ayanamsha_basis(), Basis::Mean);
        let longitudes = format!("{:?}", completion.longitudes(Frame::CANONICAL));
        assert!(
            longitudes.starts_with("FrameLongitudes { provider: \"test-provider"),
            "{longitudes}"
        );
        assert!(longitudes.ends_with("observer: None }"), "{longitudes}");

        let sdk = CompletionError::from(Error::internal("no model answers"));
        assert_eq!(sdk.to_string(), "internal error: no model answers");
        assert_eq!(
            CompletionError::Unsupported { step: "rotate" }.to_string(),
            "completion step `rotate` is not implemented"
        );
        assert_eq!(
            CompletionError::PolicyRefused {
                step: "crossings",
                policy: OverridePolicy::NativeOnly,
            }
            .to_string(),
            "the NATIVE_ONLY override policy refuses the available implementation of `crossings`"
        );
    }

    #[test]
    fn a_matching_frame_passes_through() {
        let completion = completion(OverridePolicy::PreferNative);
        let jds = [2_460_000.5];
        let request = PositionRequest::new(&jds, TimeScale::Ut1, &[Body::Sun], Frame::CANONICAL);
        let done = completion.positions(&request).unwrap();
        assert_eq!(
            done.steps.first().map(|s| s.implementation),
            Some(Implementation::PassThrough)
        );
        // The provider owns no Delta T, so the SDK carried UT1 to TT.
        assert_eq!(
            done.step_keys(),
            vec!["positions:PASS_THROUGH", "delta-t:SDK"]
        );
        assert!(completion.describe().starts_with("test-provider"));
        assert_eq!(completion.policy(), OverridePolicy::PreferNative);
        assert_eq!(completion.capabilities().bodies.len(), 11);
    }

    #[test]
    fn rotation_to_equatorial_and_back_is_the_identity() {
        let completion = completion(OverridePolicy::SdkOnly);
        let jds = [2_460_000.5, 2_451_545.0];
        let bodies = [Body::Sun, Body::Moon, Body::Mars];
        let canonical = PositionRequest::new(&jds, TimeScale::Ut1, &bodies, Frame::CANONICAL);
        let equatorial =
            canonical.in_frame(Frame::CANONICAL.with_coordinates(Coordinates::Equatorial));
        let native = at_tt(&canonical);
        let done = completion.positions(&equatorial).unwrap();
        assert!(
            done.steps
                .iter()
                .any(|s| s.name == "rotate-ecliptic-to-equatorial")
        );
        assert!(
            done.steps
                .iter()
                .any(|s| s.name == "obliquity" && s.implementation == Implementation::Sdk)
        );
        assert!(done.steps.iter().any(|s| s.name == "delta-t"));
        for (index, cell) in done.columns.cells().enumerate() {
            let jd = jds.get(index / bodies.len()).copied().unwrap();
            let (tt, _) =
                tt_of(JulianDay::try_new(jd).unwrap(), DeltaTModel::TableThenModel).unwrap();
            let eps = sky::obliquity(tt).true_deg;
            let back = sky::equatorial_to_ecliptic(
                Spherical {
                    lon_deg: cell.lon,
                    lat_deg: cell.lat,
                },
                eps,
            );
            let original = native.cell(index).unwrap();
            assert!(difference_deg(back.lon_deg, original.lon).abs() < 1e-10);
            assert!((back.lat_deg - original.lat).abs() < 1e-10);
        }
        // The apparent position of the rise and set solver reads the same cells.
        let apparent = completion
            .apparent(Body::Sun, JulianDay::literal(2_460_000.5))
            .unwrap();
        assert!((apparent.ra_deg - done.columns.at(0, 0).unwrap().lon).abs() < 1e-12);
        assert!((apparent.distance_au - 1.0).abs() < 1e-12);
    }

    /// How a provider that declares the Delta T override answers it.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Bulletin {
        /// The model asked, as the SDK reckons it, three seconds on.
        Answers,
        /// `Unsupported`: it lacks the model.
        Refuses,
        /// Another failure, at this instant only.
        Fails,
        /// A value that is not one.
        NotANumber,
    }

    /// The test sky, declaring Delta T and counting how often it is asked.
    #[derive(Debug)]
    struct Owner {
        bulletin: Bulletin,
        asked: std::sync::atomic::AtomicUsize,
    }

    impl Owner {
        fn new(bulletin: Bulletin) -> Owner {
            Owner {
                bulletin,
                asked: std::sync::atomic::AtomicUsize::new(0),
            }
        }

        fn asked(&self) -> usize {
            self.asked.load(std::sync::atomic::Ordering::Relaxed)
        }
    }

    impl EphemerisProvider for Owner {
        fn capabilities(&self) -> Capabilities {
            Capabilities {
                overrides: Overrides::DELTA_T,
                ..TestProvider.capabilities()
            }
        }

        fn positions(
            &self,
            request: &PositionRequest<'_>,
        ) -> Result<PositionColumns, ProviderError> {
            TestProvider.positions(request)
        }

        fn delta_t(
            &self,
            jd_ut1: f64,
            model: DeltaTModel,
        ) -> Result<DeltaTEstimate, ProviderError> {
            self.asked
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let mut estimate = crate::delta_t::delta_t(JulianDay::<Ut1>::literal(jd_ut1), model)
                .map_err(|e| ProviderError::invalid(e.to_string()))?
                .estimate();
            match self.bulletin {
                Bulletin::Answers => estimate.seconds += 3.0,
                Bulletin::Refuses => return Err(ProviderError::unsupported("this model")),
                Bulletin::Fails => return Err(ProviderError::invalid("no bulletin for the day")),
                Bulletin::NotANumber => estimate.seconds = f64::NAN,
            }
            Ok(estimate)
        }
    }

    /// The delta-t step a grid of UT1 positions was stamped with.
    fn delta_t_step(completion: &Completion<'_, Owner>) -> Result<Implementation, CompletionError> {
        let jds = [J2000_JD, J2000_JD + 1.0];
        let done = completion.positions(&PositionRequest::new(
            &jds,
            TimeScale::Ut1,
            &[Body::Sun],
            Frame::CANONICAL,
        ))?;
        Ok(done
            .steps
            .iter()
            .find(|step| step.name == "delta-t")
            .map(|step| step.implementation)
            .unwrap())
    }

    const J2000_JD: f64 = 2_451_545.0;

    #[test]
    fn delta_t_is_the_engines_only_when_it_answers_the_model_and_the_policy_lets_it() {
        use Implementation::{Native, Sdk};
        let j2000 = JulianDay::<Ut1>::literal(J2000_JD);
        let sdk_seconds = crate::delta_t::delta_t(j2000, DeltaTModel::TableThenModel)
            .unwrap()
            .seconds;
        for (bulletin, policy, owner) in [
            (
                Bulletin::Answers,
                OverridePolicy::PreferNative,
                Some(Native),
            ),
            (Bulletin::Answers, OverridePolicy::NativeOnly, Some(Native)),
            (Bulletin::Answers, OverridePolicy::SdkOnly, Some(Sdk)),
            (Bulletin::Refuses, OverridePolicy::PreferNative, Some(Sdk)),
            (Bulletin::Refuses, OverridePolicy::NativeOnly, Some(Sdk)),
            (
                Bulletin::NotANumber,
                OverridePolicy::PreferNative,
                Some(Sdk),
            ),
            (Bulletin::Fails, OverridePolicy::PreferNative, Some(Sdk)),
            // The engine's own failure at the instant, under `native-only`,
            // is the answer's.
            (Bulletin::Fails, OverridePolicy::NativeOnly, None),
        ] {
            let provider = Owner::new(bulletin);
            let sky = Completion::new(&provider, policy, DeltaTModel::TableThenModel);
            let at = sky.delta_t_at(j2000);
            let step = delta_t_step(&sky);
            if let Some(owner) = owner {
                let (value, by) = at.unwrap();
                assert_eq!(by, owner, "{bulletin:?} {policy:?}");
                assert_eq!(step.unwrap(), owner, "{bulletin:?} {policy:?}");
                let offset = if owner == Native { 3.0 } else { 0.0 };
                assert!(
                    (value.seconds - sdk_seconds - offset).abs() < 1e-9,
                    "{bulletin:?} {policy:?}"
                );
            } else {
                assert!(
                    matches!(at, Err(CompletionError::Provider { .. })),
                    "{at:?}"
                );
                assert!(step.is_err());
            }
            if policy == OverridePolicy::SdkOnly {
                assert_eq!(provider.asked(), 0, "not asked under sdk-only");
            }
        }
        // A model it lacks is learnt once; a failure at an instant is not
        // a model it lacks, so it is asked again.
        let refusing = Owner::new(Bulletin::Refuses);
        let sky = Completion::new(
            &refusing,
            OverridePolicy::PreferNative,
            DeltaTModel::TableThenModel,
        );
        for _ in 0..3 {
            sky.delta_t_at(j2000).unwrap();
        }
        assert_eq!(refusing.asked(), 1);
        let failing = Owner::new(Bulletin::Fails);
        let sky = Completion::new(
            &failing,
            OverridePolicy::PreferNative,
            DeltaTModel::TableThenModel,
        );
        for _ in 0..3 {
            sky.delta_t_at(j2000).unwrap();
        }
        assert_eq!(failing.asked(), 3);
        // A provider that declares nothing is never asked.
        assert_eq!(
            completion(OverridePolicy::NativeOnly)
                .delta_t_at(j2000)
                .unwrap()
                .1,
            Sdk
        );
    }

    #[test]
    fn an_sdk_step_refuses_a_model_it_does_not_implement_by_name() {
        let standard = completion(OverridePolicy::SdkOnly);
        assert_eq!(standard.conventions(), Conventions::STANDARD);
        assert!(standard.sdk_models(true, true, true).is_ok());
        let under = |models: Models| completion(OverridePolicy::SdkOnly).with_models(models);
        let base = Models::STANDARD;
        for (models, refused) in [
            (
                Models {
                    nutation: Nutation::Iau2000A,
                    ..base
                },
                "nutation",
            ),
            (
                Models {
                    frame_bias: FrameBias::Iau2000,
                    ..base
                },
                "frame-bias",
            ),
            (
                Models {
                    sidereal_time: SiderealTime::Iau2006,
                    ..base
                },
                "sidereal-time",
            ),
        ] {
            let error = under(models).sdk_models(true, true, true).unwrap_err();
            assert!(
                matches!(error, CompletionError::Unsupported { step } if step == refused),
                "{error:?}"
            );
            // A step that does not sum the model is not refused by it.
            assert!(under(models).sdk_models(false, false, false).is_ok());
        }
        // Through a question: the centre step turns the station with the
        // sidereal time, so a topocentric sky under another is refused.
        let jds = [J2000_JD];
        let placed = PositionRequest::new(&jds, TimeScale::Tt, &[Body::Moon], Frame::CANONICAL)
            .from_place(kathmandu());
        let refused = under(Models {
            sidereal_time: SiderealTime::Iau2006,
            ..base
        })
        .positions(&placed);
        assert!(
            matches!(
                refused,
                Err(CompletionError::Unsupported {
                    step: "sidereal-time"
                })
            ),
            "{refused:?}"
        );
    }

    #[test]
    fn a_tt_instant_seen_from_a_place_takes_its_ut1_from_the_sdks_inversion() {
        let sky = completion(OverridePolicy::SdkOnly);
        let jds = [J2000_JD];
        let tt = PositionRequest::new(&jds, TimeScale::Tt, &[Body::Moon], Frame::CANONICAL)
            .from_place(kathmandu());
        let done = sky.positions(&tt).unwrap();
        assert!(
            done.steps
                .iter()
                .any(|step| step.name == "delta-t" && step.implementation == Implementation::Sdk)
        );
        // The same sky asked in UT1 at the instant the inversion found.
        let (ut1, _) = ut1_from_tt(
            JulianDay::<Tt>::literal(J2000_JD),
            DeltaTModel::TableThenModel,
        )
        .unwrap();
        let ut1_jds = [ut1.get()];
        let again = sky
            .positions(
                &PositionRequest::new(&ut1_jds, TimeScale::Ut1, &[Body::Moon], Frame::CANONICAL)
                    .from_place(kathmandu()),
            )
            .unwrap();
        let (a, b) = (
            done.columns.at(0, 0).unwrap(),
            again.columns.at(0, 0).unwrap(),
        );
        assert!(
            difference_deg(a.lon, b.lon).abs() * 3600.0 < 1e-3,
            "{} {}",
            a.lon,
            b.lon
        );
    }

    /// A provider that answers whatever frame it is asked for, by
    /// stamping the frame on the canonical cells. Nothing shipped does
    /// this — the two adapters answer their native frame and refuse the
    /// rest — but it is the case the `sdk-only` policy is about.
    #[derive(Debug)]
    struct Obliging;

    impl EphemerisProvider for Obliging {
        fn capabilities(&self) -> Capabilities {
            Capabilities {
                overrides: Overrides::TOPOCENTRIC,
                ..TestProvider.capabilities()
            }
        }

        fn positions(
            &self,
            request: &PositionRequest<'_>,
        ) -> Result<PositionColumns, ProviderError> {
            let mut columns = TestProvider.positions(&request.in_frame(Frame::CANONICAL))?;
            columns.frame = request.frame;
            Ok(columns)
        }
    }

    fn kathmandu() -> teistro_core::quantity::Place {
        teistro_core::quantity::Place::try_from_degrees(27.7172, 85.324, 1_400.0).unwrap()
    }

    #[test]
    fn the_centre_step_displaces_a_body_and_leaves_a_direction_alone() {
        let completion = completion(OverridePolicy::PreferNative);
        let jds = [2_460_000.5];
        let bodies = [Body::Moon, Body::MeanNode];
        let from_centre = PositionRequest::new(&jds, TimeScale::Ut1, &bodies, Frame::CANONICAL);
        let from_place = from_centre.from_place(kathmandu());
        let centre = completion.positions(&from_centre).unwrap();
        let place = completion.positions(&from_place).unwrap();
        assert!(
            place
                .steps
                .iter()
                .any(|s| s.name == "centre" && s.implementation == Implementation::Sdk),
            "{:?}",
            place.step_keys()
        );
        assert_eq!(place.columns.frame.centre, Centre::Topocentric);
        // The test provider stands every body one astronomical unit off,
        // so what moves is the solar parallax and the station's own
        // aberration together.
        let moved = difference_deg(
            place.columns.at(0, 0).unwrap().lon,
            centre.columns.at(0, 0).unwrap().lon,
        )
        .abs()
            * 3_600.0;
        assert!((0.5..30.0).contains(&moved), "the body moved {moved}″");
        assert_eq!(
            place.columns.at(0, 1),
            centre.columns.at(0, 1),
            "a direction was displaced"
        );
        // The step composes with the others: the same request in
        // equatorial coordinates and a sidereal zodiac still names it.
        let turned = from_place.in_frame(
            Frame::CANONICAL
                .with_centre(Centre::Topocentric)
                .with_zodiac(Zodiac::sidereal(Ayanamsha::Lahiri)),
        );
        let done = completion.positions(&turned).unwrap();
        assert!(done.step_keys().contains(&String::from("centre:SDK")));
        assert!(done.step_keys().contains(&String::from("zodiac-shift:SDK")));
    }

    #[test]
    fn the_centre_step_refuses_what_it_cannot_do_and_says_which() {
        let completion = completion(OverridePolicy::PreferNative);
        let jds = [2_460_000.5];
        let bodies = [Body::Sun];
        let placeless = PositionRequest::new(
            &jds,
            TimeScale::Ut1,
            &bodies,
            Frame::CANONICAL.with_centre(Centre::Topocentric),
        );
        let refusal = completion.positions(&placeless).unwrap_err();
        let error: Error = refusal.into();
        assert_eq!(error.field(), Some("observer"));
        assert!(error.to_string().contains("observer stands"));
        // The barycentre is refused by the same name; the Sun's centre is
        // taken from geometric places alone (SR-111).
        let elsewhere = placeless.in_frame(Frame::CANONICAL.with_centre(Centre::Barycentric));
        assert_eq!(
            completion.positions(&elsewhere).err(),
            Some(CompletionError::Unsupported { step: "centre" })
        );
        let apparent = placeless.in_frame(Frame::CANONICAL.with_centre(Centre::Heliocentric));
        assert_eq!(
            completion.positions(&apparent).err(),
            Some(CompletionError::Unsupported {
                step: "heliocentric corrections"
            })
        );
        // `native-only` refuses the SDK's own routine, which is the only
        // one left once the provider has said no.
        let native_only = self::completion(OverridePolicy::NativeOnly);
        let placed = PositionRequest::new(&jds, TimeScale::Ut1, &bodies, Frame::CANONICAL)
            .from_place(kathmandu());
        assert!(matches!(
            native_only.positions(&placed).unwrap_err(),
            CompletionError::PolicyRefused { step: "centre", .. }
        ));
    }

    #[test]
    fn sdk_only_does_not_let_a_provider_answer_a_frame_it_declares() {
        static OBLIGING: Obliging = Obliging;
        let jds = [2_460_000.5];
        let bodies = [Body::Moon];
        let placed = PositionRequest::new(&jds, TimeScale::Ut1, &bodies, Frame::CANONICAL)
            .from_place(kathmandu());
        // Under `prefer-native` the provider answers and nothing is
        // completed; under `sdk-only` it is not even asked.
        let native = Completion::new(
            &OBLIGING,
            OverridePolicy::PreferNative,
            DeltaTModel::TableThenModel,
        );
        let done = native.positions(&placed).unwrap();
        assert_eq!(done.step_keys(), vec!["positions:NATIVE", "delta-t:SDK"]);
        let sdk = Completion::new(
            &OBLIGING,
            OverridePolicy::SdkOnly,
            DeltaTModel::TableThenModel,
        );
        let done = sdk.positions(&placed).unwrap();
        assert!(done.step_keys().contains(&String::from("centre:SDK")));
        // A frame that needs nothing still passes through under either.
        let plain = PositionRequest::new(&jds, TimeScale::Ut1, &bodies, Frame::CANONICAL);
        assert_eq!(
            sdk.positions(&plain).unwrap().step_keys(),
            vec!["positions:PASS_THROUGH", "delta-t:SDK"]
        );
    }

    /// A provider whose native frame is J2000, which is what an analytic
    /// theory is stated in. Until the built-in ephemeris existed, every
    /// provider of this port answered of-date natively and the equinox
    /// step had nothing to exercise it.
    #[derive(Debug)]
    struct AtJ2000;

    impl EphemerisProvider for AtJ2000 {
        fn capabilities(&self) -> Capabilities {
            Capabilities {
                native_frame: Frame {
                    equinox: Equinox::J2000,
                    ..Frame::CANONICAL
                },
                ..TestProvider.capabilities()
            }
        }

        fn positions(
            &self,
            request: &PositionRequest<'_>,
        ) -> Result<PositionColumns, ProviderError> {
            let frame = self.capabilities().native_frame;
            if request.frame != frame {
                return Err(ProviderError::unsupported("only its own frame"));
            }
            let mut columns = PositionColumns::new(request.jds.len(), request.bodies.len(), frame);
            // One body, fixed on the sky, so what moves is the equinox.
            for jd_index in 0..request.jds.len() {
                for body_index in 0..request.bodies.len() {
                    columns.set_at(
                        jd_index,
                        body_index,
                        Cell {
                            lon: 100.0,
                            lat: 2.0,
                            dist: 1.0,
                            lon_speed: 0.0,
                            lat_speed: 0.0,
                            dist_speed: 0.0,
                            status: teistro_port_ephemeris::CellStatus::Ok,
                            source: teistro_port_ephemeris::Source::UNKNOWN,
                        },
                    );
                }
            }
            Ok(columns)
        }
    }

    /// The equinox step carries a J2000 frame to the equinox of date.
    ///
    /// A fixed direction's ecliptic longitude grows with general
    /// precession, about 50.29 arcseconds a year, so a century is 1.396
    /// degrees.
    ///
    /// The latitude moves too, and by a specific amount rather than
    /// nothing: the frame asked for is the mean ecliptic **of date**, and
    /// the ecliptic plane itself turns by about 47 arcseconds a century
    /// under the planets. A test that demanded an unmoving latitude
    /// would be demanding a rotation about a fixed ecliptic pole, which
    /// is not what precession is — and would have failed against correct
    /// code, which is how this bound came to be written from the physics
    /// instead of from an expectation.
    #[test]
    fn the_equinox_step_precesses_a_j2000_frame_to_date() {
        static PROVIDER: AtJ2000 = AtJ2000;
        let completion = Completion::new(
            &PROVIDER,
            OverridePolicy::PreferNative,
            DeltaTModel::TableThenModel,
        );
        // J2000 itself, and a century after it.
        let jds = [2_451_545.0, 2_488_070.0];
        let request = PositionRequest::new(&jds, TimeScale::Tt, &[Body::Sun], Frame::CANONICAL);
        let done = completion.positions(&request).unwrap();
        assert!(
            done.step_keys().iter().any(|key| key == "equinox:SDK"),
            "the step must say who did it: {:?}",
            done.step_keys()
        );

        let at_epoch = done.columns.at(0, 0).unwrap();
        assert!(
            (at_epoch.lon - 100.0).abs() < 1e-6,
            "at J2000 the two equinoxes are the same, so nothing moves: {}",
            at_epoch.lon
        );
        assert!((at_epoch.lat - 2.0).abs() < 1e-6);

        let after = done.columns.at(1, 0).unwrap();
        let moved = after.lon - at_epoch.lon;
        assert!(
            (moved - 1.3964).abs() < 0.002,
            "a century of general precession is about 1.3964 degrees, not {moved}"
        );
        let latitude_arcsec = (after.lat - 2.0).abs() * 3_600.0;
        assert!(
            (5.0..60.0).contains(&latitude_arcsec),
            "the moving ecliptic should shift the latitude by tens of arcseconds \
             in a century, not {latitude_arcsec}"
        );
    }

    /// Columns of the true equinox of date are refused J2000, by name:
    /// the precession alone would leave the nutation in them.
    #[test]
    fn the_true_equinox_of_date_to_j2000_is_refused() {
        let completion = completion(OverridePolicy::PreferNative);
        let jds = [2_460_000.5];
        let request = PositionRequest::new(
            &jds,
            TimeScale::Ut1,
            &[Body::Sun],
            Frame {
                equinox: Equinox::J2000,
                ..Frame::CANONICAL
            },
        );
        assert_eq!(
            completion.positions(&request).err(),
            Some(CompletionError::Unsupported { step: "equinox" })
        );
    }

    /// A geometric provider with the Sun at 0° and one astronomical unit,
    /// Mars at 90° and two, both on the ecliptic.
    #[derive(Debug)]
    struct Geometric;

    impl EphemerisProvider for Geometric {
        fn capabilities(&self) -> Capabilities {
            Capabilities {
                native_frame: Frame {
                    corrections: Corrections::GEOMETRIC,
                    ..Frame::CANONICAL
                },
                ..TestProvider.capabilities()
            }
        }

        fn positions(
            &self,
            request: &PositionRequest<'_>,
        ) -> Result<PositionColumns, ProviderError> {
            let frame = self.capabilities().native_frame;
            if request.frame != frame {
                return Err(ProviderError::unsupported("only its own frame"));
            }
            let mut columns = PositionColumns::new(request.jds.len(), request.bodies.len(), frame);
            for jd_index in 0..request.jds.len() {
                for (body_index, body) in request.bodies.iter().enumerate() {
                    let (lon, dist, lon_speed) = match body {
                        Body::Sun => (0.0, 1.0, 1.0),
                        _ => (90.0, 2.0, 0.5),
                    };
                    columns.set_at(
                        jd_index,
                        body_index,
                        Cell {
                            lon,
                            dist,
                            lon_speed,
                            status: CellStatus::Ok,
                            ..Cell::EMPTY
                        },
                    );
                }
            }
            Ok(columns)
        }
    }

    /// SR-111: a heliocentric place is the geocentric one less the
    /// geocentric Sun; the Sun and the lunar points have none.
    #[test]
    fn a_heliocentric_place_is_the_geocentric_one_less_the_sun() {
        static PROVIDER: Geometric = Geometric;
        let completion = Completion::new(
            &PROVIDER,
            OverridePolicy::PreferNative,
            DeltaTModel::TableThenModel,
        );
        let jds = [2_460_000.5];
        let frame = Frame {
            centre: Centre::Heliocentric,
            ..PROVIDER.capabilities().native_frame
        };
        let request = PositionRequest::new(
            &jds,
            TimeScale::Tt,
            &[Body::Mars, Body::Sun, Body::MeanNode],
            frame,
        );
        let done = completion.positions(&request).unwrap();
        assert!(done.step_keys().iter().any(|key| key == "centre:SDK"));
        let mars = done.columns.at(0, 0).unwrap();
        // From (1, 0, 0) to (0, 2, 0).
        assert!((mars.dist - 5f64.sqrt()).abs() < 1e-12, "{}", mars.dist);
        assert!(
            (mars.lon - (180.0 - 2f64.atan().to_degrees())).abs() < 1e-9,
            "{}",
            mars.lon
        );
        for refused in [1, 2] {
            assert_eq!(
                done.columns.at(0, refused).unwrap().status,
                CellStatus::UnsupportedBody
            );
        }
        // `native-only` refuses the SDK's step.
        let native_only = Completion::new(
            &PROVIDER,
            OverridePolicy::NativeOnly,
            DeltaTModel::TableThenModel,
        );
        assert!(matches!(
            native_only.positions(&request),
            Err(CompletionError::PolicyRefused { step: "centre", .. })
        ));
    }

    /// A provider answering on the mean equinox of date, light time and
    /// all but the nutation, with one body fixed on that equinox's sky.
    #[derive(Debug)]
    struct AtMeanOfDate;

    impl EphemerisProvider for AtMeanOfDate {
        fn capabilities(&self) -> Capabilities {
            Capabilities {
                native_frame: Frame {
                    corrections: Corrections {
                        nutation: false,
                        ..Corrections::APPARENT
                    },
                    ..Frame::CANONICAL
                },
                ..TestProvider.capabilities()
            }
        }

        fn positions(
            &self,
            request: &PositionRequest<'_>,
        ) -> Result<PositionColumns, ProviderError> {
            let frame = self.capabilities().native_frame;
            if request.frame != frame {
                return Err(ProviderError::unsupported("only its own frame"));
            }
            AtJ2000
                .positions(&request.in_frame(AtJ2000.capabilities().native_frame))
                .map(|mut columns| {
                    columns.frame = frame;
                    columns
                })
        }
    }

    /// SR-111: the mean equinox of date carried back to J2000. A direction
    /// fixed on the sky of a century after J2000 stands 1.396° less on
    /// J2000's, the general precession's century, and at J2000 itself
    /// nothing moves.
    #[test]
    fn the_mean_equinox_of_date_is_carried_back_to_j2000() {
        static PROVIDER: AtMeanOfDate = AtMeanOfDate;
        let completion = Completion::new(
            &PROVIDER,
            OverridePolicy::PreferNative,
            DeltaTModel::TableThenModel,
        );
        let jds = [2_451_545.0, 2_488_070.0];
        let frame = Frame {
            equinox: Equinox::J2000,
            ..PROVIDER.capabilities().native_frame
        };
        let request = PositionRequest::new(&jds, TimeScale::Tt, &[Body::Sun], frame);
        let done = completion.positions(&request).unwrap();
        assert!(done.step_keys().iter().any(|key| key == "equinox:SDK"));
        let at = |jd_index| done.columns.at(jd_index, 0).unwrap();
        assert!((at(0).lon - 100.0).abs() < 1e-6, "{}", at(0).lon);
        let moved = 100.0 - at(1).lon;
        assert!((1.39..1.40).contains(&moved), "{moved}");
    }

    /// The two directions of the equinox step undo each other.
    #[test]
    fn the_equinox_step_and_its_inverse_undo_each_other() {
        let model = PrecessionModel::Iau2006;
        let cell = Cell {
            lon: 123.4,
            lat: -3.2,
            dist: 1.7,
            lon_speed: 0.5,
            lat_speed: 0.01,
            dist_speed: 0.0,
            status: teistro_port_ephemeris::CellStatus::Ok,
            source: teistro_port_ephemeris::Source::UNKNOWN,
        };
        let tt = JulianDay::<Tt>::literal(2_470_000.0);
        let epoch = Turn::at_j2000(model);
        for coordinates in [Coordinates::Ecliptic, Coordinates::Equatorial] {
            let to_date = Carrier::new((model, Precessing::ToDate), epoch, tt, coordinates, true);
            let there = precess_cell(cell, &to_date);
            let to_j2000 = Carrier::new((model, Precessing::ToJ2000), epoch, tt, coordinates, true);
            let back = precess_cell(there, &to_j2000);
            assert!(
                (back.lon - cell.lon).abs() < 1e-9,
                "{coordinates:?} {}",
                back.lon
            );
            assert!(
                (back.lat - cell.lat).abs() < 1e-9,
                "{coordinates:?} {}",
                back.lat
            );
            assert!(
                (back.lon_speed - cell.lon_speed).abs() < 1e-6,
                "{}",
                back.lon_speed
            );
        }
    }

    #[test]
    fn unsupported_differences_and_refusals_are_named() {
        let completion = completion(OverridePolicy::PreferNative);
        let jds = [2_460_000.5];
        let request = PositionRequest::new(
            &jds,
            TimeScale::Ut1,
            &[Body::Sun],
            Frame {
                equinox: Equinox::J2000,
                ..Frame::CANONICAL
            },
        );
        assert_eq!(
            completion.positions(&request).err(),
            Some(CompletionError::Unsupported { step: "equinox" })
        );
        // A sidereal request over a provider without the ayanamsha override
        // is completed by the SDK's own catalogue: the longitude moves by
        // Lahiri's value at the instant and the step says who did it.
        let sidereal =
            request.in_frame(Frame::CANONICAL.with_zodiac(Zodiac::sidereal(Ayanamsha::Lahiri)));
        let done = completion.positions(&sidereal).unwrap();
        let tropical = completion
            .positions(&request.in_frame(Frame::CANONICAL))
            .unwrap();
        let shift = teistro_core::angle::difference_deg(
            tropical.columns.at(0, 0).unwrap().lon,
            done.columns.at(0, 0).unwrap().lon,
        );
        assert!((shift - 24.2).abs() < 0.05, "{shift}");
        assert!(
            done.steps
                .iter()
                .any(|step| step.name == "ayanamsha" && step.implementation == Implementation::Sdk)
        );
        // A star-anchored ayanamsha reads the star table: Spica held at 180°.
        let anchored =
            request.in_frame(Frame::CANONICAL.with_zodiac(Zodiac::sidereal(Ayanamsha::TrueChitra)));
        let chitra = completion.positions(&anchored).unwrap();
        let chitra_shift = difference_deg(
            tropical.columns.at(0, 0).unwrap().lon,
            chitra.columns.at(0, 0).unwrap().lon,
        );
        assert!((chitra_shift - 24.2).abs() < 0.1, "{chitra_shift}");
        let native_only = self::completion(OverridePolicy::NativeOnly);
        let equatorial =
            request.in_frame(Frame::CANONICAL.with_coordinates(Coordinates::Equatorial));
        let error = native_only.positions(&equatorial).unwrap_err();
        assert!(matches!(
            error,
            CompletionError::PolicyRefused {
                step: "obliquity",
                ..
            }
        ));
        assert!(error.to_string().contains("NATIVE_ONLY"));
        let sdk: Error = error.into();
        assert_eq!(sdk.field(), Some("provider.overrides"));
        let sdk: Error = CompletionError::Unsupported { step: "equinox" }.into();
        assert_eq!(sdk.status, teistro_core::error::Status::Unsupported);
        let outside = [TestProvider::JD_RANGE.0 - 10.0];
        let out = PositionRequest::new(&outside, TimeScale::Ut1, &[Body::Sun], Frame::CANONICAL);
        let apparent = completion.apparent(Body::Sun, JulianDay::literal(outside[0]));
        assert!(apparent.is_err() && completion.positions(&out).is_ok());
    }

    /// A modern provider declaring Lahiri: a round 24° on the mean basis
    /// and its own nutation, a round 10″, added on the true one, so a test
    /// can tell both from the catalogue's; `mean_only` answers the mean
    /// basis alone and says `UNSUPPORTED` for the true one.
    #[derive(Debug)]
    struct NativeLahiri {
        mean_only: bool,
    }

    /// The provider's own nutation in longitude, in degrees.
    const PROVIDER_NUTATION_DEG: f64 = 10.0 / 3600.0;

    impl EphemerisProvider for NativeLahiri {
        fn capabilities(&self) -> Capabilities {
            Capabilities {
                overrides: Overrides::AYANAMSHA,
                ayanamshas: vec![Ayanamsha::Lahiri],
                ..TestProvider.capabilities()
            }
        }

        fn positions(
            &self,
            request: &PositionRequest<'_>,
        ) -> Result<PositionColumns, ProviderError> {
            TestProvider.positions(request)
        }

        fn ayanamsha_deg(
            &self,
            _jd: f64,
            _scale: TimeScale,
            _ayanamsha: Ayanamsha,
            basis: Basis,
            _conventions: Conventions,
        ) -> Result<f64, ProviderError> {
            match (basis, self.mean_only) {
                (Basis::Mean, _) => Ok(24.0),
                (Basis::True, false) => Ok(24.0 + PROVIDER_NUTATION_DEG),
                (Basis::True, true) => Err(ProviderError::unsupported("the true basis")),
                (_, _) => Err(ProviderError::unsupported("ayanamsha basis")),
            }
        }
    }

    /// The basis holds on every path (SR-100, C1750): the port asks the
    /// basis, so a provider answers it from its own nutation under
    /// `prefer-native` and `native-only` alike; `sdk-only` takes the
    /// catalogue's on either basis; a provider that declines the true
    /// basis gives way to the catalogue under `prefer-native` and refuses
    /// the step under `native-only`, never answering on another basis.
    /// Until SR-100 the port asked the mean value alone and the true basis
    /// set the provider aside.
    #[test]
    fn the_ayanamsha_basis_holds_on_every_path() {
        static BOTH: NativeLahiri = NativeLahiri { mean_only: false };
        static MEAN_ONLY: NativeLahiri = NativeLahiri { mean_only: true };
        let jds = [2_460_000.5];
        let bodies = [Body::Sun];
        let sidereal = PositionRequest::new(
            &jds,
            TimeScale::Ut1,
            &bodies,
            Frame::CANONICAL.with_zodiac(Zodiac::sidereal(Ayanamsha::Lahiri)),
        );
        let on = |provider: &'static NativeLahiri, policy, basis| {
            Completion::new(provider, policy, DeltaTModel::TableThenModel)
                .with_ayanamsha_basis(basis)
                .positions(&sidereal)
        };
        let tropical = at_tt(&sidereal.in_frame(Frame::CANONICAL));
        let shift = |done: &Completed| {
            difference_deg(
                tropical.at(0, 0).unwrap().lon,
                done.columns.at(0, 0).unwrap().lon,
            )
        };
        let has = |done: &Completed, key: &str| done.step_keys().contains(&String::from(key));
        // The catalogue's two values part by the SDK's nutation in longitude.
        let sdk_mean = on(&BOTH, OverridePolicy::SdkOnly, Basis::Mean).unwrap();
        let sdk_true = on(&BOTH, OverridePolicy::SdkOnly, Basis::True).unwrap();
        assert!(has(&sdk_mean, "ayanamsha:SDK") && has(&sdk_true, "ayanamsha:SDK"));
        let sdk_nutation = shift(&sdk_true) - shift(&sdk_mean);
        assert!(
            (5.0..18.0).contains(&(sdk_nutation.abs() * 3600.0)),
            "{sdk_nutation}"
        );
        for policy in [OverridePolicy::PreferNative, OverridePolicy::NativeOnly] {
            let mean = on(&BOTH, policy, Basis::Mean).unwrap();
            assert!(has(&mean, "ayanamsha:NATIVE"), "{policy:?}");
            assert!((shift(&mean) - 24.0).abs() < 1e-12, "{policy:?}");
            let nutated = on(&BOTH, policy, Basis::True).unwrap();
            assert!(has(&nutated, "ayanamsha:NATIVE"), "{policy:?}");
            assert!(
                (shift(&nutated) - 24.0 - PROVIDER_NUTATION_DEG).abs() < 1e-12,
                "{policy:?}"
            );
        }
        // Declined: the catalogue's true value under `prefer-native`...
        let declined = on(&MEAN_ONLY, OverridePolicy::PreferNative, Basis::True).unwrap();
        assert!(
            has(&declined, "ayanamsha:SDK"),
            "{:?}",
            declined.step_keys()
        );
        assert!((shift(&declined) - shift(&sdk_true)).abs() < 1e-12);
        // ... and the step refused by name under `native-only`.
        assert!(matches!(
            on(&MEAN_ONLY, OverridePolicy::NativeOnly, Basis::True).unwrap_err(),
            CompletionError::PolicyRefused {
                step: "ayanamsha",
                ..
            }
        ));
    }

    /// A modern engine that answers a sidereal frame whole on its own
    /// basis, the mean one, as the Teimeris adapter does (it sets the
    /// ayanamsha mode and the sidereal flag), and answers the ayanamsha
    /// itself on the basis asked. Its values are the catalogue's, so only
    /// the path can part them.
    struct WholeSidereal;

    impl WholeSidereal {
        fn lahiri(jd_ut1: f64, basis: Basis) -> f64 {
            let (tt, _) = crate::scale::tt_of(
                JulianDay::<Ut1>::literal(jd_ut1),
                DeltaTModel::TableThenModel,
            )
            .unwrap();
            ayanamsha::value_deg(
                &Ayanamsha::Lahiri.into(),
                tt,
                basis,
                PrecessionModel::default(),
                DeltaTModel::TableThenModel,
            )
            .unwrap()
        }
    }

    impl EphemerisProvider for WholeSidereal {
        fn capabilities(&self) -> Capabilities {
            Capabilities {
                overrides: Overrides::AYANAMSHA,
                ayanamshas: vec![Ayanamsha::Lahiri],
                ..TestProvider.capabilities()
            }
        }

        fn positions(
            &self,
            request: &PositionRequest<'_>,
        ) -> Result<PositionColumns, ProviderError> {
            let Zodiac::Sidereal { .. } = request.frame.zodiac else {
                return TestProvider.positions(request);
            };
            let mut columns = TestProvider.positions(&request.in_frame(Frame {
                zodiac: Zodiac::Tropical,
                ..request.frame
            }))?;
            for (jd_index, jd) in request.jds.iter().enumerate() {
                let mean = WholeSidereal::lahiri(*jd, Basis::Mean);
                for body_index in 0..columns.body_count {
                    if let Some(cell) = columns.at(jd_index, body_index) {
                        let lon = normalise_deg(cell.lon - mean);
                        columns.set_at(jd_index, body_index, Cell { lon, ..cell });
                    }
                }
            }
            columns.frame = request.frame;
            Ok(columns)
        }

        fn ayanamsha_deg(
            &self,
            jd: f64,
            _scale: TimeScale,
            _ayanamsha: Ayanamsha,
            basis: Basis,
            _conventions: Conventions,
        ) -> Result<f64, ProviderError> {
            Ok(WholeSidereal::lahiri(jd, basis))
        }
    }

    /// The boundary audit's rank 1 (A1, B2, A6): a sidereal frame names
    /// no basis, so an engine asked for it whole answered on its own
    /// mean one under `prefer-native`, and a true-basis profile's every
    /// sidereal longitude kept the nutation. The longitude is now the
    /// tropical one less the true ayanamsha, to 1e-6 degrees, on either
    /// basis asked; on main the true basis missed by the nutation.
    #[test]
    fn a_sidereal_frame_answered_whole_keeps_the_basis_asked() {
        static ENGINE: WholeSidereal = WholeSidereal;
        let jds = [2_415_020.5, 2_451_545.0, 2_460_000.5, 2_488_069.5];
        let bodies = [Body::Sun, Body::Moon];
        let sidereal = PositionRequest::new(
            &jds,
            TimeScale::Ut1,
            &bodies,
            Frame::CANONICAL.with_zodiac(Zodiac::sidereal(Ayanamsha::Lahiri)),
        );
        let tropical = at_tt(&sidereal.in_frame(Frame::CANONICAL));
        for basis in [Basis::True, Basis::Mean] {
            let done = Completion::new(
                &ENGINE,
                OverridePolicy::PreferNative,
                DeltaTModel::TableThenModel,
            )
            .with_ayanamsha_basis(basis)
            .positions(&sidereal)
            .unwrap();
            assert!(done.step_keys().contains(&String::from("ayanamsha:NATIVE")));
            assert_eq!(done.columns.frame, sidereal.frame);
            for (jd_index, jd) in jds.iter().enumerate() {
                for body_index in 0..bodies.len() {
                    let expected = normalise_deg(
                        tropical.at(jd_index, body_index).unwrap().lon
                            - WholeSidereal::lahiri(*jd, Basis::True),
                    );
                    let expected = if basis == Basis::True {
                        expected
                    } else {
                        normalise_deg(
                            tropical.at(jd_index, body_index).unwrap().lon
                                - WholeSidereal::lahiri(*jd, Basis::Mean),
                        )
                    };
                    let got = done.columns.at(jd_index, body_index).unwrap().lon;
                    assert!(
                        difference_deg(got, expected).abs() < 1e-6,
                        "{basis:?} at {jd}: {got} against {expected}"
                    );
                }
            }
        }
    }

    /// The rate's rotation and the position's must be the same rotation.
    /// They are written in different terms — the position goes through
    /// the spherical formulae, the rate through a matrix — so nothing
    /// but a measurement says the matrix turns the same way. A sign
    /// wrong here is a light-time step taken sideways.
    #[test]
    fn the_rate_takes_the_same_rotation_as_the_position() {
        for lon in [0.0, 47.5, 180.0, 300.25] {
            for lat in [-60.0, -5.0, 0.0, 5.0, 60.0] {
                let spherical = Spherical {
                    lon_deg: lon,
                    lat_deg: lat,
                };
                let by_formula =
                    to_vector(sky::ecliptic_to_equatorial(spherical, MEAN_OBLIQUITY_DEG));
                let by_matrix = iau::vector::rxp(
                    &ecliptic_to_equatorial_matrix(MEAN_OBLIQUITY_DEG),
                    &to_vector(spherical),
                );
                for (axis, (formula, matrix)) in by_formula.iter().zip(by_matrix.iter()).enumerate()
                {
                    let apart = (formula - matrix).abs();
                    assert!(
                        apart < 1e-12,
                        "axis {axis} at {lon},{lat} differs by {apart}"
                    );
                }
            }
        }
    }

    /// The obliquity at J2000, near enough for a rotation test.
    const MEAN_OBLIQUITY_DEG: f64 = 23.439_291_1;

    /// A node and an apogee are *directions*: they have a longitude and
    /// nothing else, and their distance is exactly zero. Every correction
    /// that needs a distance must leave them alone rather than multiply
    /// by it.
    ///
    /// This is a measured regression. Stepping a direction back along its
    /// light time was written as a scale by the distance followed by a
    /// renormalisation, which sends a direction cell to the zero vector
    /// and its longitude to whatever `atan2(0, 0)` happens to be. Both
    /// nodes then read the same value, and against the baseline engine
    /// they were out by up to ninety degrees — a whole quadrant, from
    /// arithmetic that is invisible on every body that has a distance.
    #[test]
    fn a_direction_keeps_its_direction_through_the_corrections() {
        let earth = sky::earth_at(JulianDay::<Tt>::literal(2_451_545.0));
        let obliquities = (MEAN_OBLIQUITY_DEG, MEAN_OBLIQUITY_DEG);
        for body in [Body::MeanNode, Body::TrueNode, Body::MeanApogee] {
            assert!(!body.is_placed(), "{body:?} is a direction and must say so");
            for lon in [0.0, 125.044_55, 250.5, 359.9] {
                let cell = Cell {
                    lon,
                    lat: 0.0,
                    dist: 0.0,
                    lon_speed: -0.053,
                    lat_speed: 0.0,
                    dist_speed: 0.0,
                    status: teistro_port_ephemeris::CellStatus::Ok,
                    ..Cell::EMPTY
                };
                let done = correct_cell(
                    cell,
                    body,
                    Corrections::APPARENT,
                    &earth,
                    obliquities,
                    0.0,
                    Coordinates::Ecliptic,
                );
                let moved = difference_deg(cell.lon, done.lon).abs();
                assert!(
                    moved < 1e-9,
                    "{body:?} at {lon} moved {moved} degrees; a direction \
                     takes no light time, no deflection and no aberration"
                );
            }
        }
    }
}
