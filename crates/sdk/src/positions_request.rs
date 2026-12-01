//! Positions over a grid of instants and bodies in any frame, as a
//! binding asks them (SR-111 step 4, `03-design/frame-knobs.md` §4): the
//! JSON twin of `ts_positions`, so the MCP and every binding reach each
//! centre, equinox, coordinate system, zodiac and set of corrections the
//! completion answers in.

use serde::{Deserialize, Serialize};
use teistro_astro::completion::Completed;
use teistro_core::envelope::Envelope;
use teistro_core::error::Error;
use teistro_core::quantity::Place;
use teistro_port_ephemeris::{
    Body, Centre, Coordinates, Corrections, Equinox, Frame, PositionRequest, TimeScale, Zodiac,
};

use crate::area::FrameArea;
use crate::asked::place_of;

/// The record's name where a binding sends it, which a refusal is named
/// under.
const POSITIONS: &str = "positions";

/// The most instants one request asks for: a year's days eleven times
/// over, the size of the almanac's own grids.
pub const MOST_POSITION_INSTANTS: usize = 4_096;

/// Instants, bodies and a frame, as a binding asks positions.
///
/// ```
/// use teistro::{Coordinates, FramePositionsRequest, TimeScale};
///
/// let asked = FramePositionsRequest::from_json(
///     r#"{"instants": [2451545.0], "scale": "TT", "bodies": ["SUN", "MOON"], "frame": {"coordinates": "EQUATORIAL"}}"#,
/// )?;
/// assert_eq!((asked.scale, asked.bodies.len()), (TimeScale::Tt, 2));
/// assert_eq!(asked.frame.coordinates, Some(Coordinates::Equatorial));
/// let twice = FramePositionsRequest::from_json(r#"{"instants": [2451545.0], "bodies": ["SUN", "SUN"]}"#)
///     .unwrap_err();
/// assert_eq!(twice.field(), Some("positions.bodies"));
/// # Ok::<(), teistro::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct FramePositionsRequest {
    /// The instants, Julian days on `scale`.
    pub instants: Vec<f64>,
    /// The instants' time scale.
    pub scale: TimeScale,
    /// The bodies, each once.
    pub bodies: Vec<Body>,
    /// The parts of the frame the request names; the rest are the
    /// profile's ([`FrameArea::profile`]).
    pub frame: FrameAsked,
    /// The observer, which a topocentric frame reads.
    pub observer: Option<Place>,
    /// Whether speeds are wanted.
    pub speeds: bool,
}

/// The parts of a frame a request may name, each the profile's when left
/// out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FrameAsked {
    /// Where the bodies are seen from: `GEOCENTRIC`, `TOPOCENTRIC` (with
    /// the place), `HELIOCENTRIC` or `BARYCENTRIC`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub centre: Option<Centre>,
    /// The equinox: `OF_DATE` or `J2000`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equinox: Option<Equinox>,
    /// `ECLIPTIC` longitude and latitude, or `EQUATORIAL` right ascension
    /// and declination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coordinates: Option<Coordinates>,
    /// `{"kind": "TROPICAL"}`, or `{"kind": "SIDEREAL", "ayanamsha": …}`
    /// by a catalogued ayanamsha. Tropical when left out, whatever the
    /// profile's chart zodiac: the frame is the astronomy's, and a sign is
    /// a chart's reading of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zodiac: Option<Zodiac>,
    /// Which of `light_time`, `aberration`, `deflection` and `nutation`
    /// apply, each a boolean. When left out, the profile's, less nutation
    /// under `J2000` and geometric from the Sun or the barycentre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corrections: Option<Corrections>,
}

impl FrameAsked {
    /// `base` with the parts this names put in.
    ///
    /// The corrections a request leaves out follow the frame it names: a
    /// fixed equinox has no nutation to apply, so `J2000` takes the base's
    /// without it, as the profile's own frame does under `frame.equinox:
    /// J2000`; and a place seen from the Sun or the barycentre is
    /// geometric, with no light time, aberration or deflection, the one
    /// such place the completion computes (`03-design/frame-knobs.md`
    /// §3.3).
    ///
    /// ```
    /// use teistro::{Centre, Equinox, Frame, FrameAsked};
    ///
    /// let asked = FrameAsked { centre: Some(Centre::Heliocentric), ..FrameAsked::default() };
    /// let frame = asked.over(Frame::CANONICAL);
    /// assert_eq!(frame.centre, Centre::Heliocentric);
    /// assert!(frame.corrections.nutation && !frame.corrections.light_time && !frame.corrections.aberration);
    /// assert_eq!(FrameAsked::default().over(Frame::CANONICAL), Frame::CANONICAL);
    ///
    /// let fixed = FrameAsked { equinox: Some(Equinox::J2000), ..FrameAsked::default() }.over(Frame::CANONICAL);
    /// assert!(!fixed.corrections.nutation && fixed.corrections.aberration);
    /// ```
    #[must_use]
    pub fn over(self, base: Frame) -> Frame {
        let centre = self.centre.unwrap_or(base.centre);
        let equinox = self.equinox.unwrap_or(base.equinox);
        let nutation = base.corrections.nutation && equinox == Equinox::OfDate;
        let corrections = self.corrections.unwrap_or(match centre {
            Centre::Heliocentric | Centre::Barycentric => Corrections {
                nutation,
                ..Corrections::GEOMETRIC
            },
            _ => Corrections {
                nutation,
                ..base.corrections
            },
        });
        Frame {
            centre,
            equinox,
            coordinates: self.coordinates.unwrap_or(base.coordinates),
            zodiac: self.zodiac.unwrap_or(base.zodiac),
            corrections,
        }
    }
}

