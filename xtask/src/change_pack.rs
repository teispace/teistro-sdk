//! `cargo xtask change-pack --profile P [--settings FILE] --years FROM..TO
//! --out FILE`: a change pack of a profile's sky over the built-in
//! ephemeris (`docs/03-design/change-packs.md` §4). The caller signs the
//! file with its own key. An application on another ephemeris writes its own
//! with `sdk.almanac().write_change_pack`, since a pack is of one sky.

use std::fs;
use std::path::PathBuf;

use teistro::catalogue::Calendar;
use teistro::{CalendarDate, ChangePack, Context, Ephemeris, Interval};
use teistro_calendar::{CalendarSystem as _, FixedDay, Gregorian};

/// What the command takes.
const USAGE: &str =
    "usage: xtask change-pack --profile P [--settings FILE] --years FROM..TO --out FILE";

/// How far past its years a pack runs, in days: a year's first and last day
/// begin and end on a place's own clock, and its last day runs to the
/// sunrise after it.
const PAST_THE_YEARS: f64 = 2.0;

/// A Gregorian year's first instant, UTC.
fn opening(year: i32) -> Result<f64, String> {
    let fixed = Gregorian
        .fixed_of(&CalendarDate::defined(Calendar::Gregorian, year, 1, 1))
        .map_err(|why| why.to_string())?;
    #[expect(
        clippy::cast_precision_loss,
        reason = "a day number is far inside an f64's integers"
    )]
    Ok(fixed.get() as f64 + FixedDay::JD_EPOCH)
}

/// The run `FROM..TO` names, both years included.
fn years(text: &str) -> Result<Interval, String> {
    let (from, to) = text.split_once("..").ok_or(USAGE)?;
    let year = |text: &str| {
        text.parse::<i32>()
            .map_err(|_| format!("`{text}` is not a year"))
    };
    let (from, to) = (year(from)?, year(to)?);
    if to < from {
        return Err(format!("the years run backwards, {from} to {to}"));
    }
    Ok(Interval::literal(
        opening(from)? - PAST_THE_YEARS,
        opening(to + 1)? + PAST_THE_YEARS,
    ))
}

/// The pack the arguments name, written.
fn write(args: &[String]) -> Result<(), String> {
    let (mut profile, mut settings, mut span, mut out) = (None, None, None, None);
    let mut pairs = args.iter();
    while let Some(arg) = pairs.next() {
        let value = pairs.next().ok_or(USAGE)?;
        match arg.as_str() {
            "--profile" => profile = Some(value.as_str()),
            "--settings" => settings = Some(PathBuf::from(value)),
            "--years" => span = Some(value.as_str()),
            "--out" => out = Some(PathBuf::from(value)),
            _ => return Err(USAGE.to_string()),
        }
    }
    let (Some(profile), Some(span), Some(out)) = (profile, span, out) else {
        return Err(USAGE.to_string());
    };
    let mut builder = Context::builder()
        .profile(profile)
        .ephemeris([Ephemeris::Builtin]);
    if let Some(path) = settings {
        let json = fs::read_to_string(&path).map_err(|why| format!("{}: {why}", path.display()))?;
        builder = builder.settings_json(json);
    }
    let sdk = builder.build().map_err(|why| why.to_string())?;
    let pack = sdk
        .almanac()
        .write_change_pack(years(span)?)
        .map_err(|why| why.to_string())?;
    let bytes = pack.to_bytes();
    // Read back, so a file this SDK would refuse is never written.
    let read = ChangePack::from_bytes(&bytes).map_err(|why| why.to_string())?;
    if read != pack {
        return Err("the pack reads back as another".to_string());
    }
    fs::write(&out, &bytes).map_err(|why| format!("{}: {why}", out.display()))?;
    println!(
        "{}: {span}, {} bytes, sky {}, hash {}",
        out.display(),
        bytes.len(),
        pack.sky(),
        pack.hash()
    );
    Ok(())
}

/// `cargo xtask change-pack`.
pub(crate) fn run(args: &[String]) -> i32 {
    match write(args.get(1..).unwrap_or_default()) {
        Ok(()) => 0,
        Err(why) => {
            eprintln!("change-pack: {why}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_holds_its_years_and_refuses_what_is_none() {
        let run = years("2024..2024").unwrap();
        // 1 January 2024 to 1 January 2025, UTC, and two days past each.
        assert_eq!(run, Interval::literal(2_460_308.5, 2_460_678.5));
        for text in ["2024", "2025..2024", "2024..", "a..b"] {
            assert!(years(text).is_err(), "{text}");
        }
    }
}
