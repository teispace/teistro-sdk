//! `cargo xtask change-pack` and `cargo xtask sunrise-pack`: a pack of a
//! profile's sky over the built-in ephemeris, as a file its publisher signs
//! (`docs/03-design/change-packs.md` §4, `docs/03-design/sunrise-packs.md`
//! §5). An application on another ephemeris writes its own through
//! `sdk.almanac()`, since a pack is of one sky.

use std::fs;
use std::path::PathBuf;

use teistro::catalogue::Calendar;
use teistro::quantity::Place;
use teistro::{CalendarDate, ChangePack, Context, Ephemeris, Interval, SunrisePack};
use teistro_calendar::{CalendarSystem as _, FixedDay, Gregorian};

/// What each command takes.
const CHANGE_USAGE: &str =
    "usage: xtask change-pack --profile P [--settings FILE] --years FROM..TO --out FILE";
const SUNRISE_USAGE: &str = "usage: xtask sunrise-pack --profile P [--settings FILE] --places FILE --years FROM..TO --out FILE";

/// How far past its years a change pack runs, in days: a year's first and
/// last day begin and end on a place's own clock, and its last day runs to
/// the sunrise after it.
const PAST_THE_YEARS: f64 = 2.0;

/// What the arguments of either command name.
struct Asked<'a> {
    sdk: Context,
    span: &'a str,
    places: Option<PathBuf>,
    out: PathBuf,
}

impl<'a> Asked<'a> {
    fn of(args: &'a [String], usage: &str) -> Result<Asked<'a>, String> {
        let (mut profile, mut settings, mut span) = (None, None, None);
        let (mut places, mut out) = (None, None);
        let mut pairs = args.iter();
        while let Some(arg) = pairs.next() {
            let value = pairs.next().ok_or(usage)?;
            match arg.as_str() {
                "--profile" => profile = Some(value.as_str()),
                "--settings" => settings = Some(PathBuf::from(value)),
                "--years" => span = Some(value.as_str()),
                "--places" => places = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                _ => return Err(usage.to_string()),
            }
        }
        let (Some(profile), Some(span), Some(out)) = (profile, span, out) else {
            return Err(usage.to_string());
        };
        let mut builder = Context::builder()
            .profile(profile)
            .ephemeris([Ephemeris::Builtin]);
        if let Some(path) = settings {
            builder = builder.settings_json(text_of(&path)?);
        }
        Ok(Asked {
            sdk: builder.build().map_err(|why| why.to_string())?,
            span,
            places,
            out,
        })
    }

    fn write(&self, bytes: &[u8], pack: &str) -> Result<(), String> {
        fs::write(&self.out, bytes).map_err(|why| format!("{}: {why}", self.out.display()))?;
        println!(
            "{}: {}, {} bytes, {pack}",
            self.out.display(),
            self.span,
            bytes.len()
        );
        Ok(())
    }
}

fn text_of(path: &std::path::Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|why| format!("{}: {why}", path.display()))
}

/// The years `FROM..TO` names, both included.
fn years(text: &str) -> Result<(i32, i32), String> {
    let (from, to) = text
        .split_once("..")
        .ok_or_else(|| format!("`{text}` is no span of years, FROM..TO"))?;
    let year = |text: &str| {
        text.parse::<i32>()
            .map_err(|_| format!("`{text}` is not a year"))
    };
    let (from, to) = (year(from)?, year(to)?);
    if to < from {
        return Err(format!("the years run backwards, {from} to {to}"));
    }
    Ok((from, to))
}

const fn day(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate::defined(Calendar::Gregorian, year, month, day)
}