/// The request as a binding writes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "FramePositionsRequest"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FramePositionsAsked {
    /// The instants, Julian days on `scale`: one to 4096.
    instants: Vec<f64>,
    /// `UT1` (when left out) or `TT`.
    #[serde(default = "ut1")]
    scale: TimeScale,
    /// The bodies, each once: `SUN`, `MOON`, `MERCURY` to `PLUTO`,
    /// `MEAN_NODE`, `TRUE_NODE`, `MEAN_APOGEE`, `OSCULATING_APOGEE`.
    bodies: Vec<Body>,
    /// The frame's parts, each the profile's when left out.
    #[serde(default)]
    frame: FrameAsked,
    /// The observer's latitude, degrees north positive; with the
    /// longitude, for a topocentric centre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    latitude_deg: Option<f64>,
    /// The observer's longitude, degrees east positive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    longitude_deg: Option<f64>,
    /// The observer's height above sea level in metres, 0 when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    altitude_m: Option<f64>,
    /// Whether speeds are wanted, yes when left out.
    #[serde(default = "yes")]
    speeds: bool,
}

const fn ut1() -> TimeScale {
    TimeScale::Ut1
}

const fn yes() -> bool {
    true
}

impl FramePositionsRequest {
    /// The record a binding sends, as JSON: `instants` and their `scale`
    /// (`UT1` when left out), `bodies`, the frame's `centre`, `equinox`,
    /// `coordinates`, `zodiac` and `corrections` (each the profile's when
    /// left out, the zodiac tropical), the observer's `latitudeDeg`,
    /// `longitudeDeg` and `altitudeM`, and `speeds` (yes when left out).
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on text that is not the record, a key it does not
    /// read, no instants or more than [`MOST_POSITION_INSTANTS`], an
    /// instant that is not finite, no bodies or a body named twice, a
    /// place out of range or half a place, each named under `positions`.
    pub fn from_json(text: &str) -> Result<FramePositionsRequest, Error> {
        let asked: FramePositionsAsked = teistro_core::strict::read(text, POSITIONS)?;
        asked.request().map_err(|why| why.under(POSITIONS))
    }
}

impl FramePositionsAsked {
    fn request(self) -> Result<FramePositionsRequest, Error> {
        if self.instants.is_empty() || self.instants.len() > MOST_POSITION_INSTANTS {
            return Err(Error::invalid_arg(format!(
                "positions are asked at one to {MOST_POSITION_INSTANTS} instants, not {}",
                self.instants.len()
            ))
            .with_field("instants"));
        }
        if let Some(at) = self.instants.iter().find(|at| !at.is_finite()) {
            return Err(
                Error::invalid_arg(format!("an instant is a finite Julian day, not {at}"))
                    .with_field("instants"),
            );
        }
        let mut seen = self.bodies.clone();
        seen.sort_unstable();
        seen.dedup();
        if seen.is_empty() || seen.len() != self.bodies.len() {
            return Err(Error::invalid_arg(
                "positions are asked of one body or more, each named once",
            )
            .with_field("bodies"));
        }
        let observer = match (self.latitude_deg, self.longitude_deg) {
            (Some(latitude), Some(longitude)) => Some(place_of(
                latitude,
                longitude,
                self.altitude_m.unwrap_or(0.0),
            )?),
            (None, None) if self.altitude_m.is_none() => None,
            _ => {
                return Err(Error::invalid_arg(
                    "a place is its latitude and its longitude together, with its height or without",
                )
                .with_field("latitudeDeg"));
            }
        };
        Ok(FramePositionsRequest {
            instants: self.instants,
            scale: self.scale,
            bodies: self.bodies,
            frame: self.frame,
            observer,
            speeds: self.speeds,
        })
    }
}

impl FrameArea<'_> {
    /// **The frame the profile computes positions in**: its centre,
    /// equinox, coordinates and corrections (`frame.centre`,
    /// `frame.equinox`, `frame.coordinates`, `frame.positions`), tropical.
    /// What a positions request is completed into where it names no part
    /// of a frame.
    ///
    /// ```
    /// use teistro::{Context, Frame};
    ///
    /// let sdk = Context::builder().build()?;
    /// assert_eq!(sdk.frame().profile(), Frame::CANONICAL);
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn profile(self) -> Frame {
        teistro_chart::zodiac::position_frame(self.context().settings())
    }

    /// **Positions over a grid of instants and bodies in the frame a
    /// request names** (SR-111 step 4, `03-design/frame-knobs.md` §4): the
    /// provider answers in the frame it can and the SDK completes the rest
    /// under the profile's override policy, every step stamped, as
    /// `ts_positions` answers. The frame's parts the request leaves out
    /// are [`FrameArea::profile`]'s.
    ///
    /// ```no_run
    /// use teistro::{Context, FramePositionsRequest};
    ///
    /// let sdk = Context::builder().build()?;
    /// let asked = FramePositionsRequest::from_json(
    ///     r#"{"instants": [2461345.25], "bodies": ["VENUS"], "frame": {"centre": "HELIOCENTRIC"}}"#,
    /// )?;
    /// let answer = sdk.frame().positions(&asked)?;
    /// println!("Venus from the Sun: {:.4}°", answer.value.columns.lon[0]);
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A context with no ephemeris (`CAPABILITY`), a topocentric frame
    /// with no place, a frame the provider refuses and the SDK cannot
    /// complete, and the provider's own refusal.
    pub fn positions(self, asked: &FramePositionsRequest) -> Result<Envelope<Completed>, Error> {
        let frame = asked.frame.over(self.profile());
        let mut request = PositionRequest::new(&asked.instants, asked.scale, &asked.bodies, frame);
        request.observer = asked.observer;
        if !asked.speeds {
            request = request.without_speeds();
        }
        self.context().positions(&request)
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;

    fn refused(text: &str) -> Option<String> {
        FramePositionsRequest::from_json(text)
            .err()
            .and_then(|why| why.field().map(str::to_string))
    }

    #[test]
    fn a_request_reads_each_part_and_defaults_the_rest() -> Result<(), Error> {
        let asked = FramePositionsRequest::from_json(
            r#"{"instants": [2451545.0, 2451546.0], "bodies": ["MARS"], "latitudeDeg": 27.7, "longitudeDeg": 85.3, "speeds": false,
                "frame": {"zodiac": {"kind": "SIDEREAL", "ayanamsha": "LAHIRI"},
                          "corrections": {"light_time": true, "aberration": false, "deflection": false, "nutation": false}}}"#,
        )?;
        assert_eq!(asked.scale, TimeScale::Ut1);
        assert!(!asked.speeds);
        assert!(asked.observer.is_some());
        let frame = asked.frame.over(Frame::CANONICAL);
        assert_eq!(
            frame.zodiac,
            Zodiac::sidereal(teistro_core::catalogue::Ayanamsha::Lahiri)
        );
        assert!(frame.corrections.light_time && !frame.corrections.nutation);
        assert_eq!(frame.centre, Centre::Geocentric);
        Ok(())
    }

    #[test]
    fn each_refusal_names_its_field() {
        let field = |name: &str| Some(format!("positions.{name}"));
        assert_eq!(
            refused(r#"{"instants": [], "bodies": ["SUN"]}"#),
            field("instants")
        );
        assert_eq!(
            refused(r#"{"instants": [2451545.0], "bodies": []}"#),
            field("bodies")
        );
        assert_eq!(
            refused(r#"{"instants": [2451545.0], "bodies": ["SUN"], "latitudeDeg": 27.7}"#),
            field("latitudeDeg")
        );
        assert_eq!(
            refused(r#"{"instants": [2451545.0], "bodies": ["SUN"], "altitudeM": 10}"#),
            field("latitudeDeg")
        );
        assert_eq!(
            refused(
                r#"{"instants": [2451545.0], "bodies": ["SUN"], "latitudeDeg": 97, "longitudeDeg": 0}"#
            ),
            field("latitudeDeg")
        );
        let many = format!(
            r#"{{"instants": [{}], "bodies": ["SUN"]}}"#,
            vec!["2451545.0"; MOST_POSITION_INSTANTS + 1].join(",")
        );
        assert_eq!(refused(&many), field("instants"));
        assert!(
            refused(r#"{"instants": [2451545.0], "bodies": ["SUN"], "frame": {"centre": "MARS"}}"#)
                .is_some()
        );
        assert!(
            refused(r#"{"instants": [2451545.0], "bodies": ["SUN"], "centre": "GEOCENTRIC"}"#)
                .is_some()
        );
        assert_eq!(
            refused(r#"{"instants": [2451545.0], "bodies": ["SUN"], "frame": {}}"#),
            None
        );
    }
}