/// The run of a change pack over some years, UTC.
fn run_of((from, to): (i32, i32)) -> Result<Interval, String> {
    let opening = |year: i32| -> Result<f64, String> {
        let fixed = Gregorian
            .fixed_of(&day(year, 1, 1))
            .map_err(|why| why.to_string())?;
        #[expect(
            clippy::cast_precision_loss,
            reason = "a day number is far inside an f64's integers"
        )]
        Ok(fixed.get() as f64 + FixedDay::JD_EPOCH)
    };
    Ok(Interval::literal(
        opening(from)? - PAST_THE_YEARS,
        opening(to + 1)? + PAST_THE_YEARS,
    ))
}

/// The places a file lists: a JSON array of rows with a latitude, a
/// longitude and an altitude, whose other members, such as a geo database's
/// name and id, are not read.
fn places(json: &str) -> Result<Vec<Place>, String> {
    serde_json::from_str(json).map_err(|why| why.to_string())
}

fn change(args: &[String]) -> Result<(), String> {
    let asked = Asked::of(args, CHANGE_USAGE)?;
    if asked.places.is_some() {
        return Err(CHANGE_USAGE.to_string());
    }
    let pack = asked
        .sdk
        .almanac()
        .write_change_pack(run_of(years(asked.span)?)?)
        .map_err(|why| why.to_string())?;
    let bytes = pack.to_bytes();
    // Read back, so a file this SDK would refuse is never written.
    if ChangePack::from_bytes(&bytes).map_err(|why| why.to_string())? != pack {
        return Err("the pack reads back as another".to_string());
    }
    asked.write(&bytes, &format!("sky {}, hash {}", pack.sky(), pack.hash()))
}

fn sunrise(args: &[String]) -> Result<(), String> {
    let asked = Asked::of(args, SUNRISE_USAGE)?;
    let listed = places(&text_of(asked.places.as_deref().ok_or(SUNRISE_USAGE)?)?)?;
    let (from, to) = years(asked.span)?;
    let pack = asked
        .sdk
        .almanac()
        .write_sunrise_pack(&listed, &day(from, 1, 1), &day(to, 12, 31))
        .map_err(|why| why.to_string())?;
    let bytes = pack.to_bytes();
    if SunrisePack::from_bytes(&bytes).map_err(|why| why.to_string())? != pack {
        return Err("the pack reads back as another".to_string());
    }
    asked.write(
        &bytes,
        &format!(
            "{} places, sky {}, hash {}",
            pack.places(),
            pack.sky(),
            pack.hash()
        ),
    )
}

/// The command named by the first argument.
pub(crate) fn run(args: &[String]) -> i32 {
    let (name, rest) = args
        .split_first()
        .map_or(("", args), |(name, rest)| (name.as_str(), rest));
    let done = match name {
        "sunrise-pack" => sunrise(rest),
        _ => change(rest),
    };
    match done {
        Ok(()) => 0,
        Err(why) => {
            eprintln!("{name}: {why}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_holds_its_years_and_refuses_what_is_none() {
        let run = run_of(years("2024..2024").unwrap()).unwrap();
        // 1 January 2024 to 1 January 2025, UTC, and two days past each.
        assert_eq!(run, Interval::literal(2_460_308.5, 2_460_678.5));
        for text in ["2024", "2025..2024", "2024..", "a..b"] {
            assert!(years(text).is_err(), "{text}");
        }
    }

    #[test]
    fn places_are_read_from_a_geo_databases_rows() {
        let read = places(
            r#"[{"name": "Kathmandu", "latitude": 27.7172, "longitude": 85.324, "altitude": 1300}]"#,
        )
        .unwrap();
        let [place] = read.as_slice() else {
            panic!("one place, not {}", read.len());
        };
        assert_eq!(place.to_string(), "27.7172°N 85.324°E 1300 m");
        // An altitude left out would be a place no day is asked for.
        for none in [
            r#"[{"latitude": 97.0, "longitude": 85.0, "altitude": 0}]"#,
            r#"[{"latitude": 27.0, "longitude": 85.0}]"#,
        ] {
            assert!(places(none).is_err(), "{none}");
        }
    }
}
