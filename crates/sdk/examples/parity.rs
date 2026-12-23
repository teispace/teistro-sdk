//! One scenario through the Rust surface, printed as the parity report:
//! `key<TAB>value` lines, sorted by key.
//!
//! `bindings/{node,dart,python}/parity.*` print the same scenario, and
//! `cargo xtask check-parity` compares them, so a difference between two
//! layers is a failed gate rather than something a reader has to notice.
//! This is the fourth runner.
//!
//! **It cannot print every key the other three do, and that is the
//! design rather than a gap.** Among theirs are `abi`, `build-commit`,
//! `build-target` and the result blobs' sections and hashes: a Rust
//! consumer has none of them, because Cargo resolved the versions,
//! `Drop` freed the memory, and the crates handed back their own types
//! instead of a blob (`03-design/rust-consumer-surface.md` §6). The
//! absences are declared in §7 and are what `check-parity` will hold
//! this report to once it is wired in — an inventory printed every run,
//! so an absence that stops being deliberate becomes a failure.
//!
//! Run it against the others by hand until then:
//!
//! ```sh
//! cargo run -p teistro --example parity > /tmp/rust.tsv
//! (cd bindings/node && node parity.mjs) > /tmp/node.tsv
//! join -t $'\t' /tmp/rust.tsv /tmp/node.tsv | awk -F'\t' '$2 != $3'
//! ```

#![allow(
    clippy::print_stdout,
    clippy::expect_used,
    reason = "a report is printed, and a runner fails by panicking"
)]

use std::collections::BTreeMap;

use teistro::catalogue::{Calendar, ChartKind, ChartLayout, DashaSystem, Graha, Nakshatra, Varga};
use teistro::eclipse::{LocalMoment, LunarHere, SolarHere, Visible};
use teistro::settings::SunriseConvention;
use teistro::{
    AlmanacRequest, Body, CalendarDate, ChartRequest, Context, Ephemeris, Frame, PositionRequest,
    Scale, Script, TimeScale, Timeline,
};
use teistro::{DayState, LocalDay};
use teistro_core::envelope::Envelope;
use teistro_core::interval::Interval;
use teistro_core::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Ut1, Utc};
use teistro_core::time::UtcOffset;
use teistro_time::{CivilDateTime, CivilTime, ZoneSpec};

/// A number as every binding spells it: nine decimals, never an
/// exponent, and an integer as an integer.
fn number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{value:.0}")
    } else {
        format!("{value:.9}")
    }
}

/// FNV-1a over UTF-8 bytes, so a JSON section can be compared without a
/// parser -- the same eight hex digits the other three print.
fn fnv(text: &str) -> String {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in text.as_bytes() {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    format!("{hash:08x}")
}

/// What every chart answers by rule, as the report prints it: the rules of the
/// set that held, by key, and the Pindayu the three spans give
/// (`03-design/rules-at-the-boundary.md`).
fn the_rules(report: &mut Report, by_rule: &[teistro::RulesReading<'_>]) {
    for (index, reading) in by_rule.iter().enumerate() {
        let keys: Vec<&str> = reading
            .present
            .iter()
            .map(|held| held.rule.key.as_str())
            .collect();
        put(
            report,
            &format!("chart-{index}-rules-present"),
            keys.join(","),
        );
        let (pindayu, rays) = reading.longevity.as_ref().map_or((0.0, 0.0), |longevity| {
            (longevity.ayurdaya.pindayu.years, longevity.rasmi.total)
        });
        put(
            report,
            &format!("chart-{index}-rules-pindayu"),
            number(pindayu),
        );
        put(report, &format!("chart-{index}-rules-rays"), number(rays));
        let jeevasarman = reading
            .longevity
            .as_ref()
            .map_or(0.0, |longevity| longevity.ayurdaya.jeevasarman.years);
        put(
            report,
            &format!("chart-{index}-rules-jeevasarman"),
            number(jeevasarman),
        );
        // The span v. 33 names, by the key every binding reads, or nothing.
        let span = reading
            .longevity
            .as_ref()
            .and_then(|longevity| serde_json::to_value(longevity.choice.ayus).ok())
            .and_then(|key| key.as_str().map(str::to_owned))
            .unwrap_or_default();
        put(report, &format!("chart-{index}-rules-span"), span);
        let dasayus = reading
            .longevity
            .as_ref()
            .and_then(|longevity| longevity.dasayus)
            .map_or(0.0, |span| span.years);
        put(
            report,
            &format!("chart-{index}-rules-dasayus"),
            number(dasayus),
        );
        let chakrayus = reading
            .longevity
            .as_ref()
            .map_or(0.0, |longevity| longevity.chakrayus.years);
        put(
            report,
            &format!("chart-{index}-rules-chakrayus"),
            number(chakrayus),
        );
        let (bhinna, samudaya, occupied) = reading
            .longevity
            .as_ref()
            .and_then(|longevity| longevity.ashtakavarga)
            .map_or((0.0, 0.0, 0.0), |spans| {
                (spans.bhinna, spans.samudaya, spans.occupied)
            });
        put(
            report,
            &format!("chart-{index}-rules-occupied"),
            number(occupied),
        );
        put(
            report,
            &format!("chart-{index}-rules-bhinna"),
            number(bhinna),
        );
        put(
            report,
            &format!("chart-{index}-rules-samudaya"),
            number(samudaya),
        );
    }
}

/// What every chart *says*, as the report prints it: both composers' plans,
/// every item rendered through the same locale engine the other three
/// bindings render it with (`03-design/plans-at-the-boundary.md`).
///
/// This is the only section compared on text rather than on numbers, so it
/// exercises the composers, the params shape and the locale engine in one
/// comparison. Rust composes through the façade exactly as the boundary
/// does, which is what makes the four comparable at all.
fn the_plans(
    report: &mut Report,
    sdk: &teistro::Context,
    documents: &[teistro::Document],
    by_rule: &[teistro::RulesReading<'_>],
) {
    for (index, document) in documents.iter().enumerate() {
        // The one runner that must name the composers: the other three read
        // a `plans` mapping the boundary filled and iterate whatever is in
        // it, while Rust composes. So this list is where a composer is
        // forgotten, and the parity gate is what says so — a key Node prints
        // and Rust does not is an unaccounted absence, not a silence.
        let composed = [
            (
                "placements",
                sdk.interpret()
                    .placements(document)
                    .expect("the placements"),
            ),
            (
                "readings",
                by_rule
                    .get(index)
                    .map_or_else(teistro::Plan::default, |reading| {
                        sdk.interpret().readings(reading)
                    }),
            ),
            (
                "strength",
                sdk.interpret()
                    .strength(document)
                    .unwrap_or_else(|_| teistro::Plan::default()),
            ),
            (
                "houses",
                sdk.interpret()
                    .houses(document)
                    .unwrap_or_else(|_| teistro::Plan::default()),
            ),
            (
                "positions",
                sdk.interpret()
                    .positions(document)
                    .unwrap_or_else(|_| teistro::Plan::default()),
            ),
            (
                "aspects",
                sdk.interpret()
                    .aspects(document)
                    .unwrap_or_else(|_| teistro::Plan::default()),
            ),
            (
                "conditions",
                sdk.interpret()
                    .conditions(document)
                    .unwrap_or_else(|_| teistro::Plan::default()),
            ),
            (
                "karakas",
                sdk.interpret()
                    .karakas(document)
                    .unwrap_or_else(|_| teistro::Plan::default()),
            ),
        ];
        for (composer, plan) in composed {
            said(
                report,
                sdk,
                &format!("chart-{index}-plan-{composer}"),
                &plan,
            );
        }
    }
}

/// One plan as the report prints it under `key`: its count, then each item
/// as its key and what the locale engine says for it.
fn said(report: &mut Report, sdk: &teistro::Context, key: &str, plan: &teistro::Plan) {
    put(
        report,
        &format!("{key}-count"),
        plan.items.len().to_string(),
    );
    for (at, item) in plan.items.iter().enumerate() {
        let text = sdk.intl().render(&item.key, &item.params).text;
        put(
            report,
            &format!("{key}-{at}"),
            format!("{}: {text}", item.key),
        );
    }
}

/// The report, as a map so the keys come out sorted whatever order the
/// sections are written in.
type Report = BTreeMap<String, String>;

/// One line of it.
fn put(report: &mut Report, key: &str, value: String) {
    report.insert(key.to_owned(), value);
}

/// The context itself, as the report prints it.
fn a_context(report: &mut Report, sdk: &Context) {
    put(report, "profile", sdk.profile().to_owned());
    put(report, "locale", sdk.intl().locale());
    put(report, "settings-hash", sdk.settings_hash().to_string());
    put(report, "settings-fnv", fnv(&sdk.settings_json()));
}

/// The calendars, as the report prints it.
fn the_calendars(report: &mut Report, sdk: &Context) {
    let date = CalendarDate::defined(Calendar::Gregorian, 2015, 4, 14);
    let bs = sdk
        .calendar()
        .convert(&date, Calendar::BikramSambat)
        .expect("a date inside the table");
    put(report, "bs-year", bs.year.to_string());
    put(report, "bs-month", bs.month.to_string());
    put(report, "bs-day", bs.day.to_string());
    let era = bs.era.expect("Bikram Sambat has an era");
    put(report, "bs-era", era.era.full_key().to_owned());
    put(report, "bs-era-year", era.year.to_string());
    put(report, "bs-resolution", wire_key(&bs.resolution));
    let fixed = sdk.calendar().fixed_of(&date).expect("a Gregorian date");
    put(report, "fixed", fixed.get().to_string());
    put(
        report,
        "weekday",
        (sdk.calendar().weekday_of(&date).expect("a Gregorian date") as u8).to_string(),
    );
    put(
        report,
        "month-length",
        sdk.calendar()
            .month_length(Calendar::Gregorian, 2024, 2)
            .expect("February 2024")
            .to_string(),
    );
    put(report, "jd-of-fixed", number(teistro::jd_of_fixed(fixed)));
    let (back, fraction) = teistro::fixed_of_jd(2_457_126.75);
    put(report, "fixed-of-jd", back.get().to_string());
    put(report, "fraction-of-jd", number(fraction));
    put(
        report,
        "is-leap",
        sdk.calendar()
            .is_leap(Calendar::Gregorian, 2024)
            .expect("a shipped calendar")
            .to_string(),
    );
    let jestha = CalendarDate::defined(Calendar::BikramSambat, 2050, 2, 32);
    let added = sdk
        .calendar()
        .add(
            &jestha,
            teistro::DateSpan::new(32, 0, 0),
            teistro::Overflow::Constrain,
        )
        .expect("a Bikram Sambat date");
    put(
        report,
        "bs-add",
        format!("{}-{}-{}", added.year, added.month, added.day),
    );
    let age = sdk
        .calendar()
        .between(&jestha, &added, teistro::Overflow::Constrain)
        .expect("two Bikram Sambat dates");
    put(
        report,
        "bs-between",
        format!("{} {} {}", age.years, age.months, age.days),
    );
    // The Kirat Yele Sambat (SR-96): Magh 1, 2082 BS opened 5086 and the
    // day before closed 5085.
    let yele = |year, month, day| {
        let bs = sdk
            .calendar()
            .convert(
                &CalendarDate::defined(Calendar::Gregorian, year, month, day),
                Calendar::BikramSambat,
            )
            .expect("a date inside the table");
        sdk.calendar()
            .in_era(&bs, teistro::catalogue::Era::KiratYele)
            .expect("a Bikram Sambat date")
            .era
            .expect("the era asked")
    };
    let (magh, eve) = (yele(2026, 1, 15), yele(2026, 1, 14));
    put(
        report,
        "bs-kirat-yele",
        format!("{} {} {}", magh.era.full_key(), magh.year, eve.year),
    );
    let listed = sdk.almanac().festival_pack(&teistro::PackRequest {
        pack: teistro::FestivalPack::IndiaCentral,
        about: false,
    });
    let first = listed.rules.first().map_or("", |row| row.key.as_str());
    put(
        report,
        "india-pack",
        format!("{} {first}", listed.rules.len()),
    );
}

/// Time, as the report prints it.
fn time(report: &mut Report, sdk: &Context) {
    let civil = CivilDateTime::at(
        CalendarDate::defined(Calendar::Gregorian, 1986, 1, 1),
        CivilTime::new(0, 20, 0).expect("a time of day"),
    );
    let zone = ZoneSpec::Iana {
        zone: String::from("Asia/Kathmandu"),
    };
    let resolved = sdk.time().resolve(&civil, &zone).expect("a known zone");
    put(report, "resolve-jd", number(resolved.instant.get()));
    put(
        report,
        "resolve-offset",
        resolved.zone.offset.seconds().to_string(),
    );
    put(report, "resolve-era", wire_key(&resolved.zone.era));
    put(report, "resolve-source", wire_key(&resolved.zone.source));
    put(
        report,
        "resolve-time-known",
        resolved.zone.time_known.to_string(),
    );
    put(report, "resolve-tzdb", resolved.zone.tzdb_version.clone());
    put(
        report,
        "resolve-warnings",
        resolved.zone.warnings.len().to_string(),
    );
    let (back, resolution_back) = sdk
        .time()
        .civil_of(resolved.instant, &zone, Calendar::Gregorian)
        .expect("a known zone");
    put(report, "civil-year", back.date.year.to_string());
    put(
        report,
        "civil-minute",
        back.time.expect("the time is known").minute().to_string(),
    );
    put(
        report,
        "civil-offset",
        resolution_back.offset.seconds().to_string(),
    );
    let tt = sdk
        .time()
        .convert(2_451_544.5, Scale::Utc, Scale::Tt)
        .expect("inside the model's range");
    put(report, "tt-jd", number(tt.jd));
    let applied = tt.delta_t.expect("UTC to TT needs a ΔT");
    put(report, "tt-delta-t", number(applied.seconds));
    put(report, "tt-delta-t-source", wire_key(&applied.source));
    put(report, "tt-delta-t-model", applied.model.key().to_owned());
    let delta = sdk
        .time()
        .delta_t(teistro::quantity::JulianDay::try_new(2_451_544.5).expect("a Julian day"))
        .expect("inside the model's range");
    put(report, "delta-t-seconds", number(delta.seconds));
    put(report, "delta-t-source", wire_key(&delta.source));
}

/// Keys, as the report prints it.
fn keys(report: &mut Report, sdk: &Context) {
    let id = sdk.keys().id("graha.SUN").expect("a catalogued key");
    put(report, "key-id", id.bits().to_string());
    put(report, "key-name", sdk.keys().name(id).expect("a live id"));
    let refusal = sdk.keys().id("graha.SUNN").expect_err("no such key");
    put(report, "refusal-status", wire_key(&refusal.status));
    put(
        report,
        "refusal-detail",
        refusal
            .detail
            .map_or_else(|| String::from("none"), |detail| detail.key().to_owned()),
    );
    put(
        report,
        "refusal-hint-names-sun",
        refusal
            .hint()
            .is_some_and(|hint| hint.contains("SUN"))
            .to_string(),
    );
}

/// Positions, as the report prints it.
fn positions(report: &mut Report, sdk: &Context) {
    // The same grid the other three ask for: two instants by three
    // bodies, every cell printed, so a disagreement names the cell.
    let jds = [2_451_545.0, 2_451_546.0];
    let bodies = [Body::Sun, Body::Moon, Body::Mars];
    let request = PositionRequest::new(&jds, TimeScale::Ut1, &bodies, Frame::CANONICAL);
    let stamped = sdk.positions(&request).expect("the test provider");
    let sky = &stamped.value;
    put(report, "cells", sky.columns.len().to_string());
    put(report, "positions-scale", wire_key(&request.scale));
    put(
        report,
        "positions-bodies",
        bodies.iter().map(wire_key).collect::<Vec<_>>().join(","),
    );
    for index in 0..sky.columns.len() {
        let instant = index / bodies.len();
        let body = index % bodies.len();
        let cell = sky.columns.at(instant, body).expect("a cell");
        put(report, &format!("cell-{index}-lon"), number(cell.lon));
        put(report, &format!("cell-{index}-lat"), number(cell.lat));
        put(report, &format!("cell-{index}-dist"), number(cell.dist));
        put(
            report,
            &format!("cell-{index}-lon-speed"),
            number(cell.lon_speed),
        );
        // The id, as the other three print it: a status is a number on
        // the boundary and every binding reports what it received.
        put(
            report,
            &format!("cell-{index}-status"),
            cell.status.code().to_string(),
        );
    }
    // What the other three read off the positions blob's provenance
    // envelope, read off the same envelope: the boundary stamps its blob
    // with the façade's own function, so the canonical JSON is compared
    // whole as well as by the fields a consumer reads.
    let provenance = &stamped.provenance;
    put(
        report,
        "provenance-fnv",
        fnv(&teistro::canonical_json(provenance)),
    );
    put(report, "provenance-profile", provenance.profile.clone());
    put(
        report,
        "provenance-settings-hash",
        provenance.settings_hash.to_string(),
    );
    put(
        report,
        "provenance-provider-frame",
        provenance.provider.frame.clone(),
    );
    // `Implementation::key`, not `step_keys`, which is the astronomy
    // crate's `{:?}` and gives `PassThrough` where the report wants
    // `PASS_THROUGH` -- the spelling every generated catalogue uses.
    put(
        report,
        "steps",
        sky.steps
            .iter()
            .map(|step| format!("{}:{}", step.name, step.implementation.key()))
            .collect::<Vec<_>>()
            .join(","),
    );
}

/// A rendered message's parts as every binding's runner spells them.
fn part_shape(parts: &[teistro_intl::OutPart]) -> String {
    parts
        .iter()
        .map(|part| match part {
            teistro_intl::OutPart::Text(value) => format!("text:{value}"),
            teistro_intl::OutPart::Markup {
                kind,
                name,
                options,
            } => {
                let mut options: Vec<String> = options
                    .iter()
                    .map(|(name, value)| format!("{name}={value}"))
                    .collect();
                options.sort();
                let kind = format!("{kind:?}").to_lowercase();
                format!("{kind}:{name}({})", options.join(","))
            }
        })
        .collect::<Vec<_>>()
        .join("|")
}

/// The locale engine, as the report prints it.
fn the_locale(report: &mut Report, sdk: &Context) {
    let rendered = sdk
        .intl()
        .render_typed(&teistro::messages::sdk::reason::GrahaInBhava {
            graha: Graha::Jupiter,
            bhava: 7,
        });
    put(report, "render-fnv", fnv(&rendered.text));
    put(
        report,
        "render-length",
        rendered.text.chars().count().to_string(),
    );
    put(
        report,
        "render-resolved-from",
        rendered
            .resolved_from
            .clone()
            .unwrap_or_else(|| String::from("none")),
    );
    put(report, "render-fallback", rendered.is_fallback.to_string());
    // A rendered message's parts, which is what a rich renderer walks.
    // `sdk.reason.lordship` is one of the two shipped messages carrying
    // `{#b}`; the plain one beside it holds every binding to the rule
    // that no markup means the one text part. Rust reads the parts from
    // the value rather than from a blob, which is exactly why it belongs
    // in the comparison: the two paths must agree.
    let rich = sdk
        .intl()
        .render_typed(&teistro::messages::sdk::reason::Lordship {
            graha: Graha::Jupiter,
            bhava: 5,
        });
    put(report, "render-rich-parts", part_shape(&rich.parts));
    put(report, "render-plain-parts", part_shape(&rendered.parts));
    put(
        report,
        "has-message",
        sdk.intl().has("sdk.reason.grahaInBhava").to_string(),
    );
    put(
        report,
        "has-missing-message",
        sdk.intl().has("sdk.nope.missing").to_string(),
    );
    let sun_entity = sdk.intl().entity("graha.SUN").expect("a catalogued graha");
    for form in ["name", "iast", "glyph"] {
        put(
            report,
            &format!("entity-sun-{form}"),
            sun_entity
                .form(form)
                .map_or_else(|| String::from("none"), str::to_owned),
        );
    }
    put(
        report,
        "entity-sun-gender",
        sun_entity
            .gender
            .clone()
            .unwrap_or_else(|| String::from("none")),
    );
    put(report, "message-graha-in-bhava", rendered.text.clone());
    put(
        report,
        "message-bs-date",
        sdk.intl()
            .render_typed(
                &teistro::messages::sdk::calendar::bikram_sambat::date::Long {
                    day: 1,
                    month_name: String::from("बैशाख"),
                    year: 2072,
                },
            )
            .text,
    );
    put(
        report,
        "transliterated",
        sdk.intl()
            .transliterate("सूर्य बृहस्पति", Script::Devanagari, Script::Iast)
            .expect("both scripts are shipped"),
    );
}

/// The frame, as the report prints it.
fn the_frame(report: &mut Report, sdk: &Context) {
    let canonical = sdk.frame().canonical();
    put(report, "frame-centre", wire_key(&canonical.centre));
    put(
        report,
        "frame-coordinates",
        wire_key(&canonical.coordinates),
    );
    put(
        report,
        "frame-bits",
        sdk.frame().pack(canonical).to_string(),
    );
    put(
        report,
        "frame-round-trip",
        (sdk.frame()
            .unpack(sdk.frame().pack(canonical))
            .expect("its own bits")
            == canonical)
            .to_string(),
    );
}

/// One chart of the batch, as the report prints it.
///
/// A function of its own because the report is per chart, and because
/// two hundred lines in one `fn` is a section nobody reads.
fn one_chart(
    report: &mut Report,
    index: usize,
    chart: &teistro_chart::foundation::ChartFoundation,
) {
    put(
        report,
        &format!("chart-{index}-lagna"),
        number(chart.lagna_deg),
    );
    put(
        report,
        &format!("chart-{index}-day-lagna"),
        number(chart.day_lagna_deg),
    );
    put(
        report,
        &format!("chart-{index}-ayanamsha"),
        number(chart.zodiac.offset_deg),
    );
    put(
        report,
        &format!("chart-{index}-day-part"),
        wire_key(&chart.day.part),
    );
    put(
        report,
        &format!("chart-{index}-instant"),
        number(chart.instant.get()),
    );
    put(
        report,
        &format!("chart-{index}-day-elapsed"),
        number(chart.day.elapsed),
    );
    put_day(report, &format!("chart-{index}"), &chart.day.day);
    put(
        report,
        &format!("chart-{index}-ghati"),
        chart.timing.ishtakaal.ghati.to_string(),
    );
    put(
        report,
        &format!("chart-{index}-pala"),
        chart.timing.ishtakaal.pala.to_string(),
    );
    put(
        report,
        &format!("chart-{index}-vipala"),
        chart.timing.ishtakaal.vipala.to_string(),
    );
    put(
        report,
        &format!("chart-{index}-hora-number"),
        chart.timing.hora.number.to_string(),
    );
    put(
        report,
        &format!("chart-{index}-hora-lord"),
        chart.timing.hora.lord.full_key().to_owned(),
    );
    one_chart_placements(report, index, chart);
}

/// One chart's grahas and bhavas, which are the bulk of its rows.
fn one_chart_placements(
    report: &mut Report,
    index: usize,
    chart: &teistro_chart::foundation::ChartFoundation,
) {
    // Every graha and every bhava, because a per-chart section that
    // ran the loops the wrong way round would otherwise show as
    // nothing at all.
    for (at, graha) in chart.grahas.iter().enumerate() {
        let key = |what: &str| format!("chart-{index}-graha-{at}{what}");
        put(report, &key(""), graha.graha.full_key().to_owned());
        put(report, &key("-lon"), number(graha.longitude_deg));
        put(report, &key("-lat"), number(graha.latitude_deg));
        put(report, &key("-speed"), number(graha.speed_deg_per_day));
        put(
            report,
            &key("-retro"),
            (graha.speed_deg_per_day < 0.0).to_string(),
        );
        put(report, &key("-house"), graha.house.bhava.to_string());
        put(
            report,
            &key("-house-method"),
            graha.house.method.full_key().to_owned(),
        );
        put(
            report,
            &key("-placement"),
            graha.placement.bhava.to_string(),
        );
    }
    // Uranus, Neptune and Pluto, which the request asks beside the nine.
    for (at, outer) in chart.outer.iter().enumerate() {
        put(
            report,
            &format!("chart-{index}-outer-{at}"),
            format!(
                "{} {} {} {} {} {}",
                outer.graha.full_key(),
                number(outer.longitude_deg),
                number(outer.latitude_deg),
                number(outer.speed_deg_per_day),
                outer.house.bhava,
                outer.placement.bhava
            ),
        );
    }
    // No Lilith, since the test provider places no apogee: the empty
    // section, which `the_lilith` below fills over the built-in sky.
    put(
        report,
        &format!("chart-{index}-lilith"),
        lilith_line(chart.lilith.as_ref()),
    );
    for at in 0..12_usize {
        let Some((madhya, sandhi)) = chart.houses.madhya.get(at).zip(chart.houses.sandhi.get(at))
        else {
            continue;
        };
        put(
            report,
            &format!("chart-{index}-house-{at}-madhya"),
            number(*madhya),
        );
        put(
            report,
            &format!("chart-{index}-house-{at}-sandhi"),
            number(*sandhi),
        );
        if let Some(chalit) = chart.chalit.madhya.get(at) {
            put(
                report,
                &format!("chart-{index}-chalit-{at}-madhya"),
                number(*chalit),
            );
        }
    }
}

/// Every operation this layer declares, listed.
///
/// The other three runners **probe** for each member and print `present`
/// or `missing`, because in those languages an operation that is not
/// there is a `undefined` a reader finds at run time. Here it is a
/// compile error: every one of these is called somewhere in this file or
/// in `crates/sdk/tests/surface.rs`, so an operation removed from the
/// façade takes the runner with it.
///
/// So this section is a **list** and not a probe, and its value is the
/// list: `check-areas`' property *every operation the layer declares is
/// listed by every parity runner* reads these rows against the
/// operations the Node layer wires, so an operation added to one
/// binding and forgotten in the Rust façade is a failed gate. That was
/// the reason the property was written and the reason it names the
/// runners rather than the bindings.
///
/// The rows are pairs, in the shape `check-areas` reads in all four
/// files: the path first and quoted, then what the runner prints for it.
/// Every value here is `present` for the reason above.
///
/// `(root).dispose` is **not** here and cannot be: a `Context` is
/// dropped. Listing it as `missing` would be a disagreement where §6 of
/// `03-design/rust-consumer-surface.md` intends an absence, so
/// `check-areas` carries it as this runner's one allowance.
fn the_surface(report: &mut Report) {
    for (path, state) in [
        ("(root).engine", "present"),
        ("(root).positions", "present"),
        ("(root).profile", "present"),
        ("(root).settings", "present"),
        ("(root).settings_hash", "present"),
        ("(root).settings_json", "present"),
        ("almanac.day", "present"),
        ("almanac.disagreements", "present"),
        ("almanac.digest", "present"),
        ("almanac.festival_calendar", "present"),
        ("almanac.festivals", "present"),
        ("almanac.changes", "present"),
        ("almanac.cells", "present"),
        ("almanac.in_zone", "present"),
        ("almanac.next", "present"),
        ("almanac.sentences", "present"),
        ("almanac.anniversaries", "present"),
        ("almanac.occurrences", "present"),
        ("almanac.festivalPack", "present"),
        ("almanac.of", "present"),
        ("almanac.pakshi", "present"),
        ("almanac.sankalpa", "present"),
        ("almanac.sankalpa_words", "present"),
        ("almanac.ashauch", "present"),
        ("almanac.first_year", "present"),
        ("almanac.navatara", "present"),
        ("almanac.aayadi", "present"),
        ("almanac.published_reasons", "present"),
        ("almanac.published_from_signed", "present"),
        ("almanac.change_pack", "present"),
        ("almanac.load_change_pack", "present"),
        ("almanac.sunrise_pack", "present"),
        ("almanac.load_sunrise_pack", "present"),
        ("calendar.tibetan_year", "present"),
        ("time.load_zones", "present"),
        ("time.zone_database", "present"),
        ("calendar.add", "present"),
        ("calendar.between", "present"),
        ("calendar.convert", "present"),
        ("calendar.in_era", "present"),
        ("calendar.date_of", "present"),
        ("calendar.fixed_of", "present"),
        ("calendar.is_leap", "present"),
        ("calendar.month_length", "present"),
        ("calendar.weekday_of", "present"),
        ("chart.layout", "present"),
        ("chart.found", "present"),
        ("chart.found_many", "present"),
        ("chart.rashifal", "present"),
        ("chart.rashifal_many", "present"),
        ("chart.disagreements", "present"),
        ("chart.mundane", "present"),
        ("chart.relocated", "present"),
        ("chart.astrocartography", "present"),
        ("engine.call", "present"),
        ("engine.call_json", "present"),
        ("engine.manifest", "present"),
        ("engine.manifest_json", "present"),
        ("engine.names", "present"),
        ("engine.signature", "present"),
        ("frame.canonical", "present"),
        ("frame.pack", "present"),
        ("frame.unpack", "present"),
        ("geo.list", "present"),
        ("geo.load", "present"),
        ("geo.names", "present"),
        ("geo.place", "present"),
        ("geo.resolve", "present"),
        ("geo.reverse", "present"),
        ("geo.search", "present"),
        ("intl.entity", "present"),
        ("intl.has", "present"),
        ("intl.load_pack", "present"),
        ("intl.locale", "present"),
        ("intl.messages", "present"),
        ("intl.render", "present"),
        ("intl.transliterate", "present"),
        ("keys.id", "present"),
        ("keys.name", "present"),
        ("matching.band", "present"),
        ("matching.naam", "present"),
        ("naming.check", "present"),
        ("naming.load", "present"),
        ("naming.of", "present"),
        ("naming.read", "present"),
        ("naming.suggest", "present"),
        ("naming.syllables", "present"),
        ("numerology.profile", "present"),
        ("research.compare", "present"),
        ("research.counts", "present"),
        ("research.expected", "present"),
        ("research.timed", "present"),
        ("time.civil_of", "present"),
        ("time.convert", "present"),
        ("time.delta_t", "present"),
        ("time.resolve", "present"),
    ] {
        put(report, &format!("surface.{path}"), state.to_owned());
    }
}

/// What a consumer knows without asking the library, which in Rust is
/// the versions and the default.
///
/// The other three read these off the boundary; here they are
/// **constants**, because Cargo resolved the graph and a `const` is what
/// a resolved graph looks like. `abi` and the `build-*` keys have no
/// counterpart at all and §6 says why.
fn the_constants(report: &mut Report) {
    put(report, "sdk", String::from(env!("CARGO_PKG_VERSION")));
    put(
        report,
        "catalogue-version",
        teistro::catalogue::SCHEMA_VERSION.to_string(),
    );
    put(
        report,
        "default-profile",
        teistro::settings::DEFAULT_PROFILE.to_owned(),
    );
}

/// A chart founded on a classical astronomy: the Surya Siddhanta by
/// name, the text's zodiac, places, Lagna and day
/// (`docs/03-design/classical-chart.md`), which every binding reaches
/// through the selector and must read back alike, deviation and all.
fn a_classical_chart(report: &mut Report, place: &Place, offset: UtcOffset) {
    let classical = Context::builder()
        .profile("surya-siddhanta")
        .ephemeris([Ephemeris::SuryaSiddhanta])
        .build()
        .expect("a context over the text");
    let text = classical
        .chart()
        .found(
            JulianDay::<Utc>::literal(2_447_995.489_583_333_5),
            place,
            offset,
            ChartKind::Natal,
        )
        .expect("the text founds a chart at Kathmandu");
    put(report, "classical-steps", text.value.steps.join(","));
    put(report, "classical-lagna", number(text.value.lagna_deg));
    put(
        report,
        "classical-sunrise",
        number(text.value.day.day.sunrise.get()),
    );
    let deviation = text
        .provenance
        .deviation
        .expect("a classical chart deviates");
    put(
        report,
        "classical-deviation",
        format!("{}: {}", deviation.model, deviation.detail),
    );
    for (at, graha) in text.value.grahas.iter().enumerate() {
        put(
            report,
            &format!("classical-graha-{at}-lon"),
            number(graha.longitude_deg),
        );
    }
}

/// The chart the **topocentric** profile founds, as the report prints
/// it.
///
/// `nepali-drik` is topocentric — inherited from the baseline engine,
/// and what every recorded chart in the corpus is. Until the
/// completion's centre step this could not found a chart at all, and the
/// refusal was what the bindings compared. Now the chart is, which is
/// the stronger comparison: the step runs per body, per instant, inside
/// the library, so four bindings agreeing on its output is four
/// bindings agreeing on the whole of it.
fn a_topocentric_chart(report: &mut Report, sdk: &Context, place: &Place, offset: UtcOffset) {
    let placed = sdk
        .chart()
        .found(
            JulianDay::<Utc>::literal(2_451_545.0),
            place,
            offset,
            ChartKind::Natal,
        )
        .expect("the test provider under a topocentric profile");
    put(report, "chart-under-topocentric", String::from("founded"));
    put(report, "topocentric-steps", placed.value.steps.join(","));
    put(report, "topocentric-lagna", number(placed.value.lagna_deg));
    for (at, graha) in placed.value.grahas.iter().enumerate() {
        put(
            report,
            &format!("topocentric-graha-{at}"),
            graha.graha.full_key().to_owned(),
        );
        put(
            report,
            &format!("topocentric-graha-{at}-lon"),
            number(graha.longitude_deg),
        );
        put(
            report,
            &format!("topocentric-graha-{at}-lat"),
            number(graha.latitude_deg),
        );
        put(
            report,
            &format!("topocentric-graha-{at}-speed"),
            number(graha.speed_deg_per_day),
        );
    }
}

/// A chart founded under the geocentric profile, as the report prints
/// it.
///
/// Everything here runs on `parashari-classical`, which is geocentric,
/// so the two centres are both exercised -- the same reason the other
/// three runners build a second context.
fn charts(report: &mut Report) -> (Context, Place, UtcOffset) {
    let geo = the_geo_context();
    put(report, "geo-profile", geo.profile().to_owned());
    put(report, "geo-settings-hash", geo.settings_hash().to_string());

    let place = Place::new(
        Latitude::try_new(27.7172).expect("a latitude"),
        Longitude::try_new(85.324).expect("a longitude"),
        Altitude::try_new(1400.0).expect("an altitude"),
    );
    let offset = UtcOffset::try_from_seconds(20700).expect("+05:45");
    // Two instants, so a per-chart section that ran charts-outermost the
    // wrong way round shows as the second chart's values in the first's
    // place rather than as nothing at all.
    let instants = [
        JulianDay::<Utc>::literal(2_460_482.5),
        JulianDay::<Utc>::literal(2_460_600.25),
    ];
    let asked = the_chart_request(place, offset, &geo);
    // The foundation alone, as the boundary founds a progressed chart.
    let bare = ChartRequest::at(place, offset).with_kind(ChartKind::Natal);
    // The text-written rules and the longevity readings, the spans read as
    // *Jataka Parijata* reads them, as the other three ask for them, so the
    // four agree on what every chart answers by rule and how it was asked.
    let rules = teistro::RuleRequest::shipped([teistro::ShippedRules::Nabhasas])
        .with_ayurdaya(teistro::rules::longevity::AyurdayaRules::PARIJATA)
        .rule_set()
        .expect("a valid set");
    let answered = geo
        .chart()
        .readings_with_rules(&instants, &asked, &rules)
        .expect("the test provider");
    let own: Vec<teistro::Hash> = answered.value.iter().map(teistro::content_hash).collect();
    let (documents, by_rule): (Vec<_>, Vec<_>) = answered.value.into_iter().unzip();
    let read = Envelope::new(documents, answered.provenance);
    put(
        report,
        "chart-varga-count",
        read.value
            .first()
            .map_or(0, |document| document.vargas.len())
            .to_string(),
    );
    put(
        report,
        "chart-drishti-table",
        read.value
            .first()
            .and_then(|d| d.aspects.as_ref())
            .map_or_else(String::new, |a| a.table().to_owned()),
    );
    the_rules(report, &by_rule);
    the_plans(report, &geo, &read.value, &by_rule);
    for (index, document) in read.value.iter().enumerate() {
        one_document(report, &geo, index, document);
        one_document_beside(report, &geo, index, document, &bare, offset);
        the_dossier(report, &geo, index, document, by_rule.get(index));
    }
    the_partners(report, &geo, &read.value, offset);
    // **One call, as the other three make one.** The foundations are the
    // reading's own, and the provenance below is the reading's too --
    // which is what the blob carries, and what made this row disagree
    // when it was still hashing a separate `found_many`'s envelope.
    let founded = Envelope::new(
        read.value
            .iter()
            .map(|document| document.foundation.clone())
            .collect::<Vec<_>>(),
        read.provenance.clone(),
    );
    put(report, "chart-count", founded.value.len().to_string());
    put(report, "chart-kind", ChartKind::Natal.full_key().to_owned());
    put(report, "chart-place-lat", number(place.latitude.get()));
    put(report, "chart-place-lon", number(place.longitude.get()));
    // The batch's own rows: what the other three read off the blob's
    // header, here read off the first chart, because a batch shares them
    // by construction rather than by a header saying so.
    if let Some(first) = founded.value.first() {
        put(report, "chart-steps", first.steps.join(","));
        put(report, "chart-model-fnv", fnv(&first.day.day.model));
        put(report, "chart-graha-count", first.grahas.len().to_string());
    }
    // The provenance as the boundary seals it: the same canonical JSON,
    // so the same eight hex digits. Not a re-encoding of a decoded
    // envelope -- that was a real disagreement in two bindings once.
    put(
        report,
        "chart-provenance-fnv",
        fnv(&teistro::canonical_json(&founded.provenance)),
    );
    put(
        report,
        "chart-provenance-profile",
        founded.provenance.profile.clone(),
    );
    for (index, chart) in founded.value.iter().enumerate() {
        one_chart(report, index, chart);
    }
    own_hashes(report, "chart", &own);

    // `found` is the batch of one unwrapped, and must agree with the
    // batch -- which is the property the other three assert too.
    let single = geo
        .chart()
        .found(instants[0], &place, offset, ChartKind::Natal)
        .expect("the test provider");
    put(report, "chart-single-lagna", number(single.value.lagna_deg));
    put(
        report,
        "chart-single-agrees",
        founded
            .value
            .first()
            // Bit for bit: `found` is the same computation as the batch
            // of one, so anything but an identical number would mean the
            // convenience had taken a different path.
            .is_some_and(|first| first.lagna_deg.to_bits() == single.value.lagna_deg.to_bits())
            .to_string(),
    );
    (geo, place, offset)
}

/// One chart's divisional charts, as the report prints them.
///
/// The grahas are named from the **foundation's** own list rather than
/// from the divisional chart's, because the two are the same list in the
/// same order and the other three bindings read the name from the
/// foundation's column: a runner that read it from its own section would
/// agree with them and prove less.
/// The context the charts are read under, with what the consumer registers
/// on it: the South Indian layout renamed (`03-design/chart-geometry.md`
/// §7f) and a dasha system of its own, as every runner registers them.
fn the_geo_context() -> Context {
    let mut kerala = teistro::geometry::rows::south_indian();
    kerala.key = String::from("ACME_KERALA");
    Context::builder()
        .profile("parashari-classical")
        .locale("ne-Deva-NP")
        .ephemeris([Ephemeris::Test])
        .layout(kerala)
        .dasha_system(parity_dasha())
        .build()
        .expect("a shipped profile")
}

/// The dasha system of the consumer's own every runner registers: a
/// backward count, a two-nakshatra window, an offset, a savana year and a
/// depth of two, so each field a definition may set crosses
/// (`03-design/dasha-kernels.md`).
/// How many annual charts the parity report prints for each chart.
/// Twelve is enough for the three readings to separate visibly and short
/// enough to keep the report a report.
const PARITY_YEARS: u16 = 12;

const PARITY_DASHA: &str = r#"{"kernel":"UDU","key":"ACME_PARITY","sources":["the parity scenario"],"lords":[{"graha":"SUN","years":5},{"graha":"MOON","years":10},{"graha":"MARS","years":7},{"graha":"MERCURY","years":12}],"reference":"MULA","count":"TO_REFERENCE","span":2,"offset":1,"repeats":true,"year_length":"SAVANA_360","depth":2}"#;

fn parity_dasha() -> teistro::dasha::UduDefinition {
    serde_json::from_str(PARITY_DASHA).expect("the parity definition")
}

/// The request every runner makes: two divisional charts, six dashas (one
/// a time lord of each Hellenistic kernel, one the consumer's own), four
/// drawings and every section.
fn the_chart_request(place: Place, offset: UtcOffset, geo: &Context) -> ChartRequest {
    let kerala = geo
        .keys()
        .id("chart_layout.ACME_KERALA")
        .expect("registered");
    let own = geo
        .keys()
        .id("dasha_system.ACME_PARITY")
        .expect("registered");
    // Two divisional charts asked for, and two rather than one because
    // the layout the other three decode is charts outermost then charts
    // asked for: only two of each can catch a transposed stride.
    ChartRequest::at(place, offset)
        .with_kind(ChartKind::Natal)
        .with_vargas([Varga::D9, Varga::D10])
        .with_dashas([
            DashaSystem::Vimshottari.key_id(),
            DashaSystem::Chara.key_id(),
            DashaSystem::Kalachakra.key_id(),
            DashaSystem::ReleasingFortune.key_id(),
            DashaSystem::Profection.key_id(),
            DashaSystem::Firdaria.key_id(),
            DashaSystem::Decennials.key_id(),
            own,
        ])
        // The other runners' `lots` record sets the rules releasing reads
        // its lots under, so this request carries the same.
        .with_lot_rules(teistro::LotRequest::from_json(LOTS_JSON).expect("a valid request"))
        .with_drawings([
            (ChartLayout::NorthIndian.key_id(), Varga::D1),
            (ChartLayout::SouthIndian.key_id(), Varga::D9),
            (ChartLayout::WesternWheel.key_id(), Varga::D1),
            (kerala, Varga::D9),
        ])
        .with_aspects()
        .with_points()
        .with_houses()
        .with_ashtakavarga()
        .with_vimshopaka()
        .with_vaiseshikamsa()
        .with_dasha_phala()
        .with_jaimini()
        .with_avakahada()
        .with_moment()
        .with_outer_planets()
        .with_shadbala()
        .with_bhava_bala()
        .with_state()
}

/// Every drawing the request named: its layout and chart, and each cell's
/// sign, house, anchors, outline start and the kinds of its steps, and each
/// mark, as the other three print them.
fn the_drawings(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    use teistro::geometry::Point;
    let pair = |point: Point| format!("{},{}", number(point.x), number(point.y));
    for (d, drawing) in document.drawings.iter().enumerate() {
        let key = format!("chart-{index}-drawing-{d}");
        let placed = &drawing.placed;
        put(report, &key, format!("chart_layout.{}", placed.layout));
        put(
            report,
            &format!("{key}-varga"),
            drawing.varga.full_key().to_owned(),
        );
        // Written as SVG in the dark theme, as the other three ask for.
        let svg = sdk
            .chart()
            .svg(document, d, &teistro::render_svg::Theme::dark())
            .unwrap_or_else(|error| format!("refused: {error}"));
        put(report, &format!("{key}-svg"), svg);
        put(
            report,
            &format!("{key}-cells"),
            placed.cells.len().to_string(),
        );
        put(
            report,
            &format!("{key}-frames"),
            placed.frame.len().to_string(),
        );
        put(
            report,
            &format!("{key}-marks"),
            placed.marks.len().to_string(),
        );
        for (c, cell) in placed.cells.iter().enumerate() {
            let at = format!("{key}-cell-{c}");
            put(
                report,
                &format!("{at}-sign"),
                cell.sign.full_key().to_owned(),
            );
            put(report, &format!("{at}-house"), cell.house.to_string());
            put(report, &format!("{at}-lagna"), cell.lagna.to_string());
            put(report, &format!("{at}-ring"), cell.ring.to_string());
            let bodies: Vec<String> = cell.bodies.iter().map(ToString::to_string).collect();
            put(
                report,
                &format!("{at}-bodies"),
                if bodies.is_empty() {
                    String::from("none")
                } else {
                    bodies.join(",")
                },
            );
            put(report, &format!("{at}-label"), pair(cell.label));
            put(report, &format!("{at}-anchor"), pair(cell.anchor));
            put(report, &format!("{at}-start"), pair(cell.outline.start));
            let steps: Vec<String> = cell.outline.segments.iter().map(wire_key).collect();
            put(report, &format!("{at}-steps"), steps.join(","));
        }
        for (m, mark) in placed.marks.iter().enumerate() {
            let at = format!("{key}-mark-{m}");
            put(report, &at, mark.body.to_string());
            put(report, &format!("{at}-at"), pair(mark.at));
            put(report, &format!("{at}-lon"), number(mark.longitude_deg));
        }
    }
}

fn one_varga_chart(report: &mut Report, index: usize, document: &teistro::Document) {
    for (at, varga) in document.vargas.iter().enumerate() {
        let key = |what: &str| format!("chart-{index}-varga-{at}{what}");
        put(
            report,
            &key(""),
            varga
                .axis
                .grahas
                .varga
                .map_or_else(|| String::from("none"), |v| v.full_key().to_owned()),
        );
        put(
            report,
            &key("-lagna-rashi"),
            varga.lagna.rashi.full_key().to_owned(),
        );
        put(report, &key("-lagna-part"), varga.lagna.part.to_string());
        put(
            report,
            &key("-lagna-sign"),
            varga.lagna.sign.full_key().to_owned(),
        );
        for (j, placed) in varga.grahas.iter().enumerate() {
            let row = |what: &str| format!("chart-{index}-varga-{at}-graha-{j}{what}");
            put(
                report,
                &row(""),
                document
                    .foundation
                    .grahas
                    .get(j)
                    .map_or_else(|| String::from("none"), |g| g.graha.full_key().to_owned()),
            );
            put(
                report,
                &row("-rashi"),
                placed.at.rashi.full_key().to_owned(),
            );
            put(report, &row("-part"), placed.at.part.to_string());
            put(report, &row("-sign"), placed.at.sign.full_key().to_owned());
        }
    }
}

/// A graha's Sayanadi as the runners spell it: the state, then its five
/// sub-states, or `none`.
fn sayanadi(sayanadi: Option<teistro::Sayanadi>) -> String {
    sayanadi.map_or_else(
        || String::from("none"),
        |s| {
            let cheshtas: Vec<&str> = s.cheshtas.iter().map(|c| c.full_key()).collect();
            format!("{} {}", s.avastha.full_key(), cheshtas.join(","))
        },
    )
}

/// A graha's three verse-defined states, each `none` where the chart has
/// no answer for the body.
fn verse_states(report: &mut Report, key: &str, state: &teistro::GrahaState) {
    let answer =
        |held: Option<bool>| held.map_or_else(|| String::from("none"), |held| held.to_string());
    put(
        report,
        &format!("{key}-pushkara-navamsha"),
        answer(state.pushkara_navamsha),
    );
    put(
        report,
        &format!("{key}-pushkara-bhaga"),
        answer(state.pushkara_bhaga),
    );
    put(
        report,
        &format!("{key}-marana-karaka-sthana"),
        answer(state.marana_karaka_sthana),
    );
}

/// One chart's planetary states, as the report prints them.
fn the_states(report: &mut Report, index: usize, document: &teistro::Document) {
    let Some(states) = document.state.as_ref() else {
        return;
    };
    let members = |set: &[teistro::catalogue::AvasthaLajjitadi]| {
        if set.is_empty() {
            String::from("none")
        } else {
            set.iter()
                .map(|m| m.full_key().to_owned())
                .collect::<Vec<_>>()
                .join(",")
        }
    };
    let or_none = |value: Option<f64>| value.map_or_else(|| String::from("none"), number);
    for (at, state) in states.iter().enumerate() {
        let key = |what: &str| format!("chart-{index}-state-{at}{what}");
        put(report, &key(""), state.graha.full_key().to_owned());
        put(report, &key("-sign"), state.sign.full_key().to_owned());
        put(report, &key("-house"), state.house.to_string());
        put(
            report,
            &key("-dignity"),
            state.dignity.full_key().to_owned(),
        );
        put(
            report,
            &key("-natural"),
            state.friendship.natural.full_key().to_owned(),
        );
        put(
            report,
            &key("-compound"),
            state.friendship.compound.full_key().to_owned(),
        );
        put(
            report,
            &key("-dispositor"),
            state
                .friendship
                .dispositor
                .map_or_else(|| String::from("none"), |g| g.full_key().to_owned()),
        );
        put(
            report,
            &key("-burning"),
            wire_key(&state.combustion.burning),
        );
        put(
            report,
            &key("-from-sun"),
            or_none(state.combustion.from_sun_deg),
        );
        put(
            report,
            &key("-orb"),
            or_none(state.combustion.orbs.map(|o| o.orb_deg)),
        );
        put(report, &key("-age"), state.age.full_key().to_owned());
        put(
            report,
            &key("-wakefulness"),
            state.wakefulness.full_key().to_owned(),
        );
        put(
            report,
            &key("-deeptadi"),
            state
                .deeptadi
                .map_or_else(|| String::from("none"), |d| d.full_key().to_owned()),
        );
        put(report, &key("-holding"), members(&state.lajjitadi.holding));
        put(
            report,
            &key("-undecided"),
            members(&state.lajjitadi.undecided),
        );
        put(
            report,
            &key("-war"),
            state.war.map_or_else(
                || String::from("none"),
                |w| format!("{}:{}", w.opponent.full_key(), w.is_winner),
            ),
        );
        put(report, &key("-sayanadi"), sayanadi(state.sayanadi));
        verse_states(report, &key(""), state);
        put(
            report,
            &key("-sign-edge"),
            number(state.boundaries.sign_deg),
        );
    }
}

/// One chart's bhavas as the houses service reads them.
fn the_bhavas(report: &mut Report, index: usize, document: &teistro::Document) {
    let Some(houses) = document.houses.as_ref() else {
        return;
    };
    for number in 1..=12_u8 {
        let Some(bhava) = houses.bhava(number) else {
            continue;
        };
        let key = |what: &str| format!("chart-{index}-bhava-{number}{what}");
        put(report, &key("-sign"), bhava.sign.full_key().to_owned());
        put(report, &key("-lord"), bhava.lord.full_key().to_owned());
        put(report, &key("-quadrant"), wire_key(&bhava.quadrant));
    }
}

/// One chart's derived points, as the report prints them.
/// The annual charts a birth opens: the Sun's returns to where it stood,
/// under all three readings, as the other three runners print them.
///
/// All three, because the point of naming a reading is that a consumer can
/// ask for the one they mean — and a reading that crossed as another would
/// be invisible in a report that only ever printed the default.
///
/// Each reading also asks the sixteen yogas, the sahams and the annual
/// dashas a different way, so every way crosses: every matter, saham and
/// annual dasha under the sources' readings; every matter under Tambira's
/// "some authorities", every saham under each rival rule and every annual
/// dasha under a rival clock, balance and birth period, three levels
/// deep; and none of them at all.
fn the_praveshas(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let either = teistro::YogaRules {
        tambira: teistro::TambiraMover::EitherLord,
        ..teistro::YogaRules::default()
    };
    let rivals = teistro::SahamRules {
        add_sign: teistro::AddSign::Signs,
        houses: teistro::HousePoints::Equal,
        roga: teistro::RogaReading::Saturn,
    };
    let rival_dashas = teistro::AnnualDashaRules {
        clock: teistro::YearClock::Even,
        balance: teistro::MuddaBalance::EntryMoon,
        birth_period: teistro::settings::BirthPeriod::Elapsed,
        depth: teistro::quantity::Depth::try_new(3).expect("three levels"),
        ..teistro::AnnualDashaRules::default()
    };
    for (reading, asked) in [
        (
            teistro::VarshaReading::Sidereal,
            Asked {
                matters: Some(teistro::YogaRules::default()),
                sahams: Some(teistro::SahamRules::default()),
                dashas: Some(teistro::AnnualDashaRules::default()),
            },
        ),
        (
            teistro::VarshaReading::Tropical,
            Asked {
                matters: Some(either),
                sahams: Some(rivals),
                dashas: Some(rival_dashas),
            },
        ),
        (teistro::VarshaReading::Mean, Asked::default()),
    ] {
        let name = wire_key(&reading);
        let Ok(years) = sdk.chart().praveshas(document, reading, PARITY_YEARS) else {
            continue;
        };
        let key = |what: &str| format!("chart-{index}-varsha-{name}{what}");
        put(report, &key("-count"), years.len().to_string());
        the_natal_sahams(report, sdk, document, &key, asked.sahams);
        for one in &years {
            the_year(report, sdk, document, &key, one, asked);
        }
    }
}

/// What one reading asks of each year beside its chart, each under its
/// rules; none, not asked.
#[derive(Clone, Copy, Default)]
struct Asked {
    matters: Option<teistro::YogaRules>,
    sahams: Option<teistro::SahamRules>,
    dashas: Option<teistro::AnnualDashaRules>,
}

/// One year's Muntha, or false when there is none to read and so no year.
///
/// The Muntha is progressed by the year's own count and by nothing the
/// reading decides, so recording it under each of the three holds that
/// independence across all four runners as well as holding the bindings
/// to one another.
fn the_muntha(
    report: &mut Report,
    sdk: &Context,
    document: &teistro::Document,
    key: &dyn Fn(&str) -> String,
    one: &teistro::Pravesha,
) -> bool {
    let Ok(muntha) = sdk
        .chart()
        .muntha(document, one.year, teistro::MunthaDegree::default())
    else {
        return false;
    };
    put(
        report,
        &key(&format!("-{}-muntha", one.year)),
        muntha.sign.full_key().to_owned(),
    );
    put(
        report,
        &key(&format!("-{}-muntha-lord", one.year)),
        muntha.lord.full_key().to_owned(),
    );
    put(
        report,
        &key(&format!("-{}-muntha-deg", one.year)),
        number(muntha.longitude_deg),
    );
    true
}

/// One year of one reading: its instant, its Muntha, its own chart at the
/// birthplace, that chart's office-bearers and the lord of the year with
/// every claim it was chosen over.
fn the_year(
    report: &mut Report,
    sdk: &Context,
    document: &teistro::Document,
    key: &dyn Fn(&str) -> String,
    one: &teistro::Pravesha,
    asked: Asked,
) {
    put(
        report,
        &key(&format!("-{}", one.year)),
        number(one.at.get()),
    );
    if !the_muntha(report, sdk, document, key, one) {
        return;
    }
    // The year's own chart at the birthplace, as `"place":"birth"`
    // founds it at the boundary, and its office-bearers.
    let at_birth = ChartRequest::at(
        document.foundation.place,
        UtcOffset::try_from_seconds(20700).expect("+05:45"),
    );
    let Ok(annual) = sdk.chart().reading(one.at, &at_birth) else {
        return;
    };
    let Ok(bearers) = sdk
        .chart()
        .office_bearers(document, &annual.value, one.year)
    else {
        return;
    };
    put(
        report,
        &key(&format!("-{}-annual-lagna", one.year)),
        number(annual.value.foundation.lagna_deg),
    );
    put(
        report,
        &key(&format!("-{}-annual-by-day", one.year)),
        bearers.by_day.to_string(),
    );
    put(
        report,
        &key(&format!("-{}-annual-bearers", one.year)),
        teistro::Office::ALL
            .map(|office| bearers.holder(office).full_key())
            .join(" "),
    );
    // The lord of that year, and the reckoning it came out of.
    let Ok(lord) = sdk.chart().varshesha(
        document,
        &annual.value,
        one.year,
        teistro::VarsheshaRules::default(),
    ) else {
        return;
    };
    put(
        report,
        &key(&format!("-{}-year-lord", one.year)),
        lord.graha.full_key().to_owned(),
    );
    put(
        report,
        &key(&format!("-{}-year-lord-chosen", one.year)),
        wire_key(&lord.chosen),
    );
    put(
        report,
        &key(&format!("-{}-year-lord-bala", one.year)),
        lord.vishwa.to_string(),
    );
    the_yogas(report, sdk, &annual.value, key, one);
    the_matters(report, sdk, &annual.value, key, one, asked.matters);
    the_sahams(
        report,
        sdk,
        &annual.value,
        key,
        one,
        asked.sahams,
        lord.graha,
    );
    the_harsha(report, sdk, &annual.value, key, one);
    the_annual_dashas(
        report,
        sdk,
        (document, &annual.value),
        key,
        one,
        asked.dashas,
    );
    put(
        report,
        &key(&format!("-{}-year-claims", one.year)),
        lord.claims
            .iter()
            .map(|claim| {
                format!(
                    "{}:{}:{}:{}",
                    claim.graha.full_key(),
                    claim.vishwa,
                    claim.portfolios,
                    claim.aspects_lagna
                )
            })
            .collect::<Vec<String>>()
            .join(" "),
    );
}

/// Every saham of one year's chart under one set of rules, when the
/// reading asked for them, with its strength under the year's lord.
fn the_sahams(
    report: &mut Report,
    sdk: &Context,
    annual: &teistro::Document,
    key: &dyn Fn(&str) -> String,
    one: &teistro::Pravesha,
    rules: Option<teistro::SahamRules>,
    year_lord: teistro::catalogue::Graha,
) {
    let Some(rules) = rules else {
        return;
    };
    let Ok(read) = sdk.chart().saham_strength_with_rules(
        annual,
        &teistro::Saham::ALL,
        Some(year_lord),
        teistro::SahamStrengthRules {
            sahams: rules,
            ..teistro::SahamStrengthRules::default()
        },
    ) else {
        return;
    };
    for point in &read {
        put(
            report,
            &key(&format!("-{}-saham-{}", one.year, wire_key(&point.saham))),
            saham_said(point),
        );
    }
}

/// A birth's own sahams under one set of rules, when the reading asked
/// for them: the same line a year's saham prints.
fn the_natal_sahams(
    report: &mut Report,
    sdk: &Context,
    birth: &teistro::Document,
    key: &dyn Fn(&str) -> String,
    rules: Option<teistro::SahamRules>,
) {
    let Some(rules) = rules else {
        return;
    };
    let Ok(read) = sdk.chart().saham_strength_with_rules(
        birth,
        &teistro::Saham::ALL,
        None,
        teistro::SahamStrengthRules {
            sahams: rules,
            ..teistro::SahamStrengthRules::default()
        },
    ) else {
        return;
    };
    for point in &read {
        put(
            report,
            &key(&format!("-natal-saham-{}", wire_key(&point.saham))),
            saham_said(point),
        );
    }
}

/// Every annual dasha of one year under one set of rules, when the
/// reading asked for them: its seed, ring and year on one line and its
/// periods on another, each as text so the four runners round alike.
fn the_annual_dashas(
    report: &mut Report,
    sdk: &Context,
    (natal, annual): (&teistro::Document, &teistro::Document),
    key: &dyn Fn(&str) -> String,
    one: &teistro::Pravesha,
    rules: Option<teistro::AnnualDashaRules>,
) {
    let Some(rules) = rules else {
        return;
    };
    let Ok(dashas) = sdk.chart().annual_dashas(
        natal,
        annual,
        one.year,
        &teistro::tajika::ANNUAL_DASHAS,
        rules,
    ) else {
        return;
    };
    for dasha in &dashas {
        let at = key(&format!("-{}-dasha-{}", one.year, dasha.system.full_key()));
        let ring = &dasha.ring;
        let shares: Vec<String> = ring
            .ring
            .iter()
            .map(|share| {
                format!(
                    "{}/{}/{:.3}",
                    share.lord.full_key(),
                    share.sign.map_or("-", |sign| sign.full_key()),
                    share.weight
                )
            })
            .collect();
        put(
            report,
            &at,
            format!(
                "{} {} {} {:.9} {:.9} | {}",
                dasha.seed.map_or("-", |seed| seed.full_key()),
                ring.first,
                ring.remaining
                    .map_or_else(|| String::from("null"), |left| format!("{left:.9}")),
                dasha.year.from.get(),
                dasha.year.to.get(),
                shares.join(" "),
            ),
        );
        let periods: Vec<String> = dasha
            .periods
            .iter()
            .map(|period| {
                format!(
                    "{}:{}:{}:{:.9}:{:.9}",
                    period.path,
                    period.lord.full_key(),
                    period.sign.map_or("-", |sign| sign.full_key()),
                    period.interval.from.get(),
                    period.interval.to.get(),
                )
            })
            .collect();
        put(report, &format!("{at}-periods"), periods.join(" "));
    }
}

/// One year's Harsha bala, the seven in the catalogue's order.
fn the_harsha(
    report: &mut Report,
    sdk: &Context,
    annual: &teistro::Document,
    key: &dyn Fn(&str) -> String,
    one: &teistro::Pravesha,
) {
    let Ok(seven) = sdk.chart().harsha(annual) else {
        return;
    };
    let said: Vec<String> = seven
        .iter()
        .map(|h| {
            format!(
                "{}:{}:{}{}{}{}:{}:{}",
                h.graha.full_key(),
                h.house.get(),
                u8::from(h.sthana),
                u8::from(h.uchcha_swakshetra),
                u8::from(h.stri_purusha),
                u8::from(h.dina_ratri),
                h.total.units(),
                wire_key(&h.grade),
            )
        })
        .collect();
    put(
        report,
        &key(&format!("-{}-harsha", one.year)),
        said.join(" "),
    );
}

/// A member as every binding keys it, which is serde's own spelling: a
/// unit variant's string, or a tagged one's `kind` (`LEAP_SECONDS`,
/// `TABULAR`).
/// The instants every runner reads the transits at, counted from the Moon.
const GOCHAR_INSTANTS: [f64; 2] = [2_460_676.5, 2_460_736.5];

/// The transits as the other three print them: each reading's instant,
/// reference and node readings, and each graha's transit, house, vedha,
/// obstructors, verdict and fruition.
fn the_gochar(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let asked = teistro::GocharRequest::over(
        GOCHAR_INSTANTS.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal),
    )
    .with_ashtakavarga();
    let readings = sdk
        .chart()
        .gochar(document, &asked)
        .expect("the test provider")
        .value;
    for (at, (reading, instant)) in readings.iter().zip(GOCHAR_INSTANTS).enumerate() {
        put(
            report,
            &format!("chart-{index}-gochar-{at}"),
            format!(
                "{} {} {} {} {} {}",
                number(instant),
                wire_key(&reading.reference.from),
                reading.reference.sign.full_key(),
                wire_key(&reading.rules.node_vedha),
                wire_key(&reading.rules.node_obstruction),
                wire_key(&reading.rules.ashtakavarga_good_from),
            ),
        );
        for (k, judged) in reading.ashtakavarga.iter().flatten().enumerate() {
            put(
                report,
                &format!("chart-{index}-gochar-{at}-av-{k}"),
                format!(
                    "{} {} {} {} {} {} {} {}",
                    judged.graha.full_key(),
                    judged.bindus,
                    judged.good,
                    judged.kakshya.index,
                    wire_key(&judged.kakshya.lord),
                    judged.kakshya_bindu,
                    judged.sarva,
                    wire_key(&judged.sarva_standing),
                ),
            );
        }
        for (g, read) in reading.grahas.iter().enumerate() {
            let by: Vec<&str> = read.obstructed_by.iter().map(|g| g.full_key()).collect();
            put(
                report,
                &format!("chart-{index}-gochar-{at}-{g}"),
                format!(
                    "{} {} {} {} {} {} {} {} {} {}",
                    read.graha.full_key(),
                    read.transit.sign.full_key(),
                    number(read.transit.degrees),
                    read.house,
                    read.good_house,
                    read.vedha_house
                        .map_or_else(|| "-".to_owned(), |h| h.to_string()),
                    if by.is_empty() {
                        "-".to_owned()
                    } else {
                        by.join(",")
                    },
                    wire_key(&read.verdict),
                    wire_key(&read.fruition),
                    read.fruitful_now,
                ),
            );
        }
    }
}

/// Everything one chart of the batch prints, in the order the other three
/// print it.
/// What a chart answers beside its own sections: the Western readings,
/// which a progression needs the bare foundation for, and the
/// rectification, which reads the request's clock.
fn one_document_beside(
    report: &mut Report,
    geo: &Context,
    index: usize,
    document: &teistro::Document,
    bare: &ChartRequest,
    offset: UtcOffset,
) {
    the_progressions(report, geo, index, document, bare);
    the_masa_pravesha(report, geo, index, document, offset);
    the_western_aspects(report, geo, index, document);
    the_western_configurations(report, geo, index, document);
    the_parallels(report, geo, index, document);
    the_antiscia(report, geo, index, document);
    the_western_houses(report, geo, index, document);
    the_harmonic(report, geo, index, document);
    the_midpoints(report, geo, index, document);
    the_rectification(report, geo, index, document, offset);
}

fn one_document(report: &mut Report, geo: &Context, index: usize, document: &teistro::Document) {
    the_drawings(report, geo, index, document);
    one_varga_chart(report, index, document);
    the_states(report, index, document);
    the_bhavas(report, index, document);
    the_points(report, index, document);
    the_drishti(report, index, document);
    the_strength(report, index, document);
    the_dashas(report, geo, index, document);
    the_praveshas(report, geo, index, document);
    the_gochar(report, geo, index, document);
    the_hits(report, geo, index, document);
    the_sade_sati(report, geo, index, document);
    the_kp(report, geo, index, document);
    the_dignities(report, geo, index, document);
    the_fortitudes(report, geo, index, document);
    the_lots(report, geo, index, document);
    the_considerations(report, geo, index, document);
    the_perfection(report, geo, index, document);
    the_prashna(report, geo, index, document);
    the_remedies(report, geo, index, document);
    the_lalkitab(report, geo, index, document);
    the_sarvatobhadra(report, geo, index, document);
    the_tithi_pravesha(report, geo, index, document);
}

/// The prashna every runner asks for: the seventh house, a querent's
/// number, the baseline's points beside the texts' clauses, and the
/// Bhuvanapradipa's grades by Tajika aspect.
const PRASHNA_JSON: &str = r#"{"question":{"house":7,"number":14,"tense":"FUTURE"},"rules":{"score":"BASELINE","graded":"TAJIKA"}}"#;

/// A prashna as the other three print it: the rules and the answers in
/// one row, then each clause, the timing, the unspoken question, the
/// Moon's weaknesses, the baseline's points and the Tajika links as a
/// year's matter.
fn the_prashna(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let asked = teistro::PrashnaRequest::from_json(PRASHNA_JSON).expect("a valid request");
    let read = sdk
        .chart()
        .prashna(document, &asked)
        .expect("the test provider");
    let key = |what: &str| format!("chart-{index}-prashna{what}");
    let rules = &read.rules;
    put(
        report,
        &key(""),
        format!(
            "{} {} {} {} {} {} {} {}",
            wire_key(&rules.pisces),
            wire_key(&rules.timing),
            wire_key(&rules.mook),
            wire_key(&rules.moon.kshina),
            wire_key(&rules.score),
            wire_key(&read.verdict.outcome),
            wire_key(&read.change),
            read.number_sign.map_or("-", |sign| sign.full_key())
        ),
    );
    for (k, clause) in read.verdict.clauses.iter().enumerate() {
        put(
            report,
            &key(&format!("-clause-{k}")),
            format!(
                "{} {} {}",
                wire_key(&clause.kind),
                graha_or_dash(clause.graha),
                wire_key(&clause.favour)
            ),
        );
    }
    let timing = &read.timing;
    put(
        report,
        &key("-timing"),
        format!(
            "{} {} {} {} {} {} {} {}",
            wire_key(&timing.rule),
            timing.graha.full_key(),
            timing.tie,
            timing.count,
            timing.multiplier,
            timing
                .amount
                .map_or_else(|| String::from("-"), |amount| amount.to_string()),
            wire_key(&timing.unit),
            full_keys(&timing.between)
        ),
    );
    let mook = &read.mook;
    put(
        report,
        &key("-mook"),
        format!(
            "{} {} {} {} {} {}",
            wire_key(&mook.rule),
            mook.graha.full_key(),
            mook.tie,
            mook.house,
            mook.person
                .map_or_else(|| String::from("-"), |person| wire_key(&person)),
            wire_key(&mook.thought)
        ),
    );
    put(
        report,
        &key("-moon"),
        dashed(read.moon.clauses.iter().map(wire_key)),
    );
    prashna_beside(report, &key, &read);
}

/// What a prashna carries beside the texts' clauses: the baseline's
/// points, the Tajika links as a year's matter with their states, what
/// they say of the matter with a Kamboola's grade, and the lagnesha's
/// yogas as time.
fn prashna_beside(
    report: &mut Report,
    key: &dyn Fn(&str) -> String,
    read: &teistro::prashna::Prashna,
) {
    if let Some(score) = &read.score {
        put(
            report,
            &key("-score"),
            format!(
                "{} {} {} {} {}",
                score.points,
                wire_key(&score.answer),
                score.void,
                graha_or_dash(score.applying_to),
                dashed(score.factors.iter().map(|factor| format!(
                    "{}:{}",
                    wire_key(&factor.kind),
                    factor.points
                )))
            ),
        );
    }
    if let Some(links) = &read.links {
        let at = |what: &str| key(&format!("-links{what}"));
        matter_said(report, &at, links);
        if let Some(states) = &links.states {
            put(
                report,
                &at("-states"),
                format!(
                    "R:{} C:{}",
                    full_keys(&states.retrograde),
                    full_keys(&states.combust)
                ),
            );
        }
    }
    prashna_link(report, key, read);
}

/// The office rules, the link and its Kamboola's grade, and the tri-kala.
fn prashna_link(
    report: &mut Report,
    key: &dyn Fn(&str) -> String,
    read: &teistro::prashna::Prashna,
) {
    let offices = &read.rules.offices;
    put(
        report,
        &key("-offices"),
        format!(
            "{} {} {} {}",
            wire_key(&offices.order),
            wire_key(&offices.drekkana),
            wire_key(&offices.enemy),
            wire_key(&offices.hudda)
        ),
    );
    if let Some(link) = &read.link {
        put(
            report,
            &key("-link"),
            format!(
                "{} {} {} {} {} {}",
                wire_key(&link.kind),
                wire_key(&link.meaning),
                link.yoga
                    .map_or_else(|| String::from("-"), |yoga| wire_key(&yoga)),
                graha_or_dash(link.through),
                link.moonless
                    .map_or_else(|| String::from("-"), |moonless| moonless.to_string()),
                dashed(link.samarasimha.iter().map(wire_key))
            ),
        );
        if let Some(grade) = &link.kamboola {
            let office = |one: &teistro::tajika::Offices| {
                format!(
                    "{}:{}:{}",
                    one.graha.full_key(),
                    dashed(one.held.iter().map(wire_key)),
                    wire_key(&one.adhikara)
                )
            };
            put(
                report,
                &key("-kamboola"),
                format!(
                    "{} {} {} {}",
                    grade
                        .pair
                        .map_or_else(|| String::from("-"), |pair| wire_key(&pair)),
                    office(&grade.moon),
                    office(&grade.lagnesha),
                    office(&grade.karyesha)
                ),
            );
        }
    }
    put(
        report,
        &key("-weak"),
        format!(
            "{} {} {}",
            wire_key(&read.rules.weakness.setting),
            wire_key(&read.rules.moon_scope),
            read.weak
                .iter()
                .map(|weak| format!(
                    "{}:{}",
                    weak.graha.full_key(),
                    dashed(weak.clauses.iter().map(wire_key))
                ))
                .collect::<Vec<_>>()
                .join(" ")
        ),
    );
    let time = &read.tri_kala;
    put(
        report,
        &key("-trikala"),
        format!(
            "{} P:{} N:{} F:{}",
            time.lagnesha.full_key(),
            full_keys(&time.past),
            full_keys(&time.present),
            full_keys(&time.future)
        ),
    );
    if let Some(graded) = &read.graded {
        put(
            report,
            &key("-graded"),
            format!(
                "{} {} L:{} B:{} N:{} I:{} {} {} {}",
                wire_key(&graded.rule),
                dashed(graded.grades.iter().map(wire_key)),
                dashed(graded.lords.iter().map(wire_key)),
                full_keys(&graded.on_lagna),
                full_keys(&graded.on_lagnesha),
                full_keys(&graded.ill),
                graded.moon_sees_lagna,
                graded.lagnesha_sees_lagna,
                graded.moon_free
            ),
        );
    }
}

/// The rectification every runner asks for: twenty minutes either side
/// purified, the conception and the circumstances at the chart's
/// instant, and the baseline's cascade over half an hour with a marriage
/// in the fit and an accident held out, and the Svarodaya's runs over
/// twenty minutes either side.
const RECTIFICATION_JSON: &str = r#"{"purify":{"minutes":20},"conception":{},"circumstance":{"facts":{"fatherPresent":false}},"baseline":{"uncertaintyMinutes":30,"sex":"MALE","events":[{"kind":"MARRIAGE","on":2469000.5},{"kind":"ACCIDENT","on":2471000.5,"heldOut":true}]},"svarodaya":{"minutes":20},"sensitivity":{"minutes":20,"dasha":{"at":2469000.5}}}"#;

/// A chart read as a birth time to rectify, as the other three print it:
/// the purifier's runs and the clauses each held, the conception's
/// answers, the circumstances and their weights, and the baseline's
/// interval, stages and best candidate.
fn the_rectification(
    report: &mut Report,
    sdk: &Context,
    index: usize,
    document: &teistro::Document,
    offset: UtcOffset,
) {
    let asked =
        teistro::RectificationRequest::from_json(RECTIFICATION_JSON).expect("a valid request");
    let read = sdk
        .chart()
        .rectification(document, offset, &asked)
        .expect("the test provider");
    let key = |what: &str| format!("chart-{index}-rectification{what}");
    let verdict = |verdict: &teistro::rectification::Verdict| {
        format!(
            "{} {}",
            verdict.pure,
            dashed(verdict.clauses.iter().map(|clause| format!(
                "{}:{}:{}:{}:{}:{}:{}",
                wire_key(&clause.purifier),
                wire_key(&clause.reference),
                clause.sign.full_key(),
                clause.lagna.full_key(),
                clause.house,
                clause.held,
                clause.counted
            )))
        )
    };
    let purified = read.purified.as_ref().expect("asked for");
    put(
        report,
        &key("-purified"),
        format!(
            "{} {} {} {} {}",
            purified.grid.cells,
            number(purified.grid.step_days),
            purified.intervals.len(),
            purified.removed.len(),
            dashed(purified.edges.iter().map(|edge| number(edge.get())))
        ),
    );
    for (k, run) in purified
        .intervals
        .iter()
        .chain(&purified.removed)
        .enumerate()
    {
        put(
            report,
            &key(&format!("-purified-{k}")),
            format!(
                "{} {} {}",
                number(run.from.get()),
                number(run.to.get()),
                verdict(&run.verdict)
            ),
        );
    }
    rectification_conception(
        report,
        &key,
        &verdict,
        read.conception.as_ref().expect("asked for"),
    );
    rectification_circumstance(report, &key, read.circumstance.as_ref().expect("asked for"));
    rectification_baseline(report, &key, read.baseline.as_ref().expect("asked for"));
    rectification_svarodaya(report, &key, read.svarodaya.as_ref().expect("asked for"));
    rectification_sensitivity(report, &key, read.sensitivity.as_ref().expect("asked for"));
}

/// A chart's birth-time sensitivity, as the other runners print it: the
/// span and grid, then each fact as its value and its change either side,
/// a change `at:minutes:to` and a side with none `-`.
fn rectification_sensitivity(
    report: &mut Report,
    key: &dyn Fn(&str) -> String,
    read: &teistro::rectification::sensitivity::Sensitivity,
) {
    use teistro::rectification::sensitivity::{Fact, Pada};
    fn fact<T>(fact: &Fact<T>, spell: &dyn Fn(&T) -> String) -> String {
        let side = |change: Option<&teistro::rectification::sensitivity::Change<T>>| {
            change.map_or_else(
                || String::from("-"),
                |change| {
                    format!(
                        "{}:{}:{}",
                        number(change.at.get()),
                        number(change.minutes),
                        spell(&change.to)
                    )
                },
            )
        };
        format!(
            "{} {} {}",
            spell(&fact.value),
            side(fact.earlier.as_ref()),
            side(fact.later.as_ref())
        )
    }
    let sign = |rashi: &teistro::catalogue::Rashi| rashi.full_key().to_owned();
    let pada = |pada: &Pada| format!("{}/{}", pada.nakshatra.full_key(), pada.pada);
    put(
        report,
        &key("-sensitivity"),
        format!(
            "{} {} {} {} {} {}",
            number(read.birth.get()),
            number(read.span.from.get()),
            number(read.span.to.get()),
            number(read.precision_seconds),
            read.grid.cells,
            number(read.grid.step_days)
        ),
    );
    put(
        report,
        &key("-sensitivity-lagna-sign"),
        fact(&read.lagna_sign, &sign),
    );
    put(
        report,
        &key("-sensitivity-lagna-pada"),
        fact(&read.lagna_pada, &pada),
    );
    put(
        report,
        &key("-sensitivity-moon-pada"),
        fact(&read.moon_pada, &pada),
    );
    for one in &read.vargas {
        put(
            report,
            &key(&format!("-sensitivity-{}", one.varga.full_key())),
            fact(&one.lagna, &sign),
        );
    }
    if let Some(dasha) = &read.dasha {
        let lords = |lords: &Vec<Graha>| dashed(lords.iter().map(|g| g.full_key().to_owned()));
        put(
            report,
            &key("-sensitivity-dasha"),
            format!(
                "{} {} {}",
                number(dasha.at.get()),
                dasha.system.full_key(),
                fact(&dasha.lords, &lords)
            ),
        );
    }
    for cusp in &read.cusps {
        put(
            report,
            &key(&format!("-sensitivity-cusp-{}", cusp.house)),
            fact(&cusp.sign, &sign),
        );
    }
}

/// The conception reports at a chart's instant, as the other three print
/// them.
fn rectification_conception(
    report: &mut Report,
    key: &dyn Fn(&str) -> String,
    verdict: &dyn Fn(&teistro::rectification::Verdict) -> String,
    conception: &teistro::rectification::Conception,
) {
    let pranapada = &conception.pranapada_house;
    let nisheka = &conception.nisheka;
    let written = &nisheka.count.span.written;
    put(
        report,
        &key("-conception"),
        format!(
            "{} {} {} {} {}:{}:{}:{} {} {}",
            number(conception.birth.get()),
            pranapada.house,
            pranapada.auspicious,
            number(nisheka.count.instant.get()),
            written.months,
            written.days,
            written.ghatis,
            written.palas,
            number(nisheka.lagna_deg),
            verdict(&nisheka.verdict)
        ),
    );
    let moon = &conception.moon;
    let nakshatra = |nakshatra: Option<teistro::catalogue::Nakshatra>| {
        nakshatra.map_or("-", |nakshatra| nakshatra.full_key())
    };
    put(
        report,
        &key("-conception-moon"),
        format!(
            "{} {} {} {} {} {} {} {} {} {} {} {} {} {}",
            moon.predicted.dvadashamsha,
            moon.predicted.sign.full_key(),
            nakshatra(moon.predicted.nakshatra),
            moon.moon_sign.full_key(),
            nakshatra(moon.moon_nakshatra),
            moon.sign_agrees,
            moon.nakshatra_agrees
                .map_or_else(|| String::from("-"), |agrees| agrees.to_string()),
            moon.rising.full_key(),
            wire_key(&moon.predicted_part),
            moon.born_by_day,
            moon.part_agrees,
            number(moon.risen_fraction),
            number(moon.elapsed_fraction),
            number(conception.pranapada_house.pranapada_deg)
        ),
    );
}

/// The circumstances at a chart's instant, as the other three print them.
fn rectification_circumstance(
    report: &mut Report,
    key: &dyn Fn(&str) -> String,
    read: &teistro::rectification::Circumstance,
) {
    let father = &read.father;
    let presentation = &read.presentation;
    let lamp = &read.lamp;
    let attending = &read.attending;
    put(
        report,
        &key("-circumstance"),
        format!(
            "{} {} {} {} {} {} {} {} {}",
            wire_key(&father.moon_aspect),
            father.unseen,
            father.saturn_rising,
            father.mars_setting,
            father.moon_hemmed,
            father.away,
            father
                .whereabouts
                .map_or_else(|| String::from("-"), |whereabouts| wire_key(&whereabouts)),
            father.sun_house,
            read.sky.lord_retrograde
        ),
    );
    put(
        report,
        &key("-circumstance-birth"),
        format!(
            "{} {} {} {} {} {}:{} {}:{} {} {} {} {}",
            wire_key(&presentation.by),
            wire_key(&presentation.rising),
            presentation.lord.full_key(),
            presentation.lord_retrograde,
            wire_key(&presentation.foretold),
            number(lamp.oil),
            wire_key(&lamp.oil_level),
            number(lamp.wick),
            wire_key(&lamp.wick_level),
            full_keys(&attending.between),
            full_keys(&attending.visible),
            attending.inside,
            attending.outside
        ),
    );
    put(
        report,
        &key("-circumstance-weights"),
        dashed(
            read.weights
                .iter()
                .map(|weight| format!("{}:{}", wire_key(&weight.indication), weight.agrees)),
        ),
    );
}

/// The baseline's cascade around a chart's instant, as the other three
/// print it: the answer, each stage and what it says it did, the best
/// candidate and each held-out event.
fn rectification_baseline(
    report: &mut Report,
    key: &dyn Fn(&str) -> String,
    read: &teistro::rectification::baseline::BaselineAnswer,
) {
    put(
        report,
        &key("-baseline"),
        format!(
            "{} {} {} {} {} {} {} {} {} {} {}",
            number(read.window.from.get()),
            number(read.window.to.get()),
            number(read.sunrise.get()),
            dashed(read.intervals.iter().map(|interval| format!(
                "{}:{}",
                number(interval.from.get()),
                number(interval.to.get())
            ))),
            number(read.interval_width_minutes),
            number(read.resolution_minutes),
            number(read.suggested.get()),
            number(read.concentration),
            read.candidates.len(),
            read.events_used,
            read.events_held_out
        ),
    );
    for (k, stage) in read.stages.iter().enumerate() {
        put(
            report,
            &key(&format!("-baseline-stage-{k}")),
            format!(
                "{} {} {} {} {}",
                wire_key(&stage.stage),
                stage.applied,
                stage.flat,
                number(stage.resolution_minutes),
                dashed(stage.notes.iter().map(baseline_note))
            ),
        );
    }
    if let Some(best) = read.candidates.first() {
        put(
            report,
            &key("-baseline-best"),
            format!(
                "{} {} {} {} {}",
                number(best.at.get()),
                number(best.probability),
                number(best.log_posterior),
                best.lagna.full_key(),
                best.lagna_nakshatra.full_key()
            ),
        );
    }
    for (k, held) in read.hold_out.iter().enumerate() {
        put(
            report,
            &key(&format!("-baseline-held-{k}")),
            format!(
                "{} {} {} {} {}",
                held.event,
                wire_key(&held.kind),
                number(held.score_at_fit),
                number(held.baseline),
                held.supported
            ),
        );
    }
}

/// The Shiva Svarodaya around a chart's instant, as the other three print
/// it: the day and the reading at the instant, then every run.
fn rectification_svarodaya(
    report: &mut Report,
    key: &dyn Fn(&str) -> String,
    read: &teistro::SvarodayaAround,
) {
    let run = |run: &teistro::rectification::SvarodayaRun| {
        format!(
            "{} {} {} {} {} {}",
            number(run.from.get()),
            number(run.to.get()),
            wire_key(&run.nadi),
            run.turn,
            wire_key(&run.tattva),
            wire_key(&run.sex)
        )
    };
    let at = &read.at;
    put(
        report,
        &key("-svarodaya"),
        format!(
            "{} {} {} {} {}:{} {}",
            number(at.sunrise.get()),
            number(at.next_sunrise.get()),
            at.tithi.full_key(),
            wire_key(&at.sunrise_nadi),
            number(at.junctions[0].get()),
            number(at.junctions[1].get()),
            read.runs.len()
        ),
    );
    put(report, &key("-svarodaya-at"), run(&at.run));
    for (k, one) in read.runs.iter().enumerate() {
        put(report, &key(&format!("-svarodaya-{k}")), run(one));
    }
}

/// One stage note as every runner spells it: its kind, then its fields in
/// declaration order, colon-joined.
fn baseline_note(note: &teistro::rectification::baseline::Note) -> String {
    use teistro::rectification::baseline::Note;
    match note {
        Note::TattvaSex {
            sex,
            admitted_minutes,
            penalised,
            of,
        } => format!(
            "TATTVA_SEX:{}:{}:{penalised}:{of}",
            wire_key(sex),
            number(*admitted_minutes)
        ),
        Note::ReportedTime {
            accuracy,
            uncertainty_minutes,
        } => format!(
            "REPORTED_TIME:{}:{}",
            wire_key(accuracy),
            number(*uncertainty_minutes)
        ),
        Note::EventFit {
            event,
            id,
            event_kind,
            lords,
            contribution,
        } => format!(
            "EVENT_FIT:{event}:{}:{}:{}:{}",
            id.as_deref().unwrap_or("-"),
            wire_key(event_kind),
            full_keys(lords),
            number(*contribution)
        ),
    }
}

/// The remedies every runner asks for: the periods running at the start
/// of 2025, and Yājñavalkya's ṛk for Rahu.
const REMEDIES_JSON: &str = r#"{"at":2460676.5,"rules":{"shanti":{"rik":"YAJNAVALKYA"}}}"#;

/// Remedies as the other three print them: the rules and the lordships in
/// one row, then each graha's nature, each subject, the running
/// antardaśā's śānti, each śānti and the ishṭa-devatā in both charts.
fn the_remedies(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let asked = teistro::RemedyRequest::from_json(REMEDIES_JSON).expect("a valid request");
    let read = sdk
        .chart()
        .remedies(document, &asked)
        .expect("the test provider");
    let key = |what: &str| format!("chart-{index}-remedies{what}");
    let functional = &read.functional;
    put(
        report,
        &key(""),
        format!(
            "{} {} {} {} {} {} {}:{}",
            wire_key(&read.rules.functional.scheme),
            wire_key(&read.rules.shanti.rik),
            wire_key(&read.rules.devata.sun_with_ketu),
            functional.lagna.full_key(),
            full_keys(&functional.yogakarakas),
            full_keys(&functional.marakas),
            functional.badhaka.house,
            functional.badhaka.lord.full_key()
        ),
    );
    for row in &functional.rows {
        put(
            report,
            &key(&format!("-nature-{}", row.graha.full_key())),
            format!(
                "{} {} {}",
                dashed(row.houses.iter().map(u8::to_string)),
                dashed(row.clauses.iter().map(|clause| format!(
                    "{}:{}",
                    wire_key(&clause.kind),
                    clause.house
                ))),
                wire_key(&row.nature)
            ),
        );
    }
    for subject in &read.subjects.subjects {
        put(
            report,
            &key(&format!("-subject-{}", subject.graha.full_key())),
            dashed(subject.reasons.iter().map(wire_key)),
        );
    }
    if let Some(running) = &read.subjects.antardasha {
        let shanti = &running.shanti;
        put(
            report,
            &key("-antardasha"),
            format!(
                "{} {} {} {} {} {} {} {}",
                shanti.mahadasha.full_key(),
                shanti.antardasha.full_key(),
                shanti.chapter,
                shanti.verses,
                shanti.page,
                dashed(shanti.conditions.iter().map(wire_key)),
                dashed(shanti.remedies.iter().map(wire_key)),
                dashed(running.holds.iter().map(|holds| {
                    holds.map_or_else(|| String::from("-"), |holds| holds.to_string())
                }))
            ),
        );
    }
    remedies_rites(report, &key, &read);
}

/// The Sarvatobhadra chakra every runner asks for: two instants, the
/// verses' own motion, a name and every cell the front passes.
const SARVATOBHADRA_JSON: &str = r#"{"instants":[2460676.5,2460776.5],"motion":"SUN","name":{"letter":"र","vowel":"A"},"rules":{"front":"EVERY_CELL"}}"#;

/// The tithi praveshas every runner asks for: three years under the
/// practice's rule, each year's instant, its solar return, the birth's
/// elongation, the rule asked and the one that chose, and the count in
/// the sign (`03-design/tithi-pravesha.md`).
const TITHI_PRAVESHA_JSON: &str = r#"{"through":3}"#;

fn the_tithi_pravesha(
    report: &mut Report,
    sdk: &Context,
    index: usize,
    document: &teistro::Document,
) {
    let asked =
        teistro::TithiPraveshaRequest::from_json(TITHI_PRAVESHA_JSON).expect("a valid request");
    let years = sdk
        .chart()
        .tithi_praveshas(document, asked.rule, asked.through)
        .expect("the test provider");
    put(
        report,
        &format!("chart-{index}-tithi-pravesha-count"),
        years.len().to_string(),
    );
    for one in &years {
        put(
            report,
            &format!("chart-{index}-tithi-pravesha-{}", one.year),
            format!(
                "{} {} {} {} {} {}",
                number(one.at.get()),
                number(one.solar_return.get()),
                number(one.elongation_deg),
                one.rule.key(),
                one.picked.key(),
                one.in_sign
            ),
        );
    }
}

/// The months every runner asks for: the second year's twelve, each
/// founded at the birth's own place and its lord read under the verse's
/// own chain, so the instants, the Sun and the month's lord all cross
/// (`03-design/annual-chart.md`, `03-design/varshesha.md`).
const MASA_PRAVESHA_JSON: &str = r#"{"year":2,"place":"birth"}"#;

fn the_masa_pravesha(
    report: &mut Report,
    sdk: &Context,
    index: usize,
    document: &teistro::Document,
    offset: UtcOffset,
) {
    let asked =
        teistro::MasaPraveshaRequest::from_json(MASA_PRAVESHA_JSON).expect("a valid request");
    let months = sdk
        .chart()
        .masa_pravesha(document, offset, &asked)
        .expect("the test provider");
    put(
        report,
        &format!("chart-{index}-masa-pravesha-count"),
        months.len().to_string(),
    );
    for one in &months {
        let entry = &one.entry;
        let key = format!(
            "chart-{index}-masa-pravesha-{}-{}-{}",
            entry.year, entry.month, entry.day
        );
        put(
            report,
            &key,
            format!("{} {}", number(entry.at.get()), number(entry.sun_deg)),
        );
        let Some(lord) = &one.masesha else {
            continue;
        };
        let b = &lord.bearers;
        let bearers: Vec<&str> = [
            b.masa_lagna,
            b.muntha,
            b.janma_lagna,
            b.tri_rashi,
            b.dina_ratri,
            b.varsha_lagna,
        ]
        .iter()
        .map(|graha| graha.full_key())
        .collect();
        put(
            report,
            &format!("{key}-masesha"),
            format!(
                "{} {} {} {} {} {}",
                lord.graha.full_key(),
                wire_key(&lord.reading),
                wire_key(&lord.chain.chosen),
                lord.chain.vishwa,
                bearers.join(","),
                u8::from(b.by_day)
            ),
        );
        if let Some(results) = &one.results {
            let (houses, lords) = month_results(results);
            put(report, &format!("{key}-results-houses"), houses);
            put(report, &format!("{key}-results-lords"), lords);
        }
    }
}

/// A month's results as two parity lines: each house
/// `amsha/lordAmsha/clauses/seenByAmshaLord/seenByMoon` and each lord
/// `office/graha/house/clauses`, lists `+`-joined and `-` when empty.
fn month_results(results: &teistro::tajika::MasaPhala) -> (String, String) {
    fn list<'a>(keys: impl Iterator<Item = &'a str>) -> String {
        let joined: Vec<&str> = keys.collect();
        if joined.is_empty() {
            "-".to_owned()
        } else {
            joined.join("+")
        }
    }
    let houses: Vec<String> = results
        .houses
        .iter()
        .map(|one| {
            format!(
                "{}/{}/{}/{}/{}",
                one.amsha_lord.full_key(),
                one.lord_amsha_lord.full_key(),
                list(one.clauses.iter().map(|clause| clause.key())),
                list(one.seen_by_amsha_lord.iter().map(|lord| lord.key())),
                list(one.seen_by_moon.iter().map(|lord| lord.key())),
            )
        })
        .collect();
    let lords: Vec<String> = results
        .lords
        .iter()
        .map(|one| {
            format!(
                "{}/{}/{}/{}",
                one.office.key(),
                one.graha.full_key(),
                one.house.get(),
                list(one.clauses.iter().map(|clause| clause.key())),
            )
        })
        .collect();
    (houses.join(" "), lords.join(" "))
}

/// The dossier every runner asks for: sections the shared request carries
/// without widening and the rules that held, dated so the running periods
/// are marked, printed as its length and hash (`03-design/dossier.md`).
const DOSSIER_JSON: &str = r#"{"sections":["CHART","NOW","GRAHAS","VARGAS","DASHAS","RULES","GOCHAR"],"at":2460676.5,"dashaDepth":2,"utcOffsetSeconds":20700}"#;

fn the_dossier(
    report: &mut Report,
    sdk: &Context,
    index: usize,
    document: &teistro::Document,
    by_rule: Option<&teistro::RulesReading<'_>>,
) {
    let instants =
        GOCHAR_INSTANTS.map(teistro::quantity::JulianDay::<teistro::quantity::Utc>::literal);
    let transits = sdk
        .chart()
        .gochar(document, &teistro::GocharRequest::over(instants))
        .expect("the test provider")
        .value;
    let rules = teistro::RulesSection::new(by_rule);
    let gochar = teistro::GocharSection::new(&instants, Some(&transits));
    let asked = teistro::dossier::DossierOptions::from_json(
        DOSSIER_JSON,
        &[teistro::RulesSection::KEY, teistro::GocharSection::KEY],
    )
    .expect("a valid request");
    let text = teistro::dossier::dossier(document, &asked, &[&rules, &gochar])
        .expect("every section carried");
    put(
        report,
        &format!("chart-{index}-dossier"),
        format!("{} {}", text.len(), fnv(&text)),
    );
}

/// The Sarvatobhadra chakra as every runner prints it: each instant's
/// native, count and points, then each graha's place, motion, nature,
/// lines, how many cells it strikes and the points among them.
fn the_sarvatobhadra(
    report: &mut Report,
    sdk: &Context,
    index: usize,
    document: &teistro::Document,
) {
    let asked =
        teistro::SarvatobhadraRequest::from_json(SARVATOBHADRA_JSON).expect("a valid request");
    let read = sdk
        .chart()
        .sarvatobhadra(document, &asked)
        .expect("the test provider")
        .value;
    for (at, one) in read.iter().enumerate() {
        let key = format!("chart-{index}-sarvatobhadra-{at}");
        let native = &one.native;
        put(
            report,
            &key,
            format!(
                "{} {} {} {} {} {}",
                one.malefic_points,
                native.nakshatra.full_key(),
                native.rashi.full_key(),
                native.tithi.full_key(),
                native.vara.full_key(),
                dashed(one.points.iter().map(|point| format!(
                    "{}:{}/{}",
                    wire_key(&point.point),
                    full_keys(&point.malefics),
                    full_keys(&point.benefics)
                )))
            ),
        );
        for vedha in &one.grahas {
            let star = match vedha.place.star {
                teistro::gochar::sarvatobhadra::Star::Abhijit => String::from("ABHIJIT"),
                teistro::gochar::sarvatobhadra::Star::Nakshatra { nakshatra } => {
                    nakshatra.full_key().to_owned()
                }
            };
            put(
                report,
                &format!("{key}-{}", vedha.graha.full_key()),
                format!(
                    "{star}:{} {} {} {} {} {} {}",
                    vedha.place.pada,
                    wire_key(&vedha.motion),
                    wire_key(&vedha.nature),
                    dashed(vedha.lines.iter().map(wire_key)),
                    full_keys(&vedha.joined_by),
                    vedha.cells.len(),
                    dashed(vedha.points.iter().map(|strike| wire_key(&strike.point)))
                ),
            );
        }
    }
}

/// The Lal Kitab every runner asks for: the cycle from Venus in the 17th
/// year, the 43rd year read, and a varshphal list with the book's
/// structure and none of its numbers, year `y` sending natal house `h` to
/// `h + y − 1` round the twelve.
fn lalkitab_request() -> teistro::LalKitabRequest {
    let rows = (0..120_u8)
        .map(|year| {
            core::array::from_fn(|column| {
                (u8::try_from(column).expect("twelve columns") + year) % 12 + 1
            })
        })
        .collect();
    teistro::LalKitabRequest {
        cycle: teistro::lalkitab::CycleStart::new(Graha::Venus, 17).expect("a valid start"),
        year: Some(43),
        varshphal: Some(teistro::VarshphalRows { rows }),
    }
}

/// Lal Kitab as every runner prints it: the cycle, the year and the flags
/// in one row, then each planet, each house, the pairs and debts, the
/// periods and the annual teva's houses.
fn the_lalkitab(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let read = sdk
        .chart()
        .lalkitab(document, &lalkitab_request())
        .expect("the test provider");
    let key = |what: &str| format!("chart-{index}-lalkitab{what}");
    let reading = &read.reading;
    let flags = &reading.flags;
    let year = read.year.as_ref().expect("a year was asked");
    put(
        report,
        &key(""),
        format!(
            "{}:{} {}:{} {} {} {} {} {}",
            read.cycle.planet.full_key(),
            read.cycle.year,
            year.year,
            year.ruler.full_key(),
            full_keys(&year.thirds),
            flags.ratandha,
            flags.nabalig,
            full_keys(&flags.dharmi),
            dashed(
                flags
                    .sathi
                    .iter()
                    .map(|[a, b]| format!("{}|{}", a.full_key(), b.full_key()))
            )
        ),
    );
    the_teva(report, &key, reading);
    put(
        report,
        &key("-periods"),
        dashed(
            read.periods.iter().map(|period| {
                format!("{}:{}-{}", period.planet.full_key(), period.from, period.to)
            }),
        ),
    );
    let annual = year.annual.as_ref().expect("a list was sent");
    put(
        report,
        &key("-annual"),
        dashed(
            annual
                .planets
                .iter()
                .map(|planet| format!("{}:{}", planet.graha.full_key(), planet.house)),
        ),
    );
}

/// The rows a Lal Kitab reading prints: each planet, each house and the
/// debts, each under `key`.
fn the_teva(
    report: &mut Report,
    key: &dyn Fn(&str) -> String,
    reading: &teistro::lalkitab::Reading,
) {
    for planet in &reading.planets {
        put(
            report,
            &key(&format!("-planet-{}", planet.graha.full_key())),
            format!(
                "{} {} {} {} {} {}",
                planet.house,
                dashed(planet.dignities.iter().map(wire_key)),
                dashed(planet.owners.iter().map(|owner| format!(
                    "{}:{}",
                    owner.owner.full_key(),
                    wire_key(&owner.regard)
                ))),
                planet.awake,
                planet.kayam,
                dashed(planet.casts.iter().map(|cast| format!(
                    "{}:{}:{}",
                    cast.to,
                    wire_key(&cast.strength),
                    pipe(&cast.onto)
                )))
            ),
        );
    }
    for house in &reading.houses {
        put(
            report,
            &key(&format!("-house-{}", house.house)),
            format!(
                "{} {} {} {}",
                full_keys(&house.occupants),
                dashed(house.looked_at_by.iter().map(|look| format!(
                    "{}:{}",
                    look.from,
                    wire_key(&look.strength)
                ))),
                house.awake,
                house.waker.full_key()
            ),
        );
    }
    put(
        report,
        &key("-debts"),
        format!(
            "{} {} {}",
            dashed(reading.masnui.iter().map(|formed| format!(
                "{}:{}:{}",
                pipe(&formed.pair),
                formed.house,
                wire_key(&formed.counts_as)
            ))),
            dashed(reading.rinas.iter().map(|debt| format!(
                "{}:{}:{}",
                wire_key(&debt.rin),
                debt.of.full_key(),
                debt.seated
                    .iter()
                    .map(|seat| format!("{}@{}", seat.enemy.full_key(), seat.house))
                    .collect::<Vec<_>>()
                    .join("|")
            ))),
            dashed(reading.pitri.iter().map(|state| format!(
                "{}:{}",
                state.ninth.full_key(),
                state.mercury
            )))
        ),
    );
}

/// Grahas' full keys joined by `|`, empty for none.
fn pipe(grahas: &[Graha]) -> String {
    grahas
        .iter()
        .map(|graha| graha.full_key())
        .collect::<Vec<_>>()
        .join("|")
}

/// Each śānti and the ishṭa-devatā, as every runner prints them.
fn remedies_rites(
    report: &mut Report,
    key: &dyn Fn(&str) -> String,
    read: &teistro::remedies::Remedies,
) {
    for shanti in &read.shantis {
        put(
            report,
            &key(&format!("-shanti-{}", shanti.graha.full_key())),
            format!(
                "{} {} {} {} {} {} {} {} {} {}",
                wire_key(&shanti.image),
                shanti.japa_thousands,
                wire_key(&shanti.samidh),
                wire_key(&shanti.food),
                wire_key(&shanti.dakshina),
                wire_key(&shanti.gem),
                shanti
                    .substance
                    .map_or_else(|| String::from("-"), |substance| wire_key(&substance)),
                shanti
                    .direction
                    .map_or("-", |direction| direction.full_key()),
                wire_key(&shanti.mandala),
                shanti.rik
            ),
        );
    }
    let devata = &read.ishta_devata;
    put(
        report,
        &key("-devata"),
        format!(
            "{} {}",
            devata.atmakaraka.full_key(),
            devata.karakamsha.full_key()
        ),
    );
    for (chart, one) in [("rasi", &devata.in_rasi), ("navamsha", &devata.in_navamsha)] {
        put(
            report,
            &key(&format!("-devata-{chart}")),
            format!(
                "{} {} {} {}",
                wire_key(&one.rules.sun_with_ketu),
                one.sign.full_key(),
                devotions_cell(&one.devotions),
                full_keys(&one.minor)
            ),
        );
    }
    let amatya = &devata.amatya;
    put(
        report,
        &key("-amatya"),
        format!("{} {}", amatya.graha.full_key(), amatya.amsha.full_key()),
    );
    for (chart, one) in [("rasi", &amatya.in_rasi), ("navamsha", &amatya.in_navamsha)] {
        put(
            report,
            &key(&format!("-amatya-{chart}")),
            format!(
                "{} {} {} {} {} {}",
                one.twelfth.sign.full_key(),
                devotions_cell(&one.twelfth.devotions),
                full_keys(&one.twelfth.minor),
                one.sign.full_key(),
                one.house,
                devotions_cell(&one.joined)
            ),
        );
    }
}

/// Devotions as `graha:deity|deity:verse:withKetu`, joined by commas.
fn devotions_cell(devotions: &[teistro::remedies::Devotion]) -> String {
    dashed(devotions.iter().map(|devotion| {
        format!(
            "{}:{}:{}:{}",
            devotion.graha.full_key(),
            devotion
                .deities
                .iter()
                .map(wire_key)
                .collect::<Vec<_>>()
                .join("|"),
            devotion.verse,
            devotion.with_ketu
        )
    }))
}

/// A graha's full key, or `-` for none.
fn graha_or_dash(graha: Option<Graha>) -> &'static str {
    graha.map_or("-", |graha| graha.full_key())
}

/// Grahas' full keys joined by commas, `-` for none.
fn full_keys(grahas: &[Graha]) -> String {
    dashed(grahas.iter().map(|graha| graha.full_key().to_owned()))
}

/// Items joined by commas, `-` for none.
fn dashed(items: impl Iterator<Item = String>) -> String {
    let items: Vec<String> = items.collect();
    if items.is_empty() {
        String::from("-")
    } else {
        items.join(",")
    }
}

/// The progressions every runner asks for: a life in 2050 under the noon
/// sidereal year, the angles by the solar arc in longitude and Naibod's
/// direction, and ten years of the Moon's and the Sun's contacts.
const PROGRESSIONS_JSON: &str = r#"{"at":2470000.5,"year":"NOON_SIDEREAL_TIME","angles":"SOLAR_ARC_LONGITUDE","direction":"NAIBOD","contacts":{"from":2462000.5,"to":2465652.5,"grahas":["MOON","SUN"],"points":["LAGNA","MIDHEAVEN","MARS","VENUS"],"aspects":[0,45,90,135,180],"parallels":{"orbDeg":1.5},"mutual":true}}"#;

/// The progressions as the other three print them: the progressed chart's
/// instants and angles, each of its grahas, the direction, and each
/// contact in turn.
fn the_progressions(
    report: &mut Report,
    sdk: &Context,
    index: usize,
    document: &teistro::Document,
    request: &ChartRequest,
) {
    let asked =
        teistro::ProgressionsRequest::from_json(PROGRESSIONS_JSON).expect("a valid request");
    let read = sdk
        .chart()
        .progressions(document, &asked, request)
        .expect("the test provider");
    let key = |what: &str| format!("chart-{index}-{what}");
    let progressed = read.progressed.expect("asked at an instant");
    put(
        report,
        &key("progressed"),
        format!(
            "{} {} {} {} {}",
            number(progressed.life.get()),
            number(progressed.sky.get()),
            number(progressed.armc_deg),
            number(progressed.angles.ascendant_deg),
            number(progressed.angles.midheaven_deg)
        ),
    );
    let later = &progressed.chart.value.foundation;
    for (n, at) in later.grahas.iter().chain(&later.outer).enumerate() {
        put(
            report,
            &key(&format!("progressed-graha-{n}")),
            format!(
                "{} {} {} {}",
                at.graha.full_key(),
                number(at.longitude_deg),
                number(at.tropical_deg),
                number(at.speed_deg_per_day)
            ),
        );
    }
    let directed = read.directed.expect("asked at an instant");
    put(
        report,
        &key("directed"),
        format!(
            "{} {} {}",
            number(directed.arc_deg),
            number(directed.ascendant_deg),
            number(directed.midheaven_deg)
        ),
    );
    for (n, at) in directed.planets.iter().enumerate() {
        put(
            report,
            &key(&format!("directed-graha-{n}")),
            format!("{} {}", at.graha.full_key(), number(at.longitude_deg)),
        );
    }
    let contacts = read.contacts.expect("asked over a window");
    put_list(
        report,
        &key("progressed-contact"),
        contacts.iter().map(|at| {
            format!(
                "{} {} {} {} {} {}",
                number(at.life.get()),
                number(at.sky.get()),
                at.graha.full_key(),
                natal_key(at.to),
                at.angle,
                wire_key(&at.motion)
            )
        }),
    );
    let parallels = read.parallels.expect("asked over the window");
    put_list(
        report,
        &key("progressed-parallel"),
        parallels.iter().map(|at| {
            format!(
                "{} {} {} {} {} {} {}",
                number(at.closest.get()),
                number_or_dash(at.enters.map(JulianDay::get)),
                number_or_dash(at.leaves.map(JulianDay::get)),
                at.graha.full_key(),
                natal_key(at.to),
                number(at.closest_deg),
                u8::from(at.contrary)
            )
        }),
    );
    let mutual = read.mutual.expect("asked over the window");
    put_list(
        report,
        &key("progressed-mutual"),
        mutual.iter().map(|at| {
            format!(
                "{} {} {} {} {}",
                number(at.life.get()),
                number(at.sky.get()),
                at.first.full_key(),
                at.second.full_key(),
                at.angle
            )
        }),
    );
}

/// A list as every runner prints it: `<key>-count`, then `<key>-<n>`.
fn put_list(report: &mut Report, key: &str, rows: impl ExactSizeIterator<Item = String>) {
    put(report, &format!("{key}-count"), rows.len().to_string());
    for (n, row) in rows.enumerate() {
        put(report, &format!("{key}-{n}"), row);
    }
}

/// A number, or `-` where there is none, as every runner prints it.
fn number_or_dash(value: Option<f64>) -> String {
    value.map_or_else(|| "-".to_owned(), number)
}

/// The Western aspects every runner asks for: six of the nine under
/// moieties over the ten planets, so a model other than the default and an
/// aspect beyond Ptolemy's both cross.
const WESTERN_ASPECTS_JSON: &str = r#"{"aspects":["CONJUNCTION","SEXTILE","SQUARE","TRINE","QUINCUNX","OPPOSITION"],"orbs":{"model":"MOIETIES","orbs":[{"graha":"SUN","orbDeg":17},{"graha":"MOON","orbDeg":12.5},{"graha":"MERCURY","orbDeg":7},{"graha":"VENUS","orbDeg":8},{"graha":"MARS","orbDeg":7.5},{"graha":"JUPITER","orbDeg":12},{"graha":"SATURN","orbDeg":10},{"graha":"URANUS","orbDeg":5},{"graha":"NEPTUNE","orbDeg":5},{"graha":"PLUTO","orbDeg":5}]}}"#;

/// The Western aspect table as the other three print it: its length, then
/// each row's pair, aspect, arcs, orb and whether it applies.
fn the_western_aspects(
    report: &mut Report,
    sdk: &Context,
    index: usize,
    document: &teistro::Document,
) {
    let asked = teistro::AspectRequest::from_json(WESTERN_ASPECTS_JSON).expect("a valid request");
    let rows = sdk
        .chart()
        .western_aspects(document, &asked)
        .expect("the outer planets placed");
    put(
        report,
        &format!("chart-{index}-western-aspect-count"),
        rows.len().to_string(),
    );
    for (n, row) in rows.iter().enumerate() {
        put(
            report,
            &format!("chart-{index}-western-aspect-{n}"),
            format!(
                "{} {} {} {} {} {} {}",
                row.first.full_key(),
                row.second.full_key(),
                row.aspect.key(),
                number(row.apart_deg),
                number(row.from_exact_deg),
                number(row.orb_deg),
                u8::from(row.applying)
            ),
        );
    }
}

/// The aspect configurations as the other runners print them, under the
/// record every one sends, `{}`: Leo's nine under his orbs, a stellium of
/// three. Its length, then each shape's kind, bodies, apex, sign, widest
/// aspect and the larger shapes it is inside.
fn the_western_configurations(
    report: &mut Report,
    sdk: &Context,
    index: usize,
    document: &teistro::Document,
) {
    let asked = teistro::ConfigurationRequest::from_json("{}").expect("a valid request");
    let shapes = sdk
        .chart()
        .western_configurations(document, &asked.aspect_request(), asked.rules())
        .expect("Leo's orbs reach every planet");
    put(
        report,
        &format!("chart-{index}-western-configuration-count"),
        shapes.len().to_string(),
    );
    let or_dash = |text: String| {
        if text.is_empty() {
            String::from("-")
        } else {
            text
        }
    };
    for (n, shape) in shapes.iter().enumerate() {
        let bodies: Vec<&str> = shape.bodies.iter().map(|body| body.full_key()).collect();
        let inside: Vec<String> = shape.inside.iter().map(ToString::to_string).collect();
        put(
            report,
            &format!("chart-{index}-western-configuration-{n}"),
            format!(
                "{} {} {} {} {} {}",
                shape.kind.key(),
                bodies.join(","),
                shape.apex.map_or("-", |apex| apex.full_key()),
                shape.sign.map_or("-", |sign| sign.full_key()),
                number_or_dash(shape.widest_from_exact_deg),
                or_dash(inside.join(",")),
            ),
        );
    }
}

/// The parallels every runner asks for: a wider orb than Leo's, so the
/// record's own value crosses.
const PARALLELS_JSON: &str = r#"{"orbDeg":1.5}"#;

/// A chart's declinations and parallels as the other three print them:
/// the obliquity and the angles', each planet's, then the parallels.
fn the_parallels(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let asked = teistro::ParallelRequest::from_json(PARALLELS_JSON).expect("a valid request");
    let declined = sdk.chart().declinations(document).expect("the angles");
    put(
        report,
        &format!("chart-{index}-declinations"),
        format!(
            "{} {} {}",
            number(declined.obliquity_deg),
            number(declined.lagna_deg),
            number(declined.midheaven_deg)
        ),
    );
    for at in &declined.grahas {
        put(
            report,
            &format!("chart-{index}-declination-{}", at.graha.full_key()),
            number(at.declination_deg),
        );
    }
    let rows = sdk.chart().parallels(document, &asked).expect("the angles");
    put(
        report,
        &format!("chart-{index}-parallel-count"),
        rows.len().to_string(),
    );
    for (n, row) in rows.iter().enumerate() {
        put(
            report,
            &format!("chart-{index}-parallel-{n}"),
            format!(
                "{} {} {} {} {}",
                row.first.full_key(),
                row.second.full_key(),
                u8::from(row.contrary),
                number(row.apart_deg),
                number(row.orb_deg)
            ),
        );
    }
}

/// The antiscia as the other three print them: each planet's two
/// reflections, the planets left unpaired, then each pair under Lilly's
/// moieties, the default every runner asks with `{}`, then the
/// reflections on Lilly's cusps, which every runner asks with
/// `cusps: {}`.
fn the_antiscia(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let asked = teistro::AntisciaRequest::default().with_cusps(teistro::HouseRequest::default());
    let read = sdk
        .chart()
        .antiscia(document, &asked)
        .expect("a valid request");
    for at in &read.points {
        put(
            report,
            &format!("chart-{index}-antiscion-{}", at.graha.full_key()),
            format!(
                "{} {}",
                number(at.antiscion_deg),
                number(at.contrantiscion_deg)
            ),
        );
    }
    let unpaired: Vec<&str> = read.unpaired.iter().map(|one| one.full_key()).collect();
    put(
        report,
        &format!("chart-{index}-antiscia-unpaired"),
        if unpaired.is_empty() {
            String::from("-")
        } else {
            unpaired.join(",")
        },
    );
    put_antiscion_rows(report, &format!("chart-{index}-antiscia"), &read.pairs);
    put(
        report,
        &format!("chart-{index}-antiscia-cusps"),
        format!(
            "{} {}",
            read.cusp_system.expect("cusps were asked").full_key(),
            read.on_cusps.len()
        ),
    );
    for (n, at) in read.on_cusps.iter().enumerate() {
        put(
            report,
            &format!("chart-{index}-antiscia-cusp-{n}"),
            format!(
                "{} {} {}",
                at.graha.full_key(),
                at.house.get(),
                u8::from(at.contrary)
            ),
        );
    }
}

/// The 5th harmonic as the other three print them, under Addey's 12°
/// orb: its number and counts, each point's harmonic longitude and house,
/// then each meeting's pair, arc, multiple and orb.
fn the_harmonic(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let key = |point: teistro::HarmonicPoint| match point {
        teistro::HarmonicPoint::Graha { graha } => graha.full_key(),
        teistro::HarmonicPoint::Ascendant => "ASCENDANT",
        teistro::HarmonicPoint::Midheaven => "MIDHEAVEN",
    };
    let fifth = sdk
        .chart()
        .harmonic(document, &teistro::HarmonicRequest::of(5))
        .expect("a valid request");
    put(
        report,
        &format!("chart-{index}-harmonic"),
        format!(
            "{} {} {}",
            fifth.harmonic,
            fifth.points.len(),
            fifth.rows.len()
        ),
    );
    for at in &fifth.points {
        put(
            report,
            &format!("chart-{index}-harmonic-{}", key(at.point)),
            format!("{} {}", number(at.longitude_deg), at.house.get()),
        );
    }
    for (n, at) in fifth.rows.iter().enumerate() {
        put(
            report,
            &format!("chart-{index}-harmonic-row-{n}"),
            format!(
                "{} {} {} {} {}",
                key(at.first),
                key(at.second),
                number(at.apart_deg),
                at.multiple,
                number(at.orb_deg)
            ),
        );
    }
}

/// The Western houses as the other three print them, in the module's own
/// division every runner asks with `{}`: the division, ascendant, reach
/// and planet count, then each cusp, then each planet's house and whether
/// it is read with the ascendant.
fn the_western_houses(
    report: &mut Report,
    sdk: &Context,
    index: usize,
    document: &teistro::Document,
) {
    let houses = sdk
        .chart()
        .western_houses(document, &teistro::HouseRequest::default())
        .expect("a valid request");
    put(
        report,
        &format!("chart-{index}-western-houses"),
        format!(
            "{} {} {} {}",
            houses.system.full_key(),
            number(houses.frame.ascendant_deg),
            number(houses.frame.reach_deg),
            houses.planets.len()
        ),
    );
    for (n, cusp) in (1..).zip(houses.frame.cusps_deg) {
        put(
            report,
            &format!("chart-{index}-western-cusp-{n}"),
            number(cusp),
        );
    }
    for at in &houses.planets {
        put(
            report,
            &format!("chart-{index}-western-house-{}", at.graha.full_key()),
            format!("{} {}", at.house.get(), u8::from(at.with_ascendant)),
        );
    }
}

/// The equal distances as the other three print them, at the 1.5° every
/// runner asks: their count, then each row's pair, planet between, side,
/// distance, distance from the axis and orb.
fn the_midpoints(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let rows = sdk
        .chart()
        .midpoints(
            document,
            &teistro::MidpointRequest::default().with_orb_deg(1.5),
        )
        .expect("a valid request");
    put(
        report,
        &format!("chart-{index}-midpoint-count"),
        rows.len().to_string(),
    );
    for (n, row) in rows.iter().enumerate() {
        put(
            report,
            &format!("chart-{index}-midpoint-{n}"),
            format!(
                "{} {} {} {} {} {} {}",
                row.first.full_key(),
                row.second.full_key(),
                row.middle.full_key(),
                u8::from(row.far),
                number(row.distance_deg),
                number(row.from_axis_deg),
                number(row.orb_deg)
            ),
        );
    }
}

/// Pairs in antiscion as every runner prints them, a chart's own or
/// across a synastry: their count, then each pair's planets, side, gap
/// and orb.
fn put_antiscion_rows(report: &mut Report, key: &str, rows: &[teistro::AntiscionRow]) {
    put(report, &format!("{key}-count"), rows.len().to_string());
    for (n, row) in rows.iter().enumerate() {
        put(
            report,
            &format!("{key}-{n}"),
            format!(
                "{} {} {} {} {}",
                row.first.full_key(),
                row.second.full_key(),
                u8::from(row.contrary),
                number(row.apart_deg),
                number(row.orb_deg)
            ),
        );
    }
}

/// A natal point as every runner prints it: `LAGNA`, `MIDHEAVEN`, or the
/// graha's full key.
fn natal_key(point: teistro::NatalPoint) -> &'static str {
    match point {
        teistro::NatalPoint::Lagna => "LAGNA",
        teistro::NatalPoint::Midheaven => "MIDHEAVEN",
        teistro::NatalPoint::Graha { graha } => graha.full_key(),
    }
}

/// The synastry every runner asks for: four aspects against a partner born
/// in Sydney at J2000, in each chart's own zodiac, so the partner's own
/// clock, the lagna and C241's sidereal reading all cross; the parallels
/// across under a widened orb; the antiscia across under Leo's orbs,
/// which give every planet one; the equal distances across under a
/// widened orb; and the composite and the Davison birth,
/// the partner's clock and the charts' meeting in it.
/// Every chart read against a partner's birth: the synastry, then the
/// match.
fn the_partners(
    report: &mut Report,
    sdk: &Context,
    documents: &[teistro::Document],
    clock: UtcOffset,
) {
    the_synastry(report, sdk, documents, clock);
    the_matching(report, sdk, documents);
}

const MATCHING_JSON: &str = r#"{"partner":{"instant":2451545.25,"place":{"latitude":-33.87,"longitude":151.21,"altitude":0},"utcOffsetSeconds":36000},"partnerRole":"BRIDE","rules":{"bhakootLift":"GARGA"},"porutham":{"lordsFriendship":"ONE_WAY"},"kuja":{"houses":"WITH_SECOND","from":"LAGNA_MOON_VENUS"}}"#;

/// Every chart's match as the other three print it: the total, then each
/// koota by its full key with its points, its most and what it read, the
/// fields in serde's order, a flag as 0 or 1 and no dosha as `NONE`.
fn the_matching(report: &mut Report, sdk: &Context, documents: &[teistro::Document]) {
    let asked = teistro::PartnerMatching::from_json(MATCHING_JSON).expect("a valid request");
    let read = sdk
        .chart()
        .matching_with(documents, &asked)
        .expect("sidereal charts");
    for (index, both) in read.iter().enumerate() {
        let prefix = format!("chart-{index}");
        the_ashta(report, &prefix, &both.ashta_koota);
        the_porutham(report, &prefix, &both.porutham);
        the_kuja(report, index, &both.kuja);
        the_doshas(report, index, &both.doshas());
    }
}

/// Two pairs of names matched as the other three ask them: a Devanagari
/// pair whose groom's syllable is Abhijit's, placed in Shravana, and an
/// IAST pair; each name's syllable, the vargas, then the Ashta Koota and
/// the ten considerations as a chart's match prints them.
fn the_naam(report: &mut Report) {
    for (index, request) in NAAM_JSON.iter().enumerate() {
        let read = teistro::NaamRequest::from_json(request)
            .and_then(|asked| asked.answer())
            .expect("two names the cakra reads");
        let prefix = format!("naam-{index}");
        for (who, name) in [("bride", &read.bride), ("groom", &read.groom)] {
            put(
                report,
                &format!("{prefix}-{who}"),
                format!(
                    "{} {} {} {}",
                    name.cell,
                    name.nakshatra.map_or("NONE", |star| star.full_key()),
                    name.quarter,
                    wire_key(&name.varga)
                ),
            );
        }
        put(
            report,
            &format!("{prefix}-varga"),
            format!(
                "{} {} {}",
                wire_key(&read.varga.bride),
                wire_key(&read.varga.groom),
                wire_key(&read.varga.relation)
            ),
        );
        the_ashta(report, &prefix, &read.ashta);
        the_porutham(report, &prefix, &read.porutham);
    }
}

/// An Ashta Koota as the other three print it: the total, then each koota
/// by its full key with its points, the most it gives and what it read.
fn the_ashta(report: &mut Report, prefix: &str, one: &teistro::AshtaKoota) {
    use teistro::KootaReading;
    put(report, &format!("{prefix}-matching"), number(one.total));
    for row in &one.kootas {
        let reading = match row.reading {
            KootaReading::Varna { bride, groom } => {
                format!("{} {}", bride.full_key(), groom.full_key())
            }
            KootaReading::Vashya { relation } => wire_key(&relation),
            KootaReading::Tara {
                bride_to_groom,
                groom_to_bride,
            } => format!("{bride_to_groom} {groom_to_bride}"),
            KootaReading::Yoni {
                bride,
                groom,
                relation,
            } => format!(
                "{} {} {}",
                bride.full_key(),
                groom.full_key(),
                wire_key(&relation)
            ),
            KootaReading::GrahaMaitri {
                bride,
                groom,
                relation,
                lifted,
            } => format!(
                "{} {} {} {}",
                bride.full_key(),
                groom.full_key(),
                wire_key(&relation),
                u8::from(lifted)
            ),
            KootaReading::Gana {
                bride,
                groom,
                dosha,
                lifted,
            } => format!(
                "{} {} {} {}",
                bride.full_key(),
                groom.full_key(),
                u8::from(dosha),
                u8::from(lifted)
            ),
            KootaReading::Bhakoot {
                apart,
                dosha,
                exceptions,
                lifted,
            } => format!(
                "{apart} {} {} {} {} {} {} {}",
                dosha.map_or_else(|| "NONE".to_owned(), |dosha| wire_key(&dosha)),
                u8::from(exceptions.one_lord),
                u8::from(exceptions.lords_friends),
                u8::from(exceptions.navamsha_lords_friends),
                u8::from(exceptions.tara_pure),
                u8::from(exceptions.vashya),
                u8::from(lifted)
            ),
            KootaReading::Nadi {
                bride,
                groom,
                dosha,
                lifted,
            } => format!(
                "{} {} {} {}",
                bride.full_key(),
                groom.full_key(),
                u8::from(dosha),
                u8::from(lifted)
            ),
        };
        put(
            report,
            &format!("{prefix}-matching-{}", row.reading.koota().full_key()),
            format!(
                "{} {} {reading}",
                number(row.points),
                number(row.max_points)
            ),
        );
    }
}

/// A chart's marriage doshas as the other three print them: the count,
/// then each entry's system, koota by its full key, side and lift, `NONE`
/// for an absent koota or side.
fn the_doshas(report: &mut Report, index: usize, doshas: &[teistro::MarriageDosha]) {
    put(
        report,
        &format!("chart-{index}-doshas"),
        doshas.len().to_string(),
    );
    for (n, one) in doshas.iter().enumerate() {
        put(
            report,
            &format!("chart-{index}-dosha-{n}"),
            format!(
                "{} {} {} {}",
                wire_key(&one.system),
                one.koota.map_or("NONE", |koota| koota.full_key()),
                one.side
                    .map_or_else(|| "NONE".to_owned(), |side| wire_key(&side)),
                u8::from(one.lifted)
            ),
        );
    }
}

/// A chart's Kuja dosha as the other three print it: each side's three
/// readings, by reference, house and whether it is one of the rules', then
/// its dosha; and whether both carry it.
fn the_kuja(report: &mut Report, index: usize, mars: &teistro::Kuja) {
    for (who, side) in [("bride", &mars.bride), ("groom", &mars.groom)] {
        let readings: Vec<String> = side
            .readings
            .iter()
            .map(|reading| {
                format!(
                    "{} {} {}",
                    wire_key(&reading.from),
                    reading.house,
                    u8::from(reading.in_houses)
                )
            })
            .collect();
        put(
            report,
            &format!("chart-{index}-kuja-{who}"),
            format!(
                "{} {} {} {}",
                readings.join(" "),
                u8::from(side.dosha),
                side.held.map_or_else(
                    || "none".to_owned(),
                    |held| format!("{:07b}", held.bits().reverse_bits() >> 1)
                ),
                u8::from(side.lifted)
            ),
        );
    }
    put(
        report,
        &format!("chart-{index}-kuja"),
        u8::from(mars.both).to_string(),
    );
}

/// Ten considerations as the other three print them: the counts and the
/// exception's clauses, then each consideration by its full key with
/// whether it agrees, whether it was lifted and what it read.
fn the_porutham(report: &mut Report, prefix: &str, ten: &teistro::Porutham) {
    use teistro::PoruthamReading;
    let flag = |held: bool| u8::from(held);
    let e = ten.exception;
    put(
        report,
        &format!("{prefix}-porutham"),
        format!(
            "{} {} {} {} {}",
            ten.agreeing,
            ten.chief_agreeing,
            flag(e.one_lord),
            flag(e.lords_friendly),
            flag(e.opposite)
        ),
    );
    for row in &ten.considerations {
        let reading = match row.reading {
            PoruthamReading::Tara { count, rule } => format!("{count} {}", wire_key(&rule)),
            PoruthamReading::Gana {
                bride,
                groom,
                diminished,
            } => format!(
                "{} {} {}",
                bride.full_key(),
                groom.full_key(),
                flag(diminished)
            ),
            PoruthamReading::Mahendra { count } | PoruthamReading::StreeDeergha { count } => {
                count.to_string()
            }
            PoruthamReading::Yoni {
                bride,
                groom,
                hostile,
            } => format!(
                "{} {} {}",
                bride.full_key(),
                groom.full_key(),
                flag(hostile)
            ),
            PoruthamReading::Bhakoot { apart } => apart.to_string(),
            PoruthamReading::GrahaMaitri {
                bride,
                groom,
                bride_calls_friend,
                groom_calls_friend,
            } => format!(
                "{} {} {} {}",
                bride.full_key(),
                groom.full_key(),
                flag(bride_calls_friend),
                flag(groom_calls_friend)
            ),
            PoruthamReading::Vashya {
                bride_to_groom,
                groom_to_bride,
            } => format!("{} {}", flag(bride_to_groom), flag(groom_to_bride)),
            PoruthamReading::Rajju { bride, groom } => {
                format!("{} {}", wire_key(&bride), wire_key(&groom))
            }
            PoruthamReading::Vedha { pierced } => flag(pierced).to_string(),
        };
        put(
            report,
            &format!("{prefix}-porutham-{}", row.reading.koota().full_key()),
            format!("{} {} {reading}", flag(row.agrees), flag(row.lifted)),
        );
    }
}

/// The numerology requests every runner sends: Balliett's own example
/// under the sources' readings, and her John Wanamaker under every
/// baseline reading, which also answers the baseline's numbers.
const NUMEROLOGY_JSON: [&str; 2] = [
    r#"{"name":"Henry Elder","date":{"year":1872,"month":1,"day":17}}"#,
    r#"{"name":"John Wanamaker","date":{"year":1838,"month":7,"day":11},"rules":{"masters":"ELEVEN_TWENTY_TWO_THIRTY_THREE","nameReduction":"WHOLE","chaldeanCompound":"LETTER_TOTAL","birthReduction":"DIGIT_SUM","nonLatin":"SKIP"}}"#,
];

/// A reduction as every runner prints it: its steps joined by `/`.
fn steps(reduction: &teistro::numerology::Reduction) -> String {
    reduction
        .steps
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join("/")
}

/// A child named by the cakra, as every runner asks it: Makara's
/// syllables, three names read under `CASUAL` and checked against Ardra's
/// third pada, a Krittika birth's names, and a book loaded and suggested
/// from, with one refusal.
fn the_naming(report: &mut Report, sdk: &Context) {
    use teistro::NamingReadRequest;
    use teistro::matching::{NameClauses, NamingRules, SyllablesOf};
    let rows = |clauses: &NameClauses| {
        clauses
            .rows
            .iter()
            .map(|row| {
                format!(
                    "{}:{}:{}",
                    wire_key(&row.clause),
                    u8::from(row.holds),
                    wire_key(&row.source)
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    let makara = sdk
        .naming()
        .syllables(
            SyllablesOf::Rashi {
                rashi: teistro::catalogue::Rashi::Capricorn,
            },
            NamingRules::default(),
        )
        .expect("a sign's syllables");
    for (i, one) in makara.iter().enumerate() {
        let initials = one
            .initials
            .iter()
            .map(|initial| format!("{}:{}", initial.devanagari, wire_key(&initial.by)))
            .collect::<Vec<_>>()
            .join(",");
        put(
            report,
            &format!("naming-syllables-{i}"),
            format!(
                "{} {} {} {} {} {} {} {initials}",
                one.cell,
                naming_star(one.nakshatra),
                one.pada
                    .map_or_else(|| "NONE".to_owned(), |pada| pada.to_string()),
                one.rashi.full_key(),
                one.devanagari,
                one.iast,
                wire_key(&one.varga)
            ),
        );
    }
    let read = NamingReadRequest::from_json(
        r#"{"names": ["राम", "Shiva", "ऐश्वर्य"], "rules": {"name": {"latin": "CASUAL"}}}"#,
    )
    .expect("a read request")
    .answer(sdk);
    for (i, one) in read.iter().enumerate() {
        let (Some(reading), None) = (&one.reading, &one.refused) else {
            let field = one
                .refused
                .as_ref()
                .and_then(|error| error.field())
                .unwrap_or_default();
            put(
                report,
                &format!("naming-read-{i}"),
                format!("refused {field}"),
            );
            continue;
        };
        put(
            report,
            &format!("naming-read-{i}"),
            format!("{} {}", u8::from(reading.ambiguous), reading.readings.len()),
        );
        for (j, spelled) in reading.readings.iter().enumerate() {
            let s = &spelled.syllable;
            put(
                report,
                &format!("naming-read-{i}-{j}"),
                format!(
                    "{} {} {} {} {} {} {} {} {}",
                    spelled.spelled,
                    s.cell,
                    naming_star(s.nakshatra),
                    s.quarter,
                    wire_key(&s.varga),
                    spelled.rashi.full_key(),
                    spelled.clauses.syllables,
                    wire_key(&spelled.clauses.counted),
                    rows(&spelled.clauses)
                ),
            );
        }
    }
    the_naming_book(report, sdk);
}

/// A star a syllable is in, or `NONE` for Abhijit's.
fn naming_star(nakshatra: Option<teistro::catalogue::Nakshatra>) -> String {
    nakshatra.map_or_else(|| "NONE".to_owned(), |one| one.full_key().to_owned())
}

/// Three names checked against Ardra's third pada, one refused.
fn the_naming_check(report: &mut Report, sdk: &Context) {
    use teistro::NamingCheckRequest;
    let checked = NamingCheckRequest::from_json(
        r#"{"names": ["चूडामणि", "गणेश", "ऐश्वर्य"], "birth": {"nakshatra": "ARDRA", "pada": 3}}"#,
    )
    .and_then(|asked| asked.answer(sdk))
    .expect("a birth in the four padas");
    for (i, one) in checked.iter().enumerate() {
        let line = match (&one.check, &one.refused) {
            (Some(c), _) => format!(
                "{} {} {} {} {} {}",
                c.read.cell,
                c.prescribed.cell,
                u8::from(c.same_star),
                u8::from(c.same_pada),
                u8::from(c.by_substitute),
                c.clauses.syllables
            ),
            (None, refused) => format!(
                "refused {}",
                refused
                    .as_ref()
                    .and_then(|error| error.field())
                    .unwrap_or_default()
            ),
        };
        put(report, &format!("naming-check-{i}"), line);
    }
}

/// The naming scenario's second half: names checked against Ardra's third
/// pada, a Krittika birth's names, a book loaded and suggested from, and
/// one refusal.
fn the_naming_book(report: &mut Report, sdk: &Context) {
    use teistro::matching::{Birth, NamingRules, SuggestFilter};
    use teistro::{NamingLoadRequest, NamingOfRequest, NamingSuggestRequest};
    the_naming_check(report, sdk);
    let names = NamingOfRequest::from_json(r#"{"birth": {"nakshatra": "KRITTIKA", "pada": 1}}"#)
        .and_then(|asked| asked.answer(sdk))
        .expect("a birth in the four padas");
    put(
        report,
        "naming-of",
        format!(
            "{} {} {}",
            names.syllable.cell,
            names.syllable.devanagari,
            names.deity.full_key()
        ),
    );
    let loaded = NamingLoadRequest::from_json(
        r#"{"book": {"names": [{"devanagari": "गणेश", "sex": "MALE"}, {"devanagari": "गीता", "sex": "FEMALE"}, {"devanagari": "गोपाल"}, {"devanagari": "औषधि"}]}}"#,
    )
    .and_then(|asked| asked.answer(sdk))
    .expect("a book of Devanagari names");
    let refused = loaded
        .refused
        .iter()
        .map(|one| format!("{}:{}", one.index, one.error.field().unwrap_or_default()))
        .collect::<Vec<_>>()
        .join(",");
    put(
        report,
        "naming-load",
        format!("{} {} {refused}", loaded.book, loaded.names),
    );
    let found = NamingSuggestRequest {
        book_id: Some(loaded.book.to_string()),
        book: None,
        birth: Birth {
            nakshatra: teistro::catalogue::Nakshatra::Ardra,
            pada: 3,
        },
        filter: SuggestFilter::default(),
        rules: NamingRules {
            final_a: teistro::matching::FinalA::Silent,
            ..NamingRules::default()
        },
    }
    .answer(sdk)
    .expect("a loaded book");
    put(
        report,
        "naming-suggest-prescribed",
        format!("{} {}", found.prescribed.cell, found.prescribed.devanagari),
    );
    for (k, one) in found.names.iter().enumerate() {
        put(
            report,
            &format!("naming-suggest-{k}"),
            format!(
                "{} {} {} {} {}",
                one.index,
                wire_key(&one.by),
                u8::from(one.same_pada),
                one.reading.spelled,
                one.reading.clauses.syllables
            ),
        );
    }
    let refusal = NamingOfRequest::from_json(r#"{"birth": {"nakshatra": "KRITTIKA", "pada": 5}}"#)
        .and_then(|asked| asked.answer(sdk));
    put(
        report,
        "naming-refusal",
        refusal.map_or_else(
            |error| {
                format!(
                    "{} {}",
                    wire_key(&error.status),
                    error.field().unwrap_or_default()
                )
            },
            |_| "none".to_owned(),
        ),
    );
}

/// Each numerology request as the other three print it: each system's
/// name, word by word with every letter, the two birth numbers, and the
/// baseline's own numbers or `NONE`.
fn the_numerology(report: &mut Report) {
    for (index, request) in NUMEROLOGY_JSON.iter().enumerate() {
        let read = teistro::NumerologyRequest::from_json(request)
            .and_then(|asked| asked.answer())
            .expect("a name and a date numerology reads");
        let prefix = format!("numerology-{index}");
        for (system, name) in [
            ("pythagorean", &read.pythagorean_name),
            ("chaldean", &read.chaldean_name),
        ] {
            put(
                report,
                &format!("{prefix}-{system}"),
                format!(
                    "{} {} {}",
                    name.total,
                    name.compound
                        .map_or_else(|| "NONE".to_owned(), |n| n.to_string()),
                    steps(&name.reduction)
                ),
            );
            for (at, word) in name.words.iter().enumerate() {
                let letters: Vec<String> = word
                    .letters
                    .iter()
                    .map(|letter| format!("{}{}", letter.letter, letter.value))
                    .collect();
                put(
                    report,
                    &format!("{prefix}-{system}-word-{at}"),
                    format!(
                        "{} {} {} {}",
                        word.text,
                        letters.join(","),
                        word.total,
                        steps(&word.reduction)
                    ),
                );
            }
        }
        let birth = &read.pythagorean_birth;
        let apart: Vec<String> = birth.apart.iter().map(u32::to_string).collect();
        put(
            report,
            &format!("{prefix}-birth"),
            format!(
                "{} {} {} {} {}",
                steps(&birth.month),
                steps(&birth.day),
                steps(&birth.year),
                birth.sum.as_ref().map_or_else(|| "NONE".to_owned(), steps),
                if apart.is_empty() {
                    "-".to_owned()
                } else {
                    apart.join(",")
                }
            ),
        );
        put(
            report,
            &format!("{prefix}-chaldean-birth"),
            format!(
                "{} {}",
                steps(&read.chaldean_birth.birth),
                steps(&read.chaldean_birth.year)
            ),
        );
        put(
            report,
            &format!("{prefix}-baseline"),
            read.baseline.as_ref().map_or_else(
                || "NONE".to_owned(),
                |own| {
                    format!(
                        "{} {} {}",
                        steps(&own.soul),
                        steps(&own.personality),
                        steps(&own.chaldean_destiny)
                    )
                },
            ),
        );
    }
}

/// The naam milan requests every runner sends: a Devanagari pair whose
/// groom's syllable is Abhijit's, placed in Shravana under a middle-only
/// nadi, and an IAST pair.
const NAAM_JSON: [&str; 2] = [
    r#"{"bride":"प्रिया","groom":"ज़ोया","rules":{"name":{"abhijit":"SHRAVANA"},"koota":{"nadiDosha":"MIDDLE_ONLY"}}}"#,
    r#"{"bride":"kṛṣṇā","groom":"śyāma","rules":{"name":{"latin":"IAST"},"porutham":{"deerghaBeyond":"SEVENTH"}}}"#,
];

const SYNASTRY_JSON: &str = r#"{"partner":{"instant":2451545.25,"place":{"latitude":-33.87,"longitude":151.21,"altitude":0},"utcOffsetSeconds":36000},"aspects":["CONJUNCTION","SQUARE","TRINE","OPPOSITION"],"zodiac":"CHARTS","parallels":{"orbDeg":1.5},"antiscia":{"orbs":{"model":"LEO"}},"midpoints":{"orbDeg":1.5},"composite":true,"davison":true}"#;

/// Every chart's synastry as the other three print it: its length, then
/// each row's two points, aspect, arcs and orb; then the parallels across,
/// each row's two points, side, gap and orb; then the antiscia across;
/// then the composite, its angles and each planet's place and speed; then
/// the Davison birth on the charts' clock.
fn the_synastry(
    report: &mut Report,
    sdk: &Context,
    documents: &[teistro::Document],
    clock: UtcOffset,
) {
    let asked = teistro::PartnerSynastry::from_json(SYNASTRY_JSON).expect("a valid request");
    let read = sdk
        .chart()
        .synastry_with(documents, &asked)
        .expect("one zodiac for both");
    let davisons = asked
        .davisons(documents, &clock)
        .expect("valid births")
        .expect("the record asks for them");
    for ((index, one), davison) in read.iter().enumerate().zip(&davisons) {
        put(
            report,
            &format!("chart-{index}-synastry-count"),
            one.aspects.len().to_string(),
        );
        for (n, row) in one.aspects.iter().enumerate() {
            put(
                report,
                &format!("chart-{index}-synastry-{n}"),
                format!(
                    "{} {} {} {} {} {}",
                    natal_key(row.first),
                    natal_key(row.second),
                    row.aspect.key(),
                    number(row.apart_deg),
                    number(row.from_exact_deg),
                    number(row.orb_deg)
                ),
            );
        }
        let parallels = one.parallels.as_deref().expect("the record asks for them");
        put(
            report,
            &format!("chart-{index}-synastry-parallel-count"),
            parallels.len().to_string(),
        );
        for (n, row) in parallels.iter().enumerate() {
            put(
                report,
                &format!("chart-{index}-synastry-parallel-{n}"),
                format!(
                    "{} {} {} {} {}",
                    natal_key(row.first),
                    natal_key(row.second),
                    u8::from(row.contrary),
                    number(row.apart_deg),
                    number(row.orb_deg)
                ),
            );
        }
        put_antiscion_rows(
            report,
            &format!("chart-{index}-synastry-antiscia"),
            one.antiscia.as_deref().expect("the record asks for them"),
        );
        put_synastry_midpoints(
            report,
            index,
            one.midpoints.as_deref().expect("the record asks for them"),
        );
        put_one_chart(
            report,
            index,
            one.composite.as_ref().expect("the record asks for it"),
            davison,
        );
    }
}

/// The equal distances across a synastry as the other three print them:
/// their count, then each row's pair, the planet between, whose pair,
/// side, distance, gap from the axis and orb.
fn put_synastry_midpoints(
    report: &mut Report,
    index: usize,
    across: &[teistro::SynastryMidpointRow],
) {
    put(
        report,
        &format!("chart-{index}-synastry-midpoint-count"),
        across.len().to_string(),
    );
    for (n, row) in across.iter().enumerate() {
        put(
            report,
            &format!("chart-{index}-synastry-midpoint-{n}"),
            format!(
                "{} {} {} {} {} {} {} {}",
                row.first.full_key(),
                row.second.full_key(),
                row.middle.full_key(),
                u8::from(row.partners_pair),
                u8::from(row.far),
                number(row.distance_deg),
                number(row.from_axis_deg),
                number(row.orb_deg)
            ),
        );
    }
}

/// The composite and the Davison birth as the other three print them: the
/// composite's angles and each planet's place and speed, then the
/// Davison birth.
fn put_one_chart(
    report: &mut Report,
    index: usize,
    composite: &teistro::Composite,
    davison: &teistro::Partner,
) {
    put(
        report,
        &format!("chart-{index}-composite"),
        format!(
            "{} {} {} {}",
            number(composite.lagna_deg),
            number(composite.midheaven_deg),
            u8::from(composite.lagna_turned),
            composite.planets.len()
        ),
    );
    for (n, at) in composite.planets.iter().enumerate() {
        put(
            report,
            &format!("chart-{index}-composite-{n}"),
            format!(
                "{} {} {}",
                at.graha.full_key(),
                number(at.longitude_deg),
                number(at.speed_deg_per_day)
            ),
        );
    }
    put(
        report,
        &format!("chart-{index}-composite-cusps"),
        composite
            .cusps_deg
            .map_or_else(|| String::from("-"), |cusps| cusps.map(number).join(" ")),
    );
    put(
        report,
        &format!("chart-{index}-davison"),
        format!(
            "{} {} {} {} {}",
            number(davison.instant.get()),
            number(davison.place.latitude.get()),
            number(davison.place.longitude.get()),
            number(davison.place.altitude.get()),
            davison.utc_offset.map_or(0, teistro::UtcOffset::seconds)
        ),
    );
}

/// The lots every runner asks for: III.11's Fortune, the one that reads
/// the Moon's altitude.
const LOTS_JSON: &str = r#"{"fortune":"REVERSED_WHILE_MOON_UP"}"#;

/// The lots as the other three print them: the sect and rules, then each
/// lot's longitude, sign, lord and house, in the catalogue's order.
fn the_lots(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let asked = teistro::LotRequest::from_json(LOTS_JSON).expect("a valid request");
    let read = sdk
        .chart()
        .lots_with_request(document, &teistro::Lot::ALL, asked)
        .expect("the test provider");
    put(
        report,
        &format!("chart-{index}-lots"),
        format!(
            "{} {} {} {}",
            wire_key(&read.sect),
            wire_key(&read.request.sect_rule()),
            wire_key(&read.request.fortune()),
            u8::from(read.fortune_reversed)
        ),
    );
    for placed in &read.lots {
        let place = &placed.place;
        put(
            report,
            &format!("chart-{index}-lot-{}", wire_key(&placed.lot)),
            format!(
                "{} {} {} {}",
                number(place.longitude_deg),
                place.sign.full_key(),
                place.lord.full_key(),
                place.house.get()
            ),
        );
    }
}

/// The considerations every runner asks for: a late Moon from 25°, read
/// from the fortitudes every runner asks for.
const CONSIDERATIONS_JSON: &str = r#"{"moonLateFromDeg":25}"#;

/// A perfection as the runners print it, or `-` when the Moon is void by
/// that reading.
fn perfection(found: Option<teistro::Perfection>) -> String {
    found.map_or_else(
        || String::from("-"),
        |at| {
            format!(
                "{} {} {} {}",
                at.planet.full_key(),
                wire_key(&at.aspect),
                number(at.days),
                number(at.gap_deg)
            )
        },
    )
}

/// The Moon's clause and her two perfections, as the runners print them.
fn the_moon_clause(report: &mut Report, index: usize, moon: &teistro::MoonClause) {
    put(
        report,
        &format!("chart-{index}-considerations-moon"),
        format!(
            "{} {} {} {} {} {} {}",
            moon.sign.full_key(),
            number(moon.degree),
            u8::from(moon.late),
            u8::from(moon.late_sign),
            u8::from(moon.via_combusta),
            number(moon.course.days_in_sign),
            u8::from(moon.course.eased)
        ),
    );
    put(
        report,
        &format!("chart-{index}-considerations-next"),
        perfection(moon.course.next),
    );
    put(
        report,
        &format!("chart-{index}-considerations-within"),
        perfection(moon.course.within_orb),
    );
}

/// The considerations as the other three print them: radicality and the
/// Ascendant, the Moon, her two perfections, the seventh, Saturn and the
/// rules.
fn the_considerations(
    report: &mut Report,
    sdk: &Context,
    index: usize,
    document: &teistro::Document,
) {
    let rules =
        teistro::ConsiderationRules::from_json(CONSIDERATIONS_JSON).expect("a valid request");
    let fortitudes =
        teistro::FortitudeRequest::from_json(&fortitudes_json()).expect("a valid request");
    let read = sdk
        .chart()
        .considerations(document, &fortitudes, rules)
        .expect("the test provider");
    let flag = u8::from;
    let radicality = &read.radicality;
    let ascendant = &read.ascendant;
    put(
        report,
        &format!("chart-{index}-considerations"),
        format!(
            "{} {} {} {} {} {} {} {}",
            radicality.hour_lord.full_key(),
            radicality.ascendant_lord.full_key(),
            comma_listed(
                &radicality
                    .grounds
                    .iter()
                    .map(wire_key)
                    .collect::<Vec<_>>()
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
            ),
            ascendant.sign.full_key(),
            number(ascendant.degree),
            flag(ascendant.early),
            flag(ascendant.late),
            flag(ascendant.short_ascension)
        ),
    );
    the_moon_clause(report, index, &read.moon);
    let seventh = &read.seventh;
    put(
        report,
        &format!("chart-{index}-considerations-seventh"),
        format!(
            "{} {} {} {} {} {} {} {}",
            number(seventh.cusp_deg),
            seventh.lord.full_key(),
            comma_listed(
                &seventh
                    .infortunes_in_house
                    .iter()
                    .map(|graha| graha.full_key())
                    .collect::<Vec<_>>()
            ),
            flag(seventh.lord_retrograde),
            flag(seventh.lord_combust),
            flag(seventh.lord_in_fall),
            flag(seventh.lord_in_infortune_term),
            seventh.lord_net
        ),
    );
    put(
        report,
        &format!("chart-{index}-considerations-saturn"),
        format!(
            "{} {} {}",
            read.saturn_house.get(),
            flag(read.saturn_retrograde),
            flag(read.ascendant_lord_combust)
        ),
    );
    put(
        report,
        &format!("chart-{index}-considerations-rules"),
        format!(
            "{} {}",
            number(read.rules.moon_late_from_deg),
            read.rules
                .orbs_deg
                .iter()
                .map(|orb| number(*orb))
                .collect::<Vec<_>>()
                .join(",")
        ),
    );
}

/// The perfection every runner asks for: the matter of the seventh house
/// over 120 days, long enough for the parity charts to apply and be
/// hindered, weighed on the fortitudes every runner asks for.
const PERFECTION_JSON: &str = r#"{"house":7,"rules":{"horizonDays":120}}"#;

/// A planet's dignities as the runners print them: the flags it holds, in
/// `EssentialDignity`'s order, or `-` for none.
fn dignities_held(d: teistro::EssentialDignity) -> String {
    let held: Vec<&str> = [
        ("house", d.house),
        ("exaltation", d.exaltation),
        ("triplicity", d.triplicity),
        ("term", d.term),
        ("face", d.face),
        ("detriment", d.detriment),
        ("fall", d.fall),
    ]
    .into_iter()
    .filter_map(|(name, holds)| holds.then_some(name))
    .collect();
    comma_listed(&held)
}

/// The perfection as the other three print them: the significators and
/// counts, the application and separation, the ways, each impediment,
/// translation and collection in turn, and the rules.
fn the_perfection(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let asked = teistro::PerfectionRequest::from_json(PERFECTION_JSON).expect("a valid request");
    let fortitudes =
        teistro::FortitudeRequest::from_json(&fortitudes_json()).expect("a valid request");
    let read = sdk
        .chart()
        .perfection(document, &fortitudes, &asked)
        .expect("the test provider");
    let key = |what: &str| format!("chart-{index}-perfection{what}");
    let flag = u8::from;
    put(
        report,
        &key(""),
        format!(
            "{} {} {} {} {} {}",
            read.querent.full_key(),
            read.quesited.full_key(),
            number(read.horizon_days),
            read.impediments.len(),
            read.translations.len(),
            read.collections.len()
        ),
    );
    put(
        report,
        &key("-application"),
        read.application.map_or_else(
            || String::from("-"),
            |at| {
                format!(
                    "{} {} {} {} {} {}",
                    wire_key(&at.aspect),
                    number(at.days),
                    at.applying.full_key(),
                    wire_key(&at.kind),
                    number(at.gap_deg),
                    flag(at.within_moieties)
                )
            },
        ),
    );
    put(
        report,
        &key("-separation"),
        read.separation.map_or_else(
            || String::from("-"),
            |at| format!("{} {}", wire_key(&at.aspect), number(at.past_deg)),
        ),
    );
    let ways = &read.ways;
    let infortunes: Vec<&str> = ways
        .infortunes_between
        .iter()
        .map(|g| g.full_key())
        .collect();
    let held: Vec<String> = ways.held.iter().map(wire_key).collect();
    put(
        report,
        &key("-ways"),
        format!(
            "{} {} {} {} {} {} {} {} {}",
            ways.querent.house.get(),
            dignities_held(ways.querent.dignity),
            ways.quesited.house.get(),
            dignities_held(ways.quesited.dignity),
            flag(ways.mutual_by_house),
            comma_listed(&infortunes),
            flag(ways.moon_relays),
            flag(ways.quesited_in_ascendant),
            comma_listed(&held.iter().map(String::as_str).collect::<Vec<_>>())
        ),
    );
    the_perfection_rows(report, index, &read);
    put(
        report,
        &key("-rules"),
        format!(
            "{} {}",
            asked
                .rules
                .orbs_deg
                .iter()
                .map(|orb| number(*orb))
                .collect::<Vec<_>>()
                .join(","),
            flag(asked.rules.within_sign)
        ),
    );
}

/// A perfection's ragged rows as the runners print them: each impediment,
/// translation and collection in turn.
fn the_perfection_rows(report: &mut Report, index: usize, read: &teistro::Matter) {
    let key = |what: &str| format!("chart-{index}-perfection{what}");
    for (n, at) in read.impediments.iter().enumerate() {
        put(
            report,
            &key(&format!("-impediment-{n}")),
            format!(
                "{} {} {} {} {}",
                wire_key(&at.kind),
                at.significator.full_key(),
                at.third.map_or("-", |g| g.full_key()),
                wire_key(&at.aspect),
                number(at.days)
            ),
        );
    }
    for (n, at) in read.translations.iter().enumerate() {
        put(
            report,
            &key(&format!("-translation-{n}")),
            format!(
                "{} {} {} {} {} {} {} {}",
                at.translator.full_key(),
                at.from.full_key(),
                at.to.full_key(),
                wire_key(&at.separating.aspect),
                number(at.separating.past_deg),
                wire_key(&at.aspect),
                number(at.days),
                dignities_held(at.received)
            ),
        );
    }
    for (n, at) in read.collections.iter().enumerate() {
        put(
            report,
            &key(&format!("-collection-{n}")),
            format!(
                "{} {} {} {} {} {} {} {} {}",
                at.collector.full_key(),
                wire_key(&at.from_querent.aspect),
                number(at.from_querent.days),
                wire_key(&at.from_quesited.aspect),
                number(at.from_quesited.days),
                dignities_held(at.collector_in_querent),
                dignities_held(at.collector_in_quesited),
                dignities_held(at.querent_in_collector),
                dignities_held(at.quesited_in_collector)
            ),
        );
    }
}

/// The fortitudes every runner asks for: the dignities' own request as the
/// essential half, which the other three ask through this one, and an
/// accidental knob of each kind turned.
fn fortitudes_json() -> String {
    format!(
        r#"{{"dignities":{DIGNITIES_JSON},"rules":{{"beamsDeg":15,"combustionInSign":false,"partile":{{"WITHIN":{{"orbDeg":1}}}},"siege":{{"WITHIN":{{"spanDeg":30}}}}}},"scores":{{"regulus":5}},"almuten":{{"fortune":"REVERSED_BY_NIGHT"}}}}"#
    )
}

/// The accidental fortitudes as the other three print them: the sky, the
/// rules and scores applied, the cusps, then each planet's speed, house,
/// lines with their points, and totals.
fn the_fortitudes(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let asked = teistro::FortitudeRequest::from_json(&fortitudes_json()).expect("a valid request");
    let read = sdk
        .chart()
        .fortitudes(document, &asked)
        .expect("the test provider");
    let numbers = |values: &[f64]| {
        values
            .iter()
            .map(|v| number(*v))
            .collect::<Vec<_>>()
            .join(",")
    };
    let sky = &read.sky;
    put(
        report,
        &format!("chart-{index}-fortitudes"),
        format!(
            "{} {} {} {} {}",
            sky.houses.full_key(),
            number(sky.north_node_deg),
            number(sky.regulus_deg),
            number(sky.spica_deg),
            number(sky.algol_deg)
        ),
    );
    put(
        report,
        &format!("chart-{index}-fortitude-rules"),
        fortitude_rules(&read.rules),
    );
    let lines = serde_json::to_value(read.scores).expect("scores serialise");
    let worth: Vec<String> = ACCIDENTAL_LINES
        .iter()
        .map(|line| {
            lines
                .get(line)
                .map_or_else(String::new, ToString::to_string)
        })
        .collect();
    put(
        report,
        &format!("chart-{index}-fortitude-scores"),
        format!(
            "{} {}",
            read.scores.houses.map(|one| one.to_string()).join(","),
            worth.join(",")
        ),
    );
    put(
        report,
        &format!("chart-{index}-fortitude-houses"),
        numbers(&sky.cusps_deg),
    );
    for (at, speed) in read.planets.iter().zip(sky.speeds_deg_per_day) {
        let accidents: Vec<String> = at
            .accidents
            .iter()
            .map(|&line| {
                format!(
                    "{}:{}",
                    wire_key(&line),
                    read.scores.points(at.planet, line)
                )
            })
            .collect();
        put(
            report,
            &format!("chart-{index}-fortitude-{}", at.planet.full_key()),
            format!(
                "{} {} {} {} {} {}",
                number(speed),
                at.house.get(),
                if accidents.is_empty() {
                    String::from("-")
                } else {
                    accidents.join(",")
                },
                at.fortitude,
                at.debility,
                read.net(at.planet)
                    .map_or_else(|| String::from("-"), |net| net.to_string())
            ),
        );
    }
    the_almutens(report, index, &read);
}

/// The almutens as every runner prints them: the rules, Fortune and the
/// angles, then each ranking's totals, almutens and partakers.
fn the_almutens(report: &mut Report, index: usize, read: &teistro::Fortitudes) {
    let almutens = &read.almutens;
    put(
        report,
        &format!("chart-{index}-almuten-rules"),
        format!(
            "{} {} {} {} {}",
            wire_key(&almutens.rules.place),
            wire_key(&almutens.rules.fortune),
            number(almutens.fortune_deg),
            number(read.sky.ascendant_deg),
            number(read.sky.midheaven_deg)
        ),
    );
    let ranked = |almuten: &teistro::Almuten| {
        let planets = |of: Vec<teistro::catalogue::Graha>| {
            let keys: Vec<&str> = of.iter().map(|planet| planet.full_key()).collect();
            if keys.is_empty() {
                String::from("-")
            } else {
                keys.join(",")
            }
        };
        let totals: Vec<String> = almuten.totals.iter().map(i16::to_string).collect();
        format!(
            "{} {} {}",
            totals.join(","),
            planets(almuten.almutens()),
            planets(almuten.partakers())
        )
    };
    put(
        report,
        &format!("chart-{index}-almuten-figure"),
        ranked(&almutens.figure),
    );
    put(
        report,
        &format!("chart-{index}-almuten-places"),
        ranked(&almutens.places),
    );
    for (house, almuten) in almutens.houses.iter().enumerate() {
        put(
            report,
            &format!("chart-{index}-almuten-house-{}", house + 1),
            ranked(almuten),
        );
    }
}

/// The accidental rules as every runner prints them: the orbs, the sign
/// clause as 1 or 0, partile and siege with any orb, and the mean motions.
fn fortitude_rules(r: &teistro::AccidentalRules) -> String {
    let with_orb = |within: Option<f64>, key: String| {
        within.map_or(key, |orb| format!("WITHIN:{}", number(orb)))
    };
    let partile = match r.partile {
        teistro::Partile::Within { orb_deg } => Some(orb_deg),
        _ => None,
    };
    let siege = match r.siege {
        teistro::Siege::Within { span_deg } => Some(span_deg),
        _ => None,
    };
    let means: Vec<String> = r.mean_motion_deg.iter().map(|v| number(*v)).collect();
    format!(
        "{} {} {} {} {} {} {} {} {}",
        number(r.combustion_deg),
        u8::from(r.combustion_in_sign),
        number(r.beams_deg),
        number(r.cazimi_deg),
        number(r.cusp_orb_deg),
        number(r.star_orb_deg),
        with_orb(partile, wire_key(&r.partile)),
        with_orb(siege, wire_key(&r.siege)),
        means.join(",")
    )
}

/// Lilly's accidental lines by the names a request spells them, in the
/// order every runner prints their scores.
const ACCIDENTAL_LINES: [&str; 26] = [
    "direct",
    "retrograde",
    "swift",
    "slow",
    "superiorOriental",
    "superiorOccidental",
    "inferiorOriental",
    "inferiorOccidental",
    "increasing",
    "decreasing",
    "freeFromCombustion",
    "cazimi",
    "combust",
    "underBeams",
    "conjunctBenefic",
    "conjunctNorthNode",
    "trineBenefic",
    "sextileBenefic",
    "conjunctMalefic",
    "conjunctSouthNode",
    "opposedMalefic",
    "squareMalefic",
    "besieged",
    "regulus",
    "spica",
    "algol",
];

/// The dignities every runner asks for, every knob turned from its default.
const DIGNITIES_JSON: &str = r#"{"sectRule":"DAYLIGHT","rules":{"terms":"EGYPTIAN","triplicities":"PTOLEMY"},"scores":{"peregrine":0}}"#;

/// The dignities as the other three print them: what was applied, then
/// each planet's longitude, the dignities it holds by name and its score.
fn the_dignities(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let asked = teistro::DignityRequest::from_json(DIGNITIES_JSON).expect("a valid request");
    let read = sdk
        .chart()
        .dignities(document, &asked)
        .expect("the test provider");
    let s = read.scores;
    let worth = [
        s.house,
        s.exaltation,
        s.triplicity,
        s.term,
        s.face,
        s.detriment,
        s.fall,
        s.peregrine,
    ];
    put(
        report,
        &format!("chart-{index}-dignities"),
        format!(
            "{} {} {} {} {}",
            wire_key(&read.sect),
            wire_key(&read.sect_rule),
            wire_key(&read.rules.terms),
            wire_key(&read.rules.triplicities),
            worth.map(|one| one.to_string()).join(",")
        ),
    );
    for at in read.planets {
        let mut held = flags_held(at.dignity);
        if at.dignity.peregrine() {
            held.push("peregrine");
        }
        put(
            report,
            &format!("chart-{index}-dignity-{}", at.planet.full_key()),
            format!(
                "{} {} {} {}",
                number(at.longitude_deg),
                comma_listed(&held),
                at.score,
                at.reception
            ),
        );
    }
    for (k, one) in read.receptions.iter().enumerate() {
        let mutual: Vec<&str> = one
            .mutual()
            .map(|kind| match kind {
                teistro::DignityKind::House => "house",
                teistro::DignityKind::Exaltation => "exaltation",
                teistro::DignityKind::Triplicity => "triplicity",
                teistro::DignityKind::Term => "term",
                teistro::DignityKind::Face => "face",
                _ => "unknown",
            })
            .collect();
        put(
            report,
            &format!("chart-{index}-reception-{k}"),
            format!(
                "{} {} {} {} {}",
                one.planets[0].full_key(),
                one.planets[1].full_key(),
                flags_held(one.first_in).join(","),
                flags_held(one.second_in).join(","),
                comma_listed(&mutual)
            ),
        );
    }
    // The dispositors: each chain, where it stops, and the final one.
    let disposed = &read.dispositions;
    put(
        report,
        &format!("chart-{index}-final-dispositor"),
        disposed
            .final_dispositor
            .map_or("-", |g| g.full_key())
            .to_owned(),
    );
    for (k, chain) in disposed.chains.iter().enumerate() {
        let steps: Vec<&str> = chain.dispositors.iter().map(|g| g.full_key()).collect();
        let (kind, planets) = match &chain.end {
            teistro::ChainEnd::OwnSign(planet) => ("OWN_SIGN", vec![planet.full_key()]),
            teistro::ChainEnd::Cycle(planets) => {
                ("CYCLE", planets.iter().map(|g| g.full_key()).collect())
            }
            _ => ("unknown", Vec::new()),
        };
        put(
            report,
            &format!("chart-{index}-disposition-{k}"),
            format!(
                "{} {} {kind}:{}",
                chain.planet.full_key(),
                comma_listed(&steps),
                planets.join(",")
            ),
        );
    }
}

/// The dignities and debilities that hold, by the names every runner
/// prints them by.
fn flags_held(d: teistro::EssentialDignity) -> Vec<&'static str> {
    [
        (d.house, "house"),
        (d.exaltation, "exaltation"),
        (d.triplicity, "triplicity"),
        (d.term, "term"),
        (d.face, "face"),
        (d.detriment, "detriment"),
        (d.fall, "fall"),
    ]
    .into_iter()
    .filter_map(|(holds, name)| holds.then_some(name))
    .collect()
}

/// Names comma-joined, or `-` for none.
fn comma_listed(names: &[&str]) -> String {
    if names.is_empty() {
        String::from("-")
    } else {
        names.join(",")
    }
}

/// The KP reading every runner asks for: a horary number, in the geo
/// context's own zodiac.
const KP_JSON: &str = r#"{"number":74,"anyAyanamsha":true}"#;

/// KP as the other three print it: the rules, then every cusp, planet,
/// house, node and ruler, a key in full and a longitude or bound in whole
/// nanoarcseconds.
fn the_kp(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let asked = teistro::KpRequest::from_json(KP_JSON).expect("a valid request");
    let read = sdk
        .chart()
        .kp_reading(document, &asked)
        .expect("the test provider");
    let rules = &read.ruling.rules;
    put(
        report,
        &format!("chart-{index}-kp"),
        format!(
            "{} {} {} {}",
            read.chart.system.full_key(),
            wire_key(&rules.count),
            wire_key(&rules.node_rulers),
            wire_key(&rules.retrograde_rejection)
        ),
    );
    kp_chart(report, index, &read.chart);
    kp_significators(report, index, &read.significators);
    kp_rulers(report, index, &read.ruling.rulers);
}

/// Full keys joined by commas, `-` for none.
fn kp_keys<'k>(keys: impl Iterator<Item = &'k str>) -> String {
    let keys: Vec<&str> = keys.collect();
    if keys.is_empty() {
        "-".to_owned()
    } else {
        keys.join(",")
    }
}

/// A point's lords, each level below the sign with its span.
fn kp_lords(lords: &teistro::kp::Lords) -> String {
    let level = |level: &teistro::kp::Level| {
        format!(
            "{} {} {}",
            level.lord.full_key(),
            level.span.start.get(),
            level.span.end.get()
        )
    };
    format!(
        "{} {} {} {}",
        lords.sign.full_key(),
        level(&lords.star),
        level(&lords.sub),
        level(&lords.sub_sub)
    )
}

/// Every cusp and planet of a KP chart.
fn kp_chart(report: &mut Report, index: usize, chart: &teistro::KpChart) {
    for cusp in &chart.cusps {
        put(
            report,
            &format!("chart-{index}-kp-cusp-{}", cusp.house),
            format!("{} {}", cusp.longitude.get(), kp_lords(&cusp.lords)),
        );
    }
    for planet in &chart.planets {
        put(
            report,
            &format!("chart-{index}-kp-planet-{}", planet.graha.full_key()),
            format!(
                "{} {} {} {}",
                planet.longitude.get(),
                planet.retrograde,
                planet.house,
                kp_lords(&planet.lords)
            ),
        );
    }
}

/// Every house's significators, and every node's agency.
fn kp_significators(report: &mut Report, index: usize, read: &teistro::kp::Significators) {
    let grahas = |grahas: &[Graha]| kp_keys(grahas.iter().map(|graha| graha.full_key()));
    for house in &read.houses {
        put(
            report,
            &format!("chart-{index}-kp-house-{}", house.house),
            format!(
                "{} {} {} {} {} {} {}",
                grahas(&house.in_occupants_stars),
                grahas(&house.occupants),
                grahas(&house.in_lords_star),
                house.lord.full_key(),
                grahas(&house.conjoined),
                grahas(&house.aspected),
                kp_keys(house.intercepted.iter().map(|sign| sign.full_key()))
            ),
        );
    }
    for node in &read.nodes {
        put(
            report,
            &format!("chart-{index}-kp-node-{}", node.node.full_key()),
            format!(
                "{} {} {} {}",
                grahas(&node.conjoined),
                node.star_lord.full_key(),
                grahas(&node.aspecting),
                node.sign_lord.full_key()
            ),
        );
    }
}

/// Every ruling planet, its reasons and what rejects it under either
/// reading of C153.
fn kp_rulers(report: &mut Report, index: usize, rulers: &[teistro::kp::Ruler]) {
    let rejection = |by: Option<teistro::kp::Rejection>| {
        by.map_or_else(
            || "-".to_owned(),
            |by| format!("{}:{}", by.retrograde.full_key(), by.by_star),
        )
    };
    for (k, ruler) in rulers.iter().enumerate() {
        let reasons: Vec<String> = ruler
            .reasons
            .iter()
            .map(|reason| match reason {
                teistro::kp::Reason::Agent { of, by } => {
                    format!("AGENT:{}:{}", of.full_key(), wire_key(by))
                }
                other => wire_key(other),
            })
            .collect();
        put(
            report,
            &format!("chart-{index}-kp-ruler-{k}"),
            format!(
                "{} {} {} {} {}",
                ruler.graha.full_key(),
                reasons.join(","),
                ruler.retrograde,
                rejection(ruler.rejected_by),
                rejection(ruler.rejected_by_sub)
            ),
        );
    }
}

/// The hit list every runner asks for: two months, three grahas, three
/// aspects with an orb, so every kind of event and every phase appears.
const HITS_JSON: &str = r#"{"from":2460676.5,"to":2460736.5,"grahas":["SUN","MERCURY","SATURN"],"aspects":[0,90,180],"orbDeg":2}"#;

/// The hit list as the other three print it: each hit's instant, graha
/// and kind, then the fields its kind carries, `-` for the rest.
fn the_hits(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    use teistro::gochar::hits::HitEvent;
    let asked = teistro::HitRequest::from_json(HITS_JSON).expect("a valid request");
    let hits = sdk
        .chart()
        .hits(document, &asked)
        .expect("the test provider")
        .value;
    for (k, hit) in hits.iter().enumerate() {
        let dash = || "-".to_owned();
        let (into, motion, to, angle, phase) = match hit.event {
            HitEvent::SignIngress { into, motion } => (
                into.full_key().to_owned(),
                wire_key(&motion),
                dash(),
                dash(),
                dash(),
            ),
            HitEvent::NakshatraIngress { into, motion } => (
                into.full_key().to_owned(),
                wire_key(&motion),
                dash(),
                dash(),
                dash(),
            ),
            HitEvent::Station { turns } => (dash(), wire_key(&turns), dash(), dash(), dash()),
            // Not asked for here; printed as the others would print it.
            HitEvent::LunarPhase { phase } => (dash(), dash(), wire_key(&phase), dash(), dash()),
            HitEvent::PhaseReturn => (dash(), dash(), dash(), dash(), dash()),
            HitEvent::SolarEclipse { to, eclipse } => (
                dash(),
                dash(),
                natal_key(to).to_owned(),
                dash(),
                eclipse.full_key().to_owned(),
            ),
            HitEvent::LunarEclipse { to, eclipse } => (
                dash(),
                dash(),
                natal_key(to).to_owned(),
                dash(),
                eclipse.full_key().to_owned(),
            ),
            HitEvent::VargaIngress {
                varga,
                into,
                motion,
            } => (
                into.full_key().to_owned(),
                wire_key(&motion),
                varga.full_key().to_owned(),
                dash(),
                dash(),
            ),
            HitEvent::Aspect {
                to,
                angle,
                phase,
                motion,
            } => (
                dash(),
                wire_key(&motion),
                natal_key(to).to_owned(),
                angle.to_string(),
                wire_key(&phase),
            ),
        };
        put(
            report,
            &format!("chart-{index}-hit-{k}"),
            format!(
                "{} {} {} {into} {motion} {to} {angle} {phase}",
                number(hit.instant.get()),
                hit.graha.full_key(),
                wire_key(&hit.event),
            ),
        );
    }
}

/// The Sade Sati every runner asks for: ten years under the degree
/// reckoning, with the 7th beside the default smaller spells.
const SADE_SATI_JSON: &str =
    r#"{"from":2460676.5,"to":2464329.0,"reckoning":"DEGREE","spells":[4,7,8]}"#;

/// Sade Sati as the other three print it: what it was counted from, then
/// each visit with its period's ordinal (the Sade Satis, then the smaller
/// spells) and its house, `-` for a bound past the ephemeris.
fn the_sade_sati(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let asked = teistro::SadeSatiRequest::from_json(SADE_SATI_JSON).expect("a valid request");
    let found = sdk
        .chart()
        .sade_sati(document, &asked)
        .expect("the test provider")
        .value;
    put(
        report,
        &format!("chart-{index}-sade-sati"),
        format!(
            "{} {} {}",
            wire_key(&found.reference.from),
            found.reference.sign.full_key(),
            wire_key(&found.reckoning),
        ),
    );
    let periods = found
        .sade_sati
        .iter()
        .map(|one| one.phases.as_slice())
        .chain(found.spells.iter().map(std::slice::from_ref));
    let bound =
        |at: Option<JulianDay<Utc>>| at.map_or_else(|| "-".to_owned(), |at| number(at.get()));
    let mut k = 0;
    for (period, spells) in periods.enumerate() {
        for spell in spells {
            for visit in &spell.visits {
                put(
                    report,
                    &format!("chart-{index}-sade-sati-{k}"),
                    format!(
                        "{period} {} {} {}",
                        spell.house,
                        bound(visit.from),
                        bound(visit.to)
                    ),
                );
                k += 1;
            }
        }
    }
}

fn wire_key<T: serde::Serialize>(member: &T) -> String {
    serde_json::to_value(member)
        .ok()
        .and_then(|value| match value {
            serde_json::Value::String(key) => Some(key),
            tagged => tagged.get("kind")?.as_str().map(String::from),
        })
        .unwrap_or_default()
}

/// One saham as every runner prints it: its place, its clauses, its
/// lord's strengths and how the seven stand to it. Inside a string, so
/// compared as text, as the yogas' are.
fn saham_said(point: &teistro::SahamStrength) -> String {
    let place = &point.place;
    let held = |list: Vec<String>| list.join(",");
    let strong = held(
        point
            .strong()
            .iter()
            .filter(|(_, holds)| *holds)
            .map(|(clause, _)| wire_key(clause))
            .collect(),
    );
    let weak = held(
        point
            .weak()
            .iter()
            .filter(|(_, holds)| *holds)
            .map(|(clause, _)| wire_key(clause))
            .collect(),
    );
    let axis = point
        .in_node_axis
        .map_or_else(|| String::from("null"), |axis| axis.to_string());
    let seven: Vec<String> = (0..7)
        .map(|at| {
            format!(
                "{}/{}/{}",
                point.aspects.get(at).map(wire_key).unwrap_or_default(),
                point.relations.get(at).map(wire_key).unwrap_or_default(),
                u8::from(point.company.get(at).copied().unwrap_or(false)),
            )
        })
        .collect();
    format!(
        "{:.6} {} {} {} {} | S:{strong} W:{weak} | {} {} {axis} | {}",
        place.longitude_deg,
        place.sign.full_key(),
        place.lord.full_key(),
        place.house.get(),
        place.added_sign,
        point.lord_vishwa,
        wire_key(&point.lord_harsha),
        seven.join(" "),
    )
}

/// The pairs of one year's chart that make a yoga, in the order the seven
/// are read, so a binding that ordered them otherwise shows here.
fn the_yogas(
    report: &mut Report,
    sdk: &Context,
    annual: &teistro::Document,
    key: &dyn Fn(&str) -> String,
    one: &teistro::Pravesha,
) {
    let Ok(pairs) = sdk.chart().drishtis(annual) else {
        return;
    };
    let said: Vec<String> = pairs
        .iter()
        .filter_map(|pair| {
            let yoga = pair.yoga?;
            // Inside a string, so it is compared as text: the four runners
            // must round the degrees the same way.
            let apart = format!("{:.6}", pair.apart_deg);
            Some(format!(
                "{}>{}:{}:{}:{apart}",
                pair.faster.full_key(),
                pair.slower.full_key(),
                wire_key(&pair.drishti),
                wire_key(&yoga)
            ))
        })
        .collect();
    put(
        report,
        &key(&format!("-{}-yogas", one.year)),
        said.join(" "),
    );
}

/// One year's retrograde and combust planets, and the sixteen yogas for
/// every matter when the reading asked for them: the question each asked,
/// the pair it names, what it could not answer, and every yoga that held
/// with what made it hold.
fn the_matters(
    report: &mut Report,
    sdk: &Context,
    annual: &teistro::Document,
    key: &dyn Fn(&str) -> String,
    one: &teistro::Pravesha,
    rules: Option<teistro::YogaRules>,
) {
    let Ok(states) = sdk.chart().annual_states(annual) else {
        return;
    };
    let keys = |grahas: &[teistro::catalogue::Graha]| {
        grahas
            .iter()
            .map(|graha| graha.full_key())
            .collect::<Vec<&str>>()
            .join(",")
    };
    put(
        report,
        &key(&format!("-{}-states", one.year)),
        format!("R:{} C:{}", keys(&states.retrograde), keys(&states.combust)),
    );
    let Some(rules) = rules else {
        return;
    };
    let Ok(every) = sdk
        .chart()
        .tajika_yogas_many(annual, &teistro::House::ALL, rules)
    else {
        return;
    };
    for matter in &every {
        let at = |what: &str| {
            key(&format!(
                "-{}-matter-{}{what}",
                one.year,
                matter.house.get()
            ))
        };
        matter_said(report, &at, matter);
    }
}

/// One matter's Tajika yogas as every runner writes them, each row under
/// `at`: the question, the lords' pair, what could not be answered and
/// every yoga that held.
fn matter_said(report: &mut Report, at: &dyn Fn(&str) -> String, matter: &teistro::YearYogas) {
    put(
        report,
        &at(""),
        format!(
            "{} {}>{} {}",
            matter.sign.full_key(),
            matter.lagnesha.full_key(),
            matter.karyesha.full_key(),
            matter.same_lord
        ),
    );
    put(
        report,
        &at("-pair"),
        matter
            .between
            .as_ref()
            .map_or_else(|| String::from("-"), pair_said),
    );
    put(
        report,
        &at("-unanswered"),
        matter
            .unanswered
            .iter()
            .map(wire_key)
            .collect::<Vec<String>>()
            .join(","),
    );
    put(
        report,
        &at("-held"),
        matter
            .held
            .iter()
            .map(held_said)
            .collect::<Vec<String>>()
            .join(" "),
    );
}

/// A pair as every runner writes it; the degrees inside a string, so the
/// four must round them alike.
fn pair_said(pair: &teistro::Between) -> String {
    format!(
        "{}>{}:{}:{}:{:.6}",
        pair.faster.full_key(),
        pair.slower.full_key(),
        wire_key(&pair.drishti),
        pair.yoga
            .map_or_else(|| String::from("-"), |yoga| wire_key(&yoga)),
        pair.apart_deg
    )
}

/// A yoga that held, and what made it: the third planet, the one entering
/// the next sign, whether the pair's own relation did, its legs and the
/// lords' afflictions — `-` wherever there is none.
fn held_said(held: &teistro::Held) -> String {
    let graha = |one: Option<teistro::catalogue::Graha>| one.map_or("-", |graha| graha.full_key());
    let legs = held.legs.as_ref().map_or_else(
        || String::from("-"),
        |legs| {
            legs.iter()
                .map(pair_said)
                .collect::<Vec<String>>()
                .join("/")
        },
    );
    let afflictions = held.afflictions.map_or_else(
        || String::from("-"),
        |both| both.map(affliction_said).join("/"),
    );
    format!(
        "{}:{}:{}:{}:{legs}:{afflictions}",
        wire_key(&held.yoga),
        graha(held.through),
        graha(held.entering),
        if held.between.is_some() { "pair" } else { "-" },
    )
}

/// One lord's afflictions as the boundary spells its clauses (its
/// `TsAffliction` keys), `+`-joined, or `none`.
fn affliction_said(affliction: teistro::Affliction) -> String {
    let teistro::Affliction {
        graha: _,
        retrograde,
        combust,
        debilitated,
        trika,
        under_malefic,
    } = affliction;
    let said: Vec<&str> = [
        ("RETROGRADE", retrograde),
        ("COMBUST", combust),
        ("DEBILITATED", debilitated),
        ("TRIKA", trika),
        ("UNDER_MALEFIC", under_malefic),
    ]
    .into_iter()
    .filter_map(|(name, holds)| holds.then_some(name))
    .collect();
    if said.is_empty() {
        String::from("none")
    } else {
        said.join("+")
    }
}

fn the_points(report: &mut Report, index: usize, document: &teistro::Document) {
    let Some(points) = document.points.as_ref() else {
        return;
    };
    put(
        report,
        &format!("chart-{index}-point-count"),
        points.all().len().to_string(),
    );
    for (at, found) in points.all().iter().enumerate() {
        let key = |what: &str| format!("chart-{index}-point-{at}{what}");
        put(report, &key(""), found.point.full_key().to_owned());
        put(report, &key("-lon"), number(found.longitude_deg));
        put(report, &key("-sign"), found.sign.full_key().to_owned());
        put(
            report,
            &key("-sign-edge"),
            number(found.boundaries.sign_deg),
        );
    }
}

/// One chart's drishti, as the report prints them.
///
/// **Every one**, because the count differs from chart to chart -- two
/// charts of the same nine grahas hold 47 relations and 40 -- so a
/// runner that printed only the count would agree with the others while
/// the rows disagreed. It is why the boundary's section is ragged.
/// Every dasha the request named: its seed, its balance, every period to the
/// settings' depth and the chain running 5000 days after birth, the chain
/// asked of the cursor rebuilt from the document where the other three walk
/// the periods they decoded.
/// The strength measures as the other three print them.
fn the_strength(report: &mut Report, index: usize, document: &teistro::Document) {
    the_ashtakavarga(report, index, document);
    the_vimshopaka(report, index, document);
    the_vaiseshikamsa(report, index, document);
    the_dasha_phala(report, index, document);
    the_jaimini(report, index, document);
    the_avakahada(report, index, document);
    the_moment(report, index, document);
    the_shadbala(report, index, document);
    the_bhava_bala(report, index, document);
}

/// The Bhava bala as the other three print it: each bhava's lord and its
/// components.
fn the_bhava_bala(report: &mut Report, index: usize, document: &teistro::Document) {
    let Some(reading) = document.bhava_bala.as_ref() else {
        return;
    };
    for bhava in &reading.bhavas {
        let values = [
            bhava.adhipati,
            bhava.dig,
            bhava.drishti,
            bhava.special,
            bhava.virupas,
        ];
        put(
            report,
            &format!("chart-{index}-bhava-bala-{}", bhava.bhava),
            format!("{} {}", bhava.lord.full_key(), values.map(number).join(",")),
        );
    }
}

/// The Shadbala as the other three print it: each graha's seventeen
/// components, then its totals and whether it is strong.
fn the_shadbala(report: &mut Report, index: usize, document: &teistro::Document) {
    let Some(shadbala) = document.shadbala.as_ref() else {
        return;
    };
    for graha in &shadbala.grahas {
        let key = format!("chart-{index}-shadbala-{}", graha.graha.full_key());
        let (st, ka) = (&graha.sthana, &graha.kaala);
        let parts = [
            st.uchcha,
            st.saptavargaja,
            st.ojayugma,
            st.kendradi,
            st.drekkana,
            graha.dig,
            ka.nathonnatha,
            ka.paksha,
            ka.tribhaga,
            ka.abda,
            ka.masa,
            ka.vara,
            ka.hora,
            ka.ayana,
            ka.yuddha,
            graha.cheshta,
            graha.naisargika,
            graha.drik,
        ];
        put(report, &key, parts.map(number).join(","));
        put(
            report,
            &format!("{key}-total"),
            format!(
                "{},{},{},{},{},{},{},{}",
                number(graha.virupas),
                number(graha.rupas),
                number(graha.required_rupas),
                graha.strong,
                number(graha.ishta),
                number(graha.kashta),
                number(graha.subha_rashmi),
                number(graha.ashubha_rashmi)
            ),
        );
    }
}

/// The Vaiseshikamsa as the other three print it: each scheme's count and
/// name, and whether the graha is impaired.
fn the_vaiseshikamsa(report: &mut Report, index: usize, document: &teistro::Document) {
    let Some(reading) = document.vaiseshikamsa.as_ref() else {
        return;
    };
    for graha in &reading.grahas {
        let standings = [
            graha.shadvarga,
            graha.saptavarga,
            graha.dashavarga,
            graha.shodashavarga,
        ];
        let named = standings
            .map(|s| {
                format!(
                    "{}:{}",
                    s.good_vargas,
                    s.name.map_or("null", |n| n.full_key())
                )
            })
            .join(",");
        put(
            report,
            &format!("chart-{index}-vaiseshikamsa-{}", graha.graha.full_key()),
            format!("{named} {}", graha.impaired),
        );
    }
}

/// The dasha phala as the other three print it: the seven Subhankas, the
/// nature, the phase and the two flags.
fn the_dasha_phala(report: &mut Report, index: usize, document: &teistro::Document) {
    let Some(reading) = document.dasha_phala.as_ref() else {
        return;
    };
    for graha in &reading.grahas {
        put(
            report,
            &format!("chart-{index}-dasha-phala-{}", graha.graha.full_key()),
            format!(
                "{} {} {} {} {}",
                graha.subhankas.map(number).join(","),
                graha.nature.full_key(),
                wire_key(&graha.phase),
                graha.favourable,
                graha.unfavourable
            ),
        );
    }
}

/// The avakahada as the other three print it: the Moon's readings, then
/// the syllable it names the child by.
fn the_avakahada(report: &mut Report, index: usize, document: &teistro::Document) {
    let Some(read) = document.avakahada.as_ref() else {
        return;
    };
    put(
        report,
        &format!("chart-{index}-avakahada"),
        format!(
            "{} {} {} {} {} {} {} {} {}",
            read.nakshatra.full_key(),
            read.pada,
            read.rashi.full_key(),
            read.nakshatra_lord.full_key(),
            read.rashi_lord.full_key(),
            read.varna.full_key(),
            read.yoni.full_key(),
            read.gana.full_key(),
            read.nadi.full_key()
        ),
    );
    let syllable = &read.syllable;
    put(
        report,
        &format!("chart-{index}-avakahada-syllable"),
        format!(
            "{} {} {} {}",
            syllable.cell,
            syllable.devanagari,
            syllable.iast,
            wire_key(&syllable.varga)
        ),
    );
    let ghata = read.ghata;
    put(
        report,
        &format!("chart-{index}-avakahada-ghata"),
        format!(
            "{} {} {} {}",
            ghata.chandra.full_key(),
            ghata.tithi.full_key(),
            ghata.vara.full_key(),
            ghata.nakshatra.full_key()
        ),
    );
    let house = read
        .paya_by_house
        .map_or_else(|| "-".to_owned(), |paya| paya.full_key().to_owned());
    put(
        report,
        &format!("chart-{index}-avakahada-paya"),
        format!("{} {house}", read.paya_by_nakshatra.full_key()),
    );
}

/// The moment as the other three print it: the rising sign and its edges,
/// then the eclipse's kind and greatest moment, `-` for each that is absent.
fn the_moment(report: &mut Report, index: usize, document: &teistro::Document) {
    let Some(moment) = document.moment.as_ref() else {
        return;
    };
    let (kind, greatest) = match moment.eclipse {
        teistro::BirthEclipse::None => ("NONE", None),
        teistro::BirthEclipse::Lunar { greatest } => ("LUNAR", Some(greatest.get())),
        teistro::BirthEclipse::Solar { greatest } => ("SOLAR", Some(greatest.get())),
        teistro::BirthEclipse::Unjudged => ("UNJUDGED", None),
    };
    put(
        report,
        &format!("chart-{index}-moment"),
        format!(
            "{} {} {} {kind} {}",
            moment.rising.sign.full_key(),
            number_or_dash(moment.rising.rose.map(JulianDay::get)),
            number_or_dash(moment.rising.sets.map(JulianDay::get)),
            number_or_dash(greatest)
        ),
    );
    let count = |g: teistro::GhatiPala| format!("{}-{}-{}", g.ghati, g.pala, g.vipala);
    put(
        report,
        &format!("chart-{index}-moon-stay"),
        moment.nakshatra.map_or_else(
            || "-".to_owned(),
            |stay| {
                format!(
                    "{} {} {} {}",
                    number(stay.entered.get()),
                    number(stay.leaves.get()),
                    count(stay.bhayat),
                    count(stay.bhabhoga)
                )
            },
        ),
    );
}

/// Jaimini's significators as the other three print them: the karakamsha
/// with its houses in both charts, and the Brahma graha's rule, count, marks
/// and answer, `-` for each that is absent.
fn the_jaimini(report: &mut Report, index: usize, document: &teistro::Document) {
    let Some(reading) = document.jaimini.as_ref() else {
        return;
    };
    let (k, b) = (&reading.karakamsha, &reading.brahma);
    let houses = |of: [u8; 9]| of.map(|house| house.to_string()).join(",");
    put(
        report,
        &format!("chart-{index}-jaimini"),
        format!(
            "{} {} {} {}",
            k.atmakaraka.full_key(),
            k.sign.full_key(),
            houses(k.in_rasi),
            houses(k.in_navamsha)
        ),
    );
    let or_dash = |key: Option<String>| key.unwrap_or_else(|| "-".to_owned());
    let arudhas: Vec<String> = reading
        .graha_arudhas
        .iter()
        .map(|sign| or_dash(sign.map(|s| s.full_key().to_owned())))
        .collect();
    put(
        report,
        &format!("chart-{index}-graha-arudhas"),
        arudhas.join(","),
    );
    // The sthira karakas and karaka bhavas (BPHS ch. 32 vv. 18 to 24).
    for (at, karaka) in reading.sthira_karakas.iter().enumerate() {
        let candidates: Vec<&str> = karaka.candidates.iter().map(|g| g.full_key()).collect();
        put(
            report,
            &format!("chart-{index}-sthira-{at}"),
            format!(
                "{} {} {} {}",
                wire_key(&karaka.signification),
                candidates.join(","),
                karaka.graha.full_key(),
                wire_key(&karaka.chosen_by)
            ),
        );
    }
    for (at, bhava) in reading.karaka_bhavas.iter().enumerate() {
        put(
            report,
            &format!("chart-{index}-karaka-bhava-{at}"),
            format!(
                "{} {} {} {}",
                bhava.graha.full_key(),
                bhava.house.get(),
                wire_key(&bhava.signification),
                bhava.sign.full_key()
            ),
        );
    }
    let qualified: Vec<&str> = b.qualified.iter().map(|g| g.full_key()).collect();
    put(
        report,
        &format!("chart-{index}-brahma"),
        format!(
            "{} {} {} {} {} {}",
            wire_key(&b.rule),
            b.counted_from.full_key(),
            or_dash((!qualified.is_empty()).then(|| qualified.join(","))),
            or_dash(b.graha.map(|g| g.full_key().to_owned())),
            or_dash(b.passed_from.map(|g| g.full_key().to_owned())),
            or_dash(b.none.as_ref().map(wire_key)),
        ),
    );
}

/// The Vimshopaka as the other three print it: the scoring, and each
/// graha's four scores.
fn the_vimshopaka(report: &mut Report, index: usize, document: &teistro::Document) {
    let Some(vs) = document.vimshopaka.as_ref() else {
        return;
    };
    put(
        report,
        &format!("chart-{index}-vimshopaka"),
        wire_key(&vs.scoring),
    );
    for graha in &vs.grahas {
        put(
            report,
            &format!("chart-{index}-vimshopaka-{}", graha.graha.full_key()),
            [
                graha.shadvarga,
                graha.saptavarga,
                graha.dashavarga,
                graha.shodashavarga,
            ]
            .map(number)
            .join(","),
        );
    }
}

/// The Ashtakavarga as the other three print it: the reading, each graha's
/// bindus, reductions and pindas, and the chart's sums.
fn the_ashtakavarga(report: &mut Report, index: usize, document: &teistro::Document) {
    let Some(av) = document.ashtakavarga.as_ref() else {
        return;
    };
    let join = |values: &[u16]| {
        values
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    };
    put(
        report,
        &format!("chart-{index}-ashtakavarga"),
        format!(
            "{} {}",
            wire_key(&av.rules.shodhana),
            wire_key(&av.rules.ekadhipatya)
        ),
    );
    for graha in &av.grahas {
        let key = format!("chart-{index}-ashtakavarga-{}", graha.graha.full_key());
        put(report, &key, join(&graha.bindus.map(u16::from)));
        put(
            report,
            &format!("{key}-reduced"),
            graha
                .reduced
                .map_or_else(|| String::from("null"), |r| join(&r.map(u16::from))),
        );
        put(
            report,
            &format!("{key}-pindas"),
            format!(
                "{},{},{}",
                graha.rashi_pinda, graha.graha_pinda, graha.yoga_pinda
            ),
        );
    }
    put(
        report,
        &format!("chart-{index}-sarvashtakavarga"),
        format!(
            "{};{};{}",
            join(&av.sarva),
            join(&av.trikona),
            join(&av.reduced)
        ),
    );
}

fn the_dashas(report: &mut Report, sdk: &Context, index: usize, document: &teistro::Document) {
    let null = || String::from("null");
    put(
        report,
        &format!("chart-{index}-dasha-count"),
        document.dashas.len().to_string(),
    );
    for (at, dasha) in document.dashas.iter().enumerate() {
        let key = |what: &str| format!("chart-{index}-dasha-{at}{what}");
        put(report, &key(""), dasha.system.full_key());
        put(
            report,
            &key("-seed"),
            dasha
                .seed
                .map_or_else(null, |seed| seed.full_key().to_owned()),
        );
        put(
            report,
            &key("-first-lord"),
            dasha.first_lord.full_key().to_owned(),
        );
        put(report, &key("-overflow"), dasha.overflow.to_string());
        let balance = dasha.balance;
        put(
            report,
            &key("-balance"),
            balance.map_or_else(null, |b| wire_key(&b.method)),
        );
        put(
            report,
            &key("-remaining"),
            balance.map_or_else(null, |b| number(b.remaining)),
        );
        put(
            report,
            &key("-balance-days"),
            balance.map_or_else(null, |b| number(b.days)),
        );
        put(
            report,
            &key("-balance-written"),
            balance.map_or_else(null, |b| {
                let w = b.written;
                format!(
                    "{},{},{},{},{}",
                    w.years, w.months, w.days, w.hours, w.minutes
                )
            }),
        );
        let span = |end: fn(&Interval) -> f64| {
            dasha
                .moon_span
                .as_ref()
                .map_or_else(null, |span| number(end(span)))
        };
        put(report, &key("-moon-span-from"), span(|s| s.from.get()));
        put(report, &key("-moon-span-to"), span(|s| s.to.get()));
        put(report, &key("-depth"), dasha.depth.get().to_string());
        put(report, &key("-periods"), dasha.periods.len().to_string());
        // The first two levels of every period: enough to hold the order,
        // the signs, the lords and the shares, without printing a tree of
        // every depth four times.
        for (k, period) in dasha.periods.iter().enumerate() {
            if period.path.matches('/').count() > 1 {
                continue;
            }
            let sign = period
                .sign
                .map_or_else(String::new, |sign| format!(" {}", sign.full_key()));
            put(
                report,
                &key(&format!("-period-{k}")),
                format!("{}{sign} {}", period.path, period.lord.full_key()),
            );
            put(
                report,
                &key(&format!("-period-{k}-from")),
                number(period.interval.from.get()),
            );
            put(
                report,
                &key(&format!("-period-{k}-to")),
                number(period.interval.to.get()),
            );
        }
        let chain = sdk.chart().dasha(document, &dasha.system).map_or_else(
            |error| format!("refused: {error}"),
            |cursor| {
                let instant = JulianDay::literal(document.foundation.instant.get() + 5000.0);
                cursor
                    .at(instant, dasha.depth)
                    .iter()
                    .map(|period| period.path.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            },
        );
        put(report, &key("-at"), chain);
    }
}

fn the_drishti(report: &mut Report, index: usize, document: &teistro::Document) {
    let Some(aspects) = document.aspects.as_ref() else {
        return;
    };
    put(
        report,
        &format!("chart-{index}-aspect-count"),
        aspects.all().len().to_string(),
    );
    for (at, drishti) in aspects.all().iter().enumerate() {
        let key = |what: &str| format!("chart-{index}-aspect-{at}{what}");
        put(
            report,
            &key(""),
            format!("{}>{}", drishti.from.full_key(), drishti.to.full_key()),
        );
        put(report, &key("-houses"), drishti.houses.to_string());
        put(report, &key("-strength"), wire_key(&drishti.strength));
        put(
            report,
            &key("-from-sign"),
            number(drishti.from_edge.sign_deg),
        );
        put(report, &key("-to-sign"), number(drishti.to_edge.sign_deg));
    }
    for (at, gaze) in aspects.sphuta().iter().enumerate() {
        let key = |what: &str| format!("chart-{index}-sphuta-{at}{what}");
        put(
            report,
            &key(""),
            format!("{}>{}", gaze.from.full_key(), gaze.to.full_key()),
        );
        put(report, &key("-virupas"), number(gaze.virupas));
    }
    for (at, gaze) in aspects.rashi().iter().enumerate() {
        let signs: Vec<&str> = gaze.signs.iter().map(|sign| sign.full_key()).collect();
        put(
            report,
            &format!("chart-{index}-rashi-{at}"),
            format!("{}:{}", gaze.graha.full_key(), signs.join(",")),
        );
    }
}

/// A local day's every field, under the same keys for a chart's day and
/// an almanac's, because every binding hands back one record for both.
fn put_day(report: &mut Report, prefix: &str, day: &LocalDay) {
    let key = |what: &str| format!("{prefix}-{what}");
    put(report, &key("vara"), day.vara.full_key().to_owned());
    put(report, &key("sunrise"), number(day.sunrise.get()));
    put(report, &key("sunset"), number(day.sunset.get()));
    put(report, &key("next-sunrise"), number(day.next_sunrise.get()));
    put(
        report,
        &key("date"),
        format!("{}-{}-{}", day.date.year, day.date.month, day.date.day),
    );
    put(
        report,
        &key("calendar"),
        day.date.calendar.full_key().to_owned(),
    );
    put(
        report,
        &key("era"),
        day.date
            .era
            .map_or_else(|| String::from("none"), |era| era.era.full_key().to_owned()),
    );
    put(
        report,
        &key("era-year"),
        day.date.era.map_or(0, |era| era.year).to_string(),
    );
    put(report, &key("resolution"), wire_key(&day.date.resolution));
    put(
        report,
        &key("polar"),
        match day.state {
            DayState::Normal => String::from("none"),
            DayState::Polar { kind, policy } => {
                format!("{}/{}", wire_key(&kind), wire_key(&policy))
            }
        },
    );
    put(
        report,
        &key("convention"),
        match day.convention {
            SunriseConvention::Named { which } => wire_key(&which),
            SunriseConvention::Custom { altitude_deg } => {
                format!("custom {}", number(altitude_deg))
            }
            SunriseConvention::Atmospheric { which, air } => {
                let air = air.at(day.place.altitude);
                format!(
                    "{} {} hPa {} C",
                    wire_key(&which),
                    number(air.pressure_hpa),
                    number(air.temperature_c)
                )
            }
        },
    );
}

/// One day of the almanac, as the report prints it.
fn one_day(report: &mut Report, index: usize, day: &teistro_panchanga::almanac::Panchanga) {
    put_day(report, &format!("day-{index}"), &day.day);
    put(
        report,
        &format!("day-{index}-window-from"),
        number(day.window.from.get()),
    );
    put(
        report,
        &format!("day-{index}-window-to"),
        number(day.window.to.get()),
    );
    one_day_shape(report, index, day);
}

/// One day's month, ayana, omens and the muhurtas it may not have.
fn one_day_shape(report: &mut Report, index: usize, day: &teistro_panchanga::almanac::Panchanga) {
    // The month, the ayana, the omens and the muhurtas that a day
    // may not have -- an absent value must be **absent** in all
    // four, not nought in one.
    for (what, value) in [
        ("month", day.month.month.full_key().to_owned()),
        ("amanta", day.month.amanta.full_key().to_owned()),
        ("purnimanta", day.month.purnimanta.full_key().to_owned()),
        ("paksha", day.month.paksha.full_key().to_owned()),
        ("convention", wire_key(&day.month.convention)),
        ("month-kind", wire_key(&day.month.kind)),
        ("ayana", day.sun.ayana.full_key().to_owned()),
        ("ritu", day.sun.ritu.full_key().to_owned()),
        ("disha-shool", day.omens.disha_shool.full_key().to_owned()),
    ] {
        put(report, &format!("day-{index}-{what}"), value);
    }
    let absent_or = |value: Option<f64>| value.map_or_else(|| String::from("none"), number);
    put(
        report,
        &format!("day-{index}-sankranti"),
        absent_or(day.sun.sankranti.map(teistro::quantity::JulianDay::get)),
    );
    put(
        report,
        &format!("day-{index}-abhijit"),
        absent_or(day.muhurtas.abhijit.map(|span| span.from.get())),
    );
    put(
        report,
        &format!("day-{index}-abhijit-effective"),
        if day.muhurtas.abhijit.is_none() {
            String::from("none")
        } else {
            day.muhurtas.abhijit_effective.to_string()
        },
    );
    put(
        report,
        &format!("day-{index}-brahma"),
        absent_or(day.muhurtas.brahma.map(|span| span.from.get())),
    );

    // The counts are what the ragged layout turns on: a prefix sum
    // off by a day would leave these agreeing and the spans below
    // disagreeing.
    for (what, count) in [
        ("tithi", day.limbs.tithi.len()),
        ("nakshatra", day.limbs.nakshatra.len()),
        ("yoga", day.limbs.yoga.len()),
        ("karana", day.limbs.karana.len()),
        ("kaala", day.kaalas.len()),
        ("choghadiya", day.choghadiya.len()),
        ("hora", day.horas.len()),
        ("moon-event", day.moon.rises.len() + day.moon.sets.len()),
        ("panchaka", day.omens.panchaka.len()),
        ("moon-sign", day.moon.signs.len()),
        ("sun-sign", day.sun.signs.len()),
        ("muhurta-yoga", day.omens.yogas.len()),
        ("varjyam", day.omens.varjyam.len()),
        ("nakshatra-shool", day.nakshatra_shool().len()),
        ("chandra-vasa", day.chandra_vasa().len()),
        ("chandrashtama", day.chandrashtama().len()),
        ("amrit-kalam", day.omens.amrit_kalam.len()),
        ("agni-vasa", day.agni_vasa().len()),
        ("ashubha-yoga", day.ashubha_yogas().len()),
        ("bhadra-vasa", day.bhadra_vasa().len()),
        ("shiva-vasa", day.shiva_vasa.len()),
        ("named-panchaka", usize::from(day.named_panchaka.is_some())),
        ("rahu-vasa", day.rahu_vasa().len()),
        ("punya-kala", usize::from(day.punya_kala.is_some())),
        (
            "maha-punya-kala",
            day.punya_kala
                .iter()
                .filter_map(teistro_panchanga::punya::PunyaKala::maha_span)
                .count(),
        ),
    ] {
        put(
            report,
            &format!("day-{index}-{what}-count"),
            count.to_string(),
        );
    }
    one_day_limbs(report, index, day);
    one_day_items(report, index, day);
}

/// One day's periods, item by item: the kaalas, the first choghadiya,
/// the horas at both ends, the muhurtas and what the Moon did.
///
/// Counted above and **named** here, because a count agreeing is not the
/// same as the items agreeing: two lists of three can hold different
/// threes. The horas are read at both ends for the same reason a chart
/// section walks two charts -- a list built backwards agrees on its
/// length and on nothing else.
fn one_day_items(report: &mut Report, index: usize, day: &teistro_panchanga::almanac::Panchanga) {
    for (at, kaala) in day.kaalas.iter().enumerate() {
        put(
            report,
            &format!("day-{index}-kaala-{at}"),
            kaala.kaala.full_key().to_owned(),
        );
        put(
            report,
            &format!("day-{index}-kaala-{at}-from"),
            number(kaala.at.from.get()),
        );
    }
    if let Some(first) = day.horas.first() {
        put(
            report,
            &format!("day-{index}-hora-0-lord"),
            first.lord.full_key().to_owned(),
        );
        put(
            report,
            &format!("day-{index}-hora-0-start"),
            number(first.start.get()),
        );
    }
    if let Some(last) = day.horas.last() {
        put(
            report,
            &format!("day-{index}-hora-23-lord"),
            last.lord.full_key().to_owned(),
        );
    }
    if let Some(first) = day.choghadiya.first() {
        put(
            report,
            &format!("day-{index}-choghadiya-0"),
            first.choghadiya.full_key().to_owned(),
        );
        put(
            report,
            &format!("day-{index}-choghadiya-0-daytime"),
            first.is_daytime.to_string(),
        );
    }
    // The other three read one flat list of thirty with a `daylight`
    // flag, where this surface has the daylight's fifteen and the
    // night's fifteen apart. So the count is the sum, the first is the
    // daylight's first, and "is the last one a daylight muhurta" is
    // "does this day have no night" -- which is the polar case and
    // nothing else.
    put(
        report,
        &format!("day-{index}-muhurta-count"),
        (day.muhurtas.daylight.len() + day.muhurtas.night.len()).to_string(),
    );
    if let Some(first) = day.muhurtas.daylight.first() {
        put(
            report,
            &format!("day-{index}-muhurta-0-from"),
            number(first.from.get()),
        );
    }
    put(
        report,
        &format!("day-{index}-muhurta-last-daylight"),
        day.muhurtas.night.is_empty().to_string(),
    );
    // A durmuhurta is a flag on its muhurta's row at the boundary, so the
    // bindings name it by its half and number from the rows' order.
    let durmuhurtas: Vec<String> = day
        .durmuhurtas
        .iter()
        .map(|censured| {
            let half = if censured.is_daytime { 'D' } else { 'N' };
            format!("{half}{}", censured.number)
        })
        .collect();
    put(
        report,
        &format!("day-{index}-durmuhurtas"),
        durmuhurtas.join(" "),
    );
    // A rise and a set are two lists here and one discriminated list at
    // the boundary, concatenated rises first -- so the flattening is
    // what the other three decode, and this is it in reverse.
    for (at, (kind, instant)) in day
        .moon
        .rises
        .iter()
        .map(|at| ("RISE", at))
        .chain(day.moon.sets.iter().map(|at| ("SET", at)))
        .enumerate()
    {
        put(
            report,
            &format!("day-{index}-moon-{at}-kind"),
            kind.to_owned(),
        );
        put(
            report,
            &format!("day-{index}-moon-{at}-instant"),
            number(instant.get()),
        );
    }
}

/// One span of one limb, flattened so the four lists can be walked as
/// one: the member's key, when it ran, the part inside the day, which of
/// the day's sunrises it held, and its end in ghatis from sunrise.
type LimbSpan = (
    String,
    Interval,
    Interval,
    teistro::Sunrises,
    teistro::GhatiPala,
);

/// A limb's span as `LimbSpan` holds it.
fn limb_span<T>(
    day: &teistro_panchanga::almanac::Panchanga,
    span: &teistro::Span<T>,
    key: &str,
) -> LimbSpan {
    (
        key.to_owned(),
        span.whole,
        span.inside,
        day.sunrises(span),
        day.ghati_pala(span.whole.to).expect("an end the day reads"),
    )
}

/// Every span of one limb as `LimbSpan`s, each member by its full key.
fn limb_spans<T: teistro::catalogue::Catalogued>(
    day: &teistro_panchanga::almanac::Panchanga,
    spans: &[teistro::Span<T>],
) -> Vec<LimbSpan> {
    spans
        .iter()
        .map(|span| limb_span(day, span, &span.member.full_key()))
        .collect()
}

/// One day's limb spans, which are the bulk of its rows.
fn one_day_limbs(report: &mut Report, index: usize, day: &teistro_panchanga::almanac::Panchanga) {
    // And every span of every moving limb, member and bounds.
    let punya_kala: Vec<_> = day.punya_kala.iter().map(|kala| kala.span).collect();
    let maha_punya_kala: Vec<_> = day
        .punya_kala
        .iter()
        .filter_map(teistro_panchanga::punya::PunyaKala::maha_span)
        .collect();
    let named_panchaka: Vec<_> = day.named_panchaka.into_iter().collect();
    let limbs: [(&str, Vec<LimbSpan>); 17] = [
        ("tithi", limb_spans(day, &day.limbs.tithi)),
        ("nakshatra", limb_spans(day, &day.limbs.nakshatra)),
        ("yoga", limb_spans(day, &day.limbs.yoga)),
        ("karana", limb_spans(day, &day.limbs.karana)),
        ("varjyam", limb_spans(day, &day.omens.varjyam)),
        ("nakshatra-shool", limb_spans(day, &day.nakshatra_shool())),
        ("chandra-vasa", limb_spans(day, &day.chandra_vasa())),
        ("chandrashtama", limb_spans(day, &day.chandrashtama())),
        ("amrit-kalam", limb_spans(day, &day.omens.amrit_kalam)),
        ("agni-vasa", limb_spans(day, &day.agni_vasa())),
        ("ashubha-yoga", limb_spans(day, &day.ashubha_yogas())),
        ("bhadra-vasa", limb_spans(day, &day.bhadra_vasa())),
        ("shiva-vasa", limb_spans(day, &day.shiva_vasa)),
        ("named-panchaka", limb_spans(day, &named_panchaka)),
        ("rahu-vasa", limb_spans(day, &day.rahu_vasa())),
        ("punya-kala", limb_spans(day, &punya_kala)),
        ("maha-punya-kala", limb_spans(day, &maha_punya_kala)),
    ];
    for (what, spans) in &limbs {
        for (at, (member, whole, inside, sunrises, ends)) in spans.iter().enumerate() {
            put(report, &format!("day-{index}-{what}-{at}"), member.clone());
            put(
                report,
                &format!("day-{index}-{what}-{at}-whole-from"),
                number(whole.from.get()),
            );
            put(
                report,
                &format!("day-{index}-{what}-{at}-inside-to"),
                number(inside.to.get()),
            );
            put(
                report,
                &format!("day-{index}-{what}-{at}-sunrises"),
                wire_key(sunrises),
            );
            put(
                report,
                &format!("day-{index}-{what}-{at}-ends"),
                format!("{}-{}-{}", ends.ghati, ends.pala, ends.vipala),
            );
        }
    }
}

/// Each member's own content hash, as a member of a batch handed out alone
/// carries it: the hash of what the batch lists for it — a chart's document
/// with what it answers by rule, a day's panchanga — which the other three
/// read off the blob's `content_hashes` section.
fn own_hashes(report: &mut Report, what: &str, hashes: &[teistro::Hash]) {
    for (index, hash) in hashes.iter().enumerate() {
        put(
            report,
            &format!("{what}-{index}-content-hash"),
            hash.to_string(),
        );
    }
}

/// An almanac over three days, as the report prints it.
///
/// Three, because a day's lists are ragged and two consecutive days with
/// the same counts would not exercise the offsets -- the same reason the
/// other three runners ask for three.
fn an_almanac(report: &mut Report, geo: &Context, place: &Place, offset: UtcOffset) {
    let from = CalendarDate::defined(Calendar::Gregorian, 2024, 6, 17);
    let to = CalendarDate::defined(Calendar::Gregorian, 2024, 6, 19);
    let (week, own) = geo
        .almanac()
        .of_each(&from, &to, place, offset)
        .expect("the test provider");
    put(report, "almanac-days", week.value.len().to_string());
    if let Some(first) = week.value.first() {
        put(report, "almanac-model-fnv", fnv(&first.day.model));
    }
    put(
        report,
        "almanac-provenance-fnv",
        fnv(&teistro::canonical_json(&week.provenance)),
    );
    put(
        report,
        "almanac-calendar",
        from.calendar.full_key().to_owned(),
    );
    put(report, "almanac-place-lat", number(place.latitude.get()));

    for (index, day) in week.value.iter().enumerate() {
        one_day(report, index, day);
    }
    own_hashes(report, "day", &own);

    // `day` is the range of one, unwrapped, and must agree with it.
    let one = geo
        .almanac()
        .day(&from, place, offset)
        .expect("the test provider");
    put(
        report,
        "almanac-single-agrees",
        week.value
            .first()
            .is_some_and(|first| {
                first.day.sunrise.get().to_bits() == one.value.day.sunrise.get().to_bits()
            })
            .to_string(),
    );
}

/// A rule of a consumer's own the runners hand in beside the shipped pack:
/// Lakshmi puja on whichever day holds the new moon at sunrise.
const OWN_RULE: &str = r#"{"key":"LAKSHMI_PUJA","source":"the tithi at sunrise","month":"masa.ASHWINA","tithi":"tithi.AMAVASYA","at":{"window":"SUNRISE"},"decide":[],"otherwise":"LATER"}"#;

/// A following rule of a consumer's own the runners hand in beside the
/// Nepal pack: an observance two days after Lakshmi puja's.
const OWN_FOLLOWING: &str =
    r#"{"key":"TWO_AFTER","source":"two days after Lakshmi puja","after":"LAKSHMI_PUJA","days":2}"#;

/// Two dated rules of a consumer's own the runners hand in beside the
/// Nepal pack: the first of Kartik, a Bikram Sambat date, and October's
/// last Sunday, a weekday counted back from a Gregorian month's end.
/// One published set with each action, as every runner asks it: a `SET`
/// moving Lakshmi puja, a `WITHDRAW`, an `ADD` and a `SET` no occurrence
/// takes.
const PUBLISHED_SET: &str = r#"{"format":"teistro.published/1","publisher":"a patro printed in Nepal","id":"np-2081","version":3,"entries":[{"action":"SET","rule":"LAKSHMI_PUJA","day":{"calendar":"GREGORIAN","year":2024,"month":11,"day":2},"source":"p. 1"},{"action":"WITHDRAW","rule":"VIJAYA_DASHAMI","day":{"calendar":"GREGORIAN","year":2024,"month":10,"day":12},"source":"p. 2"},{"action":"ADD","key":"MINE","day":{"calendar":"GREGORIAN","year":2024,"month":10,"day":20},"names":{"en-Latn":"Mine"},"source":"p. 3"},{"action":"SET","rule":"HOLIKA","day":{"calendar":"GREGORIAN","year":2024,"month":10,"day":25},"source":"p. 4"}]}"#;

/// A rule kept on the tenth of Rabi II by the tabular Hijri calendar,
/// asked with the calendar moved a day toward a sighting: 14 October 2024
/// by the table, 13 October moved.
/// Two festival groups over Dharmasindhu's pack: the Navaratra, whose
/// span crosses the range's first day, and Deepavali's three days
/// (`03-design/festival-groups.md`).
const OWN_GROUPS: &str = r#"[{"key":"NAVARATRA","members":["NAVARATRA_ARAMBHA","MAHA_NAVAMI","VIJAYA_DASHAMI"],"main":"VIJAYA_DASHAMI","source":"a test"},{"key":"DEEPAVALI","members":["LAKSHMI_PUJA","BALI_PRATIPADA","YAMA_DWITIYA"],"main":"LAKSHMI_PUJA","source":"a test"}]"#;
const OWN_HIJRI: &str = r#"{"key":"RABI_II_TENTH","source":"the tenth of Rabi II","civilDate":{"calendar":"calendar.HIJRI_TABULAR","month":4,"day":10}}"#;
const OWN_DATED: &str = r#"{"key":"KARTIK_FIRST","source":"the first of Kartik","civilDate":{"calendar":"calendar.BIKRAM_SAMBAT","month":7,"day":1}},{"key":"LAST_SUNDAY","source":"October's last Sunday","civilWeekday":{"calendar":"calendar.GREGORIAN","month":10,"weekday":"vara.RAVIVARA","nth":-1}}"#;

/// An Ekadashi fast's parana as one parity column, "-" for none.
fn parana(parana: Option<&teistro::festival::Parana>) -> String {
    parana.map_or_else(
        || "-".to_owned(),
        |parana| {
            let kept = parana.kept.map_or_else(
                || "-".to_owned(),
                |kept| {
                    format!(
                        "{} {} {} {}",
                        number(kept.span.from.get()),
                        number(kept.span.to.get()),
                        tag(&kept.from_by),
                        tag(&kept.to_by)
                    )
                },
            );
            format!(
                "{}-{} {} {kept}",
                parana.day.month,
                parana.day.day,
                parana.tithi.full_key()
            )
        },
    )
}

/// The festivals a panchanga request carries, the shipped pack, the pack
/// amended by a rule of the consumer's own and the Nepal pack with a
/// following rule of the consumer's own, as the report prints them.
///
/// 2024-10-10..11-03 at the test provider holds Vijaya Dashami, Lakshmi
/// puja and two Ekadashis, so an observance's case, guard and dates and a
/// fast's vedha and excess cross every layer, and the amended pack proves
/// a rule is replaced by its key; the Nepal pack's counted day proves a
/// following rule's `after` and `days` cross too.
/// What published sets did to a festival answer, printed only where they
/// did it, so an answer asked without sets prints as it did.
fn put_published(
    report: &mut Report,
    key: &dyn Fn(&str) -> String,
    answer: &teistro::festival::Observances,
) {
    for (k, observance) in answer.observances.iter().enumerate() {
        let Some(p) = &observance.published else {
            continue;
        };
        let computed = p.computed.as_ref().map_or_else(
            || "-".to_owned(),
            |day| format!("{}-{}", day.month, day.day),
        );
        put(
            report,
            &key(&format!("-published-{k}")),
            format!(
                "{} {} {} {} {computed}",
                observance.rule,
                tag(&p.status),
                p.set,
                p.version
            ),
        );
    }
    for (k, added) in answer.added.iter().enumerate() {
        put(
            report,
            &key(&format!("-added-{k}")),
            format!(
                "{} {}-{} {}",
                added.key, added.day.month, added.day.day, added.published.set
            ),
        );
    }
    for (k, unplaced) in answer.unplaced.iter().enumerate() {
        put(
            report,
            &key(&format!("-unplaced-{k}")),
            format!(
                "{} {} {} {}-{}",
                unplaced.set, unplaced.entry, unplaced.rule, unplaced.day.month, unplaced.day.day
            ),
        );
    }
    for (k, applied) in answer.applied.iter().enumerate() {
        put(
            report,
            &key(&format!("-applied-{k}")),
            format!("{} {} {}", applied.id, applied.version, applied.hash),
        );
    }
}

fn festivals(report: &mut Report, geo: &Context, place: &Place, offset: UtcOffset) {
    let from = CalendarDate::defined(Calendar::Gregorian, 2024, 10, 10);
    let to = CalendarDate::defined(Calendar::Gregorian, 2024, 11, 3);
    for (name, rules) in [
        ("shipped", r#""DHARMASINDHU""#.to_owned()),
        ("amended", format!(r#"["DHARMASINDHU",{OWN_RULE}]"#)),
        ("nepal", format!(r#"["NEPAL",{OWN_FOLLOWING}]"#)),
        ("dated", format!(r#"["NEPAL",{OWN_DATED}]"#)),
        ("hijri", format!(r#"[{OWN_HIJRI}],"hijriOffset":1"#)),
        (
            "published",
            format!(r#""DHARMASINDHU","published":[{PUBLISHED_SET}]"#),
        ),
        (
            "grouped",
            format!(r#""DHARMASINDHU","groups":{OWN_GROUPS}"#),
        ),
    ] {
        let asked = teistro::FestivalRequest::from_json(&format!(r#"{{"rules":{rules}}}"#))
            .expect("a festival request");
        let answer = geo
            .almanac()
            .festivals(&from, &to, place, offset, &asked)
            .expect("the test provider")
            .value;
        put_festivals(report, name, &answer);
    }
    // A month the test provider's 2023 doubles: a monthly rule kept in its
    // adhika month says which month rule placed it (SR-93).
    let asked = teistro::FestivalRequest::from_json(r#"{"rules":"DHARMASINDHU"}"#)
        .expect("a festival request");
    let answer = geo
        .almanac()
        .festivals(
            &CalendarDate::defined(Calendar::Gregorian, 2023, 8, 20),
            &CalendarDate::defined(Calendar::Gregorian, 2023, 9, 10),
            place,
            offset,
            &asked,
        )
        .expect("the test provider")
        .value;
    put_festivals(report, "malamasa", &answer);
}

/// A festival answer's counts, hash, every observance, Ekadashi fast and
/// dated day, and what published sets did, as every runner prints them.
fn put_festivals(report: &mut Report, name: &str, answer: &teistro::festival::Observances) {
    let key = |what: &str| format!("festivals-{name}{what}");
    put(
        report,
        &key("-counts"),
        format!("{} {}", answer.observances.len(), answer.unjudged.len()),
    );
    // The boundary seals the full-keyed value, so the hash every
    // binding reads is of that.
    let written = answer.in_full().expect("a written answer");
    put(
        report,
        &key("-hash"),
        teistro_core::envelope::content_hash(&written).to_string(),
    );
    for (k, observance) in answer.observances.iter().enumerate() {
        let by = match &observance.decided_by {
            teistro::festival::Decided::Guard { index } => format!("guard:{index}"),
            teistro::festival::Decided::Otherwise => "otherwise".to_owned(),
            teistro::festival::Decided::After { rule, days } => format!("after:{rule}:{days}"),
            teistro::festival::Decided::Ekadashi { pierced, excess } => format!(
                "ekadashi:{}:{}",
                if *pierced { "pierced" } else { "pure" },
                tag(excess)
            ),
        };
        let [earlier, later] = &observance.extents;
        put(
            report,
            &key(&format!("-{k}")),
            format!(
                "{} {} {} {}-{} {} {by} {} {} {} {} {}",
                observance.rule,
                observance.month.full_key(),
                observance.adhika,
                observance.day.month,
                observance.day.day,
                tag(&observance.case),
                tag(&observance.choice),
                number(observance.tithi.from.get()),
                number(earlier.held),
                number(later.held),
                observance
                    .malamasa
                    .as_ref()
                    .map_or("-", |placed| placed.clause.key()),
            ),
        );
    }
    for (k, fast) in answer.ekadashis.iter().enumerate() {
        put(
            report,
            &key(&format!("-ekadashi-{k}")),
            format!(
                "{} {} {} {} {}-{} {} {} {} {} {} {}",
                fast.rule,
                fast.tithi.full_key(),
                fast.month.full_key(),
                fast.adhika,
                fast.day.month,
                fast.day.day,
                fast.pierced_at.as_ref().map_or_else(|| "-".to_owned(), tag),
                fast.pierced,
                tag(&fast.excess),
                tag(&fast.choice),
                number(fast.tithis[1].from.get()),
                parana(fast.parana.as_ref()),
            ),
        );
    }
    for (k, kept) in answer.dated.iter().enumerate() {
        put(
            report,
            &key(&format!("-dated-{k}")),
            format!(
                "{} {}-{} {} {}-{}",
                kept.rule,
                kept.day.month,
                kept.day.day,
                kept.on.calendar.full_key(),
                kept.on.month,
                kept.on.day,
            ),
        );
    }
    put_published(report, &key, answer);
    put_groups(report, &key, answer);
}

/// A festival answer's group spans, printed only where there are some, so
/// an answer asked without groups prints as it did: each span's group,
/// main member and bounds, its members' days and its days, a gap as `-`.
fn put_groups(
    report: &mut Report,
    key: &dyn Fn(&str) -> String,
    answer: &teistro::festival::Observances,
) {
    let on = |day: &CalendarDate| format!("{}-{}", day.month, day.day);
    for (k, span) in answer.groups.iter().enumerate() {
        put(
            report,
            &key(&format!("-group-{k}")),
            format!(
                "{} {} {} {}",
                span.group,
                span.main,
                on(&span.first),
                on(&span.last)
            ),
        );
        let members: Vec<String> = span
            .members
            .iter()
            .map(|m| {
                format!(
                    "{}:{}",
                    m.rule,
                    m.day.as_ref().map_or_else(|| "-".to_owned(), on)
                )
            })
            .collect();
        put(
            report,
            &key(&format!("-group-{k}-members")),
            members.join(" "),
        );
        let days: Vec<String> = span
            .days
            .iter()
            .map(|d| {
                let held = if d.gap {
                    "-".to_owned()
                } else {
                    d.members.join("+")
                };
                format!("{}:{held}", on(&d.day))
            })
            .collect();
        put(report, &key(&format!("-group-{k}-days")), days.join(" "));
    }
}

/// `festivals.observer` (`03-design/festival-traditions.md`): the
/// Vaishnava's Ekadashi alone of *Dharmasindhu*'s three, over the
/// festivals' range, by the setting alone.
fn festival_observer(report: &mut Report, place: &Place, offset: UtcOffset) {
    let vaishnava = Context::builder()
        .profile("parashari-classical")
        .ephemeris([Ephemeris::Test])
        .settings_json(r#"{"festivals": {"observer": "VAISHNAVA"}}"#)
        .build()
        .expect("a shipped profile and a knob");
    let answer = vaishnava
        .almanac()
        .festivals(
            &CalendarDate::defined(Calendar::Gregorian, 2024, 10, 10),
            &CalendarDate::defined(Calendar::Gregorian, 2024, 11, 3),
            place,
            offset,
            &teistro::FestivalRequest::from(teistro::FestivalPack::Dharmasindhu),
        )
        .expect("the test provider")
        .value;
    let fasts: Vec<String> = answer
        .ekadashis
        .iter()
        .map(|fast| format!("{} {}-{}", fast.rule, fast.day.month, fast.day.day))
        .collect();
    put(report, "festivals-observer", fasts.join(","));
}

/// The lunar years a panchanga request carries, as the report prints them.
///
/// 2024-03-20..04-20 at the test provider holds a Chaitra Shukla
/// Pratipada, so two years, their bounds and their Jovian years cross
/// every layer.
fn lunar_years(report: &mut Report, geo: &Context, place: &Place, offset: UtcOffset) {
    let from = CalendarDate::defined(Calendar::Gregorian, 2024, 3, 20);
    let to = CalendarDate::defined(Calendar::Gregorian, 2024, 4, 20);
    let years = geo
        .almanac()
        .years(&from, &to, place, offset)
        .expect("the test provider")
        .value;
    put(report, "years-count", years.len().to_string());
    // The boundary seals the full-keyed value, so the hash every binding
    // reads is of that.
    let written = teistro::LunarYear::in_full(&years).expect("written years");
    put(
        report,
        "years-hash",
        teistro_core::envelope::content_hash(&written).to_string(),
    );
    for (k, year) in years.iter().enumerate() {
        put(
            report,
            &format!("years-{k}"),
            format!(
                "{} {} {} {} {} {} {} {} {} {}",
                year.samvatsara.full_key(),
                tag(&year.count),
                year.vikrama,
                year.shaka,
                year.kali,
                year.vira_nirvana,
                number(year.opened.get()),
                number(year.began.get()),
                number(year.ended.get()),
                year.lupta.map_or("-", |lupta| lupta.full_key()),
            ),
        );
        put(
            report,
            &format!("years-{k}-jovian"),
            listed(year.jovian.iter().map(|jovian| {
                format!(
                    "{}:{}:{}",
                    jovian.member.full_key(),
                    jovian.count,
                    number(jovian.from.get())
                )
            })),
        );
        put(
            report,
            &format!("years-{k}-rulers"),
            listed(year.rulers.iter().map(|ruler| {
                let readings: Vec<String> = ruler
                    .readings
                    .iter()
                    .map(|reading| {
                        format!("{}={}", reading.rule.full_key(), reading.lord.full_key())
                    })
                    .collect();
                format!(
                    "{}:{}:{}",
                    ruler.office.full_key(),
                    number(ruler.event.get()),
                    readings.join(",")
                )
            })),
        );
    }
}

/// The Nepal Sambat dates a panchanga request carries, as the report
/// prints them.
///
/// 2024-10-30..11-03 at the test provider holds Kartika's new moon, where
/// the year turns.
/// The requests every runner sends for the almanac's rites, as a binding
/// writes them: a sankalpa, a period of impurity and the first year after
/// a death at Kathmandu, and the reasons a published day differs at
/// Pokhara with Kathmandu beside it.
const SANKALPA_ASKED: &str = r#"{"at":2461055.59375,"latitudeDeg":27.7172,"longitudeDeg":85.324,"altitudeM":1400,"utcOffsetSeconds":20700,"ayana":"TROPICAL"}"#;
const ASHAUCH_ASKED: &str = r#"{"latitudeDeg":27.7172,"longitudeDeg":85.324,"altitudeM":1337,"utcOffsetSeconds":20700,"request":{"key":"grandfather","relation":"SAPINDA","event":{"event":"DEATH","at":2461051.677083}}}"#;
const FIRST_YEAR_ASKED: &str = r#"{"latitudeDeg":27.7172,"longitudeDeg":85.324,"altitudeM":1337,"utcOffsetSeconds":20700,"request":{"key":"grandfather","at":2461051.677083,"firstAbdika":"ELEVENTH_DAY","firstYearAdhika":"NIJA"}}"#;
const REASONS_ASKED: &str = r#"{"first":{"year":2026,"month":10,"day":10},"last":{"year":2026,"month":10,"day":12},"latitudeDeg":28.2096,"longitudeDeg":83.9856,"altitudeM":827,"utcOffsetSeconds":20700,"festivals":{"rules":"NEPAL","published":[{"format":"teistro.published/1","publisher":"a patro printed in Nepal","id":"np-2083","version":3,"entries":[{"action":"SET","rule":"NAVARATRA_ARAMBHA","day":{"calendar":"GREGORIAN","year":2026,"month":10,"day":11},"source":"p. 41"}]}]},"places":[{"name":"Kathmandu","latitudeDeg":27.7172,"longitudeDeg":85.324,"altitudeM":1400,"utcOffsetSeconds":20700}]}"#;
/// The signed pack the bindings' own tests pin
/// (`crates/sdk/tests/signed_pack.rs`): its bytes, signature and key.
const SIGNED_PACK: &str = r#"{"format":"teistro.published/1","publisher":"a patro printed in Nepal","id":"np-2083","version":3,"entries":[{"action":"SET","rule":"GHATASTHAPANA","day":{"calendar":"GREGORIAN","year":2026,"month":10,"day":11},"source":"p. 41"}]}"#;
const SIGNED_SIGNATURE: &str = "cae87f1a99d4869d5ba41086cd6ceba8cdb035fd11225f53e09882e98423e21332fb40c9ad564380fb9abcdf4c21cb2726f80fb692511b9593f0f9e60fbe320e";
/// A one-zone pack of an imagined release, signed under [`SIGNED_KEY`], so a
/// provenance naming `2099a` can only have come from the pack.
const ZONE_PACK: &str = r#"{"format":"teistro.zones/1","version":"2099a","zones":{"Asia/Kathmandu":"VFppZjIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQAAAAEAAAAAAAAAVFppZjIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAAAAAwAAABD/////ofJ9hAAAAAAeGDCoAQIAAE/8AAAAAE1YAAQAAFDcAApMTVQAKzA1MzAAKzA1NDUACjwrMDU0NT4tNTo0NQo="},"links":{"Asia/Katmandu":"Asia/Kathmandu"}}"#;
const ZONE_PACK_SIGNATURE: &str = "73a4a729d2d30fdf174da7411bf20d8ff297231d816d0004b7435b6e7b70449d2e128616f7fb7cdcb2d6d0aecab2e1a287f806da782520c99bfe770dd0b9b406";
const SIGNED_KEY: &str = "ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c";

/// Hex as bytes, for the pinned vector.
fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|at| {
            text.get(at..at + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                .expect("hex")
        })
        .collect()
}

/// A field of a written record, `null` when it has none.
fn field<'a>(record: &'a serde_json::Value, name: &str) -> &'a serde_json::Value {
    record.get(name).unwrap_or(&serde_json::Value::Null)
}

/// A day as the rites print it, from its written record.
fn written_day(day: &serde_json::Value) -> String {
    format!(
        "{}-{}-{}",
        field(day, "year"),
        field(day, "month"),
        field(day, "day")
    )
}

/// A written record's members, by name, as their full keys.
fn written_keys(record: &serde_json::Value, names: &[&str]) -> String {
    names
        .iter()
        .map(|name| field(record, name).as_str().unwrap_or("-"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The count of a written record's list.
fn written_len(record: &serde_json::Value, name: &str) -> usize {
    field(record, name).as_array().map_or(0, Vec::len)
}

/// The week every binding asks a digest of: one seal is one set of bytes.
const DIGEST_ASKED: &str = r#"{"first":{"year":2025,"month":10,"day":1},"days":7,"latitudeDeg":27.7172,"longitudeDeg":85.324,"altitudeM":1400,"utcOffsetSeconds":20700,"festivals":{"rules":"NEPAL"}}"#;

/// The almanac's rites: each answer's content hash, which proves the same
/// request reached the same answer, and a line of its fields, which proves
/// each binding read it.
fn the_rites(report: &mut Report, geo: &Context) {
    let almanac = geo.almanac();
    let digest = almanac
        .digest(&teistro::DigestRequest::from_json(DIGEST_ASKED).expect("a request"))
        .expect("a digest");
    let seal = digest.value.len().saturating_sub(64);
    put(
        report,
        "rites-digest-seal",
        String::from_utf8_lossy(digest.value.get(seal..).unwrap_or_default()).into_owned(),
    );
    let sankalpa = almanac
        .sankalpa_request(&teistro::SankalpaRequest::from_json(SANKALPA_ASKED).expect("a request"))
        .expect("a sankalpa");
    put(
        report,
        "rites-sankalpa-hash",
        sankalpa.provenance.content_hash.to_string(),
    );
    // The same request by name, brief: it keeps the answer key.
    let brief = teistro::records::record("almanac.sankalpa")
        .expect("every build carries it")
        .answer_at(geo, SANKALPA_ASKED, teistro::records::Detail::Brief)
        .expect("a brief sankalpa")
        .envelope()
        .expect("an envelope");
    put(
        report,
        "rites-record-brief-key",
        brief
            .pointer("/provenance/answer_key")
            .and_then(serde_json::Value::as_str)
            .expect("a brief keeps its answer key")
            .to_owned(),
    );
    put(
        report,
        "rites-sankalpa",
        format!(
            "{} {}",
            written_day(field(&sankalpa.value, "date")),
            written_keys(&sankalpa.value, &["vara", "paksha", "tithi", "nakshatra"])
        ),
    );
    // The same rite asked on Kathmandu's zone in 1985 and in 2026: each
    // instant read at the offset the zone had then.
    let zoned: Vec<String> = [2_446_217.770_833_f64, 2_461_055.593_75]
        .iter()
        .map(|at| {
            let asked = format!(
                r#"{{"at":{at},"latitudeDeg":27.7172,"longitudeDeg":85.324,"altitudeM":1400,"zone":{{"kind":"IANA","zone":"Asia/Kathmandu"}}}}"#
            );
            let answer = almanac
                .sankalpa_request(&teistro::SankalpaRequest::from_json(&asked).expect("a request"))
                .expect("a sankalpa on a zone");
            let clock = answer.provenance.time.clock.as_ref().expect("a zone's clock");
            clock.offset.seconds().to_string()
        })
        .collect();
    put(report, "requests-in-zone", zoned.join(" "));
    let ashauch = almanac
        .ashauch_query(&teistro::AshauchQuery::from_json(ASHAUCH_ASKED).expect("a query"))
        .expect("an ashauch");
    put(
        report,
        "rites-ashauch-hash",
        ashauch.provenance.content_hash.to_string(),
    );
    let instant = |name: &str| number(field(&ashauch.value, name).as_f64().unwrap_or(f64::NAN));
    put(
        report,
        "rites-ashauch",
        format!(
            "{} {} {}",
            instant("start"),
            instant("end"),
            field(&ashauch.value, "days")
                .as_u64()
                .map_or_else(|| "none".to_owned(), |days| days.to_string())
        ),
    );
    let year = almanac
        .first_year_query(&teistro::FirstYearQuery::from_json(FIRST_YEAR_ASKED).expect("a query"))
        .expect("a first year");
    put(
        report,
        "rites-first-year-hash",
        year.provenance.content_hash.to_string(),
    );
    put(
        report,
        "rites-first-year",
        format!(
            "{} {} {} {}",
            written_day(field(&year.value, "dayOne")),
            written_day(field(&year.value, "eleventhDay")),
            written_day(field(&year.value, "sapindana")),
            written_len(&year.value, "rites")
        ),
    );
}

/// A publisher's corrections, as the reasons a published day differs
/// and as a set read from a signed pack, and the Tibetan year, which
/// every binding names in full.
fn the_published_and_tibetan(report: &mut Report, geo: &Context) {
    let reasons = geo
        .almanac()
        .published_reasons_request(
            &[],
            &teistro::PublishedReasonsRequest::from_json(REASONS_ASKED).expect("a request"),
        )
        .expect("the reasons");
    put(
        report,
        "rites-published-reasons-hash",
        reasons.provenance.content_hash.to_string(),
    );
    put(
        report,
        "rites-published-reasons",
        written_len(&reasons.value, "reasons").to_string(),
    );
    let set = geo
        .almanac()
        .published_from_signed(
            SIGNED_PACK.as_bytes(),
            &unhex(SIGNED_SIGNATURE),
            &unhex(SIGNED_KEY),
            3,
        )
        .expect("the pinned vector verifies");
    put(
        report,
        "rites-published-signed",
        format!(
            "{} {} {} {}",
            set.id,
            set.version,
            set.entries.len(),
            set.publisher
        ),
    );
    let tibetan = geo.calendar().tibetan_year(2026).expect("a Tibetan year");
    put(
        report,
        "calendar-tibetan-year",
        format!(
            "{} {} {} {} {} {} {}",
            tibetan.year,
            tibetan.rabjung,
            tibetan.year_in_rabjung,
            tibetan.samvatsara.full_key(),
            tibetan.element.full_key(),
            tibetan.gender.full_key(),
            tibetan.animal.full_key()
        ),
    );
}

fn day_sky(report: &mut Report, geo: &Context, place: &Place, offset: UtcOffset) {
    let from = CalendarDate::defined(Calendar::Gregorian, 2024, 10, 30);
    let to = CalendarDate::defined(Calendar::Gregorian, 2024, 10, 31);
    let step = teistro::day_sky::SkyStep::of_minutes(60).expect("an hour");
    let answer = geo
        .almanac()
        .asked(
            &from,
            &to,
            place,
            offset,
            &AlmanacRequest::new().with_sky(step),
        )
        .expect("the test provider");
    let sections = answer.sections().expect("written sections");
    let written = sections.sky.expect("the sky was asked");
    put(
        report,
        "day-sky-hash",
        written.provenance.content_hash.to_string(),
    );
    let skies = answer.sky.expect("the sky was asked");
    put(
        report,
        "day-sky",
        listed(skies.value.iter().map(|day| {
            format!(
                "{}:{}:{}:{}",
                tag(&day.sun.state),
                day.sun.track.len(),
                tag(&day.moon.state),
                day.moon.track.len()
            )
        })),
    );
}

fn nepal_sambat(report: &mut Report, geo: &Context, place: &Place, offset: UtcOffset) {
    let from = CalendarDate::defined(Calendar::Gregorian, 2024, 10, 30);
    let to = CalendarDate::defined(Calendar::Gregorian, 2024, 11, 3);
    let dates: Vec<teistro::NepalSambatDate> = geo
        .almanac()
        .of(&from, &to, place, offset)
        .expect("the test provider")
        .value
        .iter()
        .map(teistro::Panchanga::nepal_sambat)
        .collect();
    // The boundary seals the full-keyed value, so the hash every binding
    // reads is of that.
    let written = teistro::NepalSambatDate::in_full(&dates).expect("written dates");
    put(
        report,
        "nepal-sambat-hash",
        teistro_core::envelope::content_hash(&written).to_string(),
    );
    put(
        report,
        "nepal-sambat",
        listed(dates.iter().map(|date| {
            format!(
                "{}:{}:{}:{}:{}",
                date.year,
                date.month,
                tag(&date.kind),
                date.paksha.full_key(),
                date.day
            )
        })),
    );
}

/// A chart's Black Moon Lilith as the report prints it, or `none`.
fn lilith_line(lilith: Option<&teistro::LilithPosition>) -> String {
    lilith.map_or_else(
        || "none".to_owned(),
        |lilith| {
            format!(
                "{} {} {} {} {} {} {}",
                wire_key(&lilith.apogee),
                number(lilith.longitude_deg),
                number(lilith.latitude_deg),
                number(lilith.distance_au),
                number(lilith.speed_deg_per_day),
                lilith.house.bhava,
                lilith.placement.bhava
            )
        },
    )
}

/// Two Kathmandu noons on its zone: 1985 on +05:30 and 2026 on +05:45,
/// each chart its own, and the provenance stating the first birth's clock.
fn the_chart_in_zone(report: &mut Report, sky: &Context, place: &Place) {
    let births = [
        JulianDay::<Utc>::literal(2_446_217.770_833),
        JulianDay::<Utc>::literal(2_461_192.760_417),
    ];
    let charts = sky
        .chart()
        .readings(
            &births,
            &ChartRequest::in_zone(*place, ZoneSpec::iana("Asia/Kathmandu")),
        )
        .expect("charts on a zone's clock");
    let stated = charts
        .provenance
        .time
        .clock
        .as_ref()
        .expect("a zone's clock");
    let offsets: Vec<String> = charts
        .value
        .iter()
        .map(|chart| {
            let clock = chart.foundation.clock.as_ref().expect("a zone's clock");
            clock.offset.seconds().to_string()
        })
        .collect();
    put(
        report,
        "chart-in-zone",
        format!(
            "{} {} {}",
            offsets.join(" "),
            stated.offset.seconds(),
            stated.tzdb_version
        ),
    );
}

/// The osculating Lilith of two charts over the built-in sky, which the
/// test provider cannot place (`03-design/lilith.md`): the apogee with a
/// latitude, a distance and a retrograde motion, so every column moves,
/// and two charts, so a section read with the wrong stride shows.
fn the_zones(report: &mut Report, place: &Place, offset: UtcOffset) {
    let sky = Context::builder()
        .profile("nepali-drik")
        .ephemeris([Ephemeris::Builtin])
        .build()
        .expect("a context over the built-in sky");
    let line = |zones: &teistro::ZoneDatabase| {
        let source = match zones.source {
            teistro::ZoneDatabaseSource::Embedded => "EMBEDDED",
            teistro::ZoneDatabaseSource::Pack => "PACK",
            teistro::ZoneDatabaseSource::Provider => "PROVIDER",
        };
        format!(
            "{source} {} {} {}",
            zones.version, zones.zones, zones.bundled
        )
    };
    put(
        report,
        "time-zone-database",
        line(&sky.time().zone_database()),
    );
    // Before the pack replaces the database.
    the_chart_in_zone(report, &sky, place);
    let packs = [
        sky.almanac().change_pack().map(|pack| pack.hash),
        sky.almanac().sunrise_pack().map(|pack| pack.hash),
    ]
    .map(|hash| hash.map_or_else(|| "none".to_owned(), |hash| hash.to_string()));
    put(report, "almanac-packs-held", packs.join(" "));
    let loaded = sky
        .time()
        .load_zones(
            ZONE_PACK.as_bytes(),
            &unhex(ZONE_PACK_SIGNATURE),
            &unhex(SIGNED_KEY),
            "2099a",
        )
        .expect("the pinned vector verifies");
    put(report, "time-zone-pack", line(&loaded));
    let day = CalendarDate::defined(Calendar::Gregorian, 2026, 11, 1);
    let zoned = sky
        .almanac()
        .in_zone(
            &day,
            &day,
            place,
            &ZoneSpec::iana("Asia/Kathmandu"),
            &teistro::AlmanacRequest::new(),
        )
        .expect("a day on a zone's clock");
    let clock = zoned.days.provenance.time.clock.expect("a zone's clock");
    put(
        report,
        "almanac-in-zone",
        format!(
            "{} {} {}",
            clock.offset.seconds(),
            clock.abbreviation.unwrap_or_default(),
            clock.tzdb_version
        ),
    );
    let changes = sky
        .almanac()
        .changes(&teistro::ChangesRequest {
            first: day,
            last: CalendarDate::defined(Calendar::Gregorian, 2026, 11, 2),
            place: *place,
            clock: teistro::DayClock::Offset(offset),
            kinds: Vec::new(),
        })
        .expect("the change points");
    let first = changes.value.points.first().expect("a change in two days");
    put(
        report,
        "almanac-changes",
        format!(
            "{} {} {} {}",
            changes.value.points.len(),
            wire_key(&first.kind),
            first.from,
            first.to
        ),
    );
    the_cells(report, &sky, place, offset);
}

/// November 2026's calendar cells (`03-design/month-cells.md`): how many,
/// the first's sunrise tithi and kind, then how many cells are kshaya and
/// vriddhi and how many tithis end in the month.
fn the_cells(report: &mut Report, sky: &Context, place: &Place, offset: UtcOffset) {
    let cells = sky
        .almanac()
        .cells(&teistro::CellsRequest {
            first: CalendarDate::defined(Calendar::Gregorian, 2026, 11, 1),
            last: CalendarDate::defined(Calendar::Gregorian, 2026, 11, 30),
            place: *place,
            clock: teistro::DayClock::Offset(offset),
            festivals: None,
        })
        .expect("a month of cells")
        .value
        .cells;
    let counted = |kind: teistro::CellKind| cells.iter().filter(|cell| cell.kind == kind).count();
    let opening = cells.first().expect("a cell a date");
    put(
        report,
        "almanac-cells",
        format!(
            "{} {} {} {} {} {}",
            cells.len(),
            opening.tithi.full_key(),
            tag(&opening.kind),
            counted(teistro::CellKind::Kshaya),
            counted(teistro::CellKind::Vriddhi),
            cells.iter().map(|cell| cell.ends.len()).sum::<usize>()
        ),
    );
}

fn the_lilith(report: &mut Report, place: &Place, offset: UtcOffset) {
    let sky = Context::builder()
        .profile("western-tropical-default")
        .ephemeris([Ephemeris::Builtin])
        .build()
        .expect("a context over the built-in sky");
    let instants = [
        JulianDay::<Utc>::literal(2_451_545.0),
        JulianDay::<Utc>::literal(2_460_676.5),
    ];
    let request = ChartRequest::at(*place, offset)
        .with_kind(ChartKind::Natal)
        .with_lilith(teistro::Apogee::Osculating);
    let read = sky
        .chart()
        .readings(&instants, &request)
        .expect("the built-in sky places the apogee");
    for (k, document) in read.value.iter().enumerate() {
        put(
            report,
            &format!("lilith-{k}"),
            lilith_line(document.foundation.lilith.as_ref()),
        );
    }
}

/// A day's lagna table and homa ahuti, asked beside the day: 15 June 2025
/// at Kathmandu over the built-in sky, each sign's span
/// (`03-design/amrit-kalam-and-lagnas.md` §2) and each graha's share
/// (crux C751).
fn lagnas(report: &mut Report, place: &Place, offset: UtcOffset) {
    let sky = Context::builder()
        .profile("nepali-drik")
        .ephemeris([Ephemeris::Builtin])
        .build()
        .expect("a context over the built-in sky");
    let date = CalendarDate::defined(Calendar::Gregorian, 2025, 6, 15);
    let answer = sky
        .almanac()
        .asked(
            &date,
            &date,
            place,
            offset,
            &AlmanacRequest::new().with_lagnas().with_homa_ahuti(),
        )
        .expect("the built-in sky's lagnas");
    let day = answer
        .days
        .value
        .first()
        .expect("a range of one day answers one");
    put(report, "lagnas-count", day.lagnas.len().to_string());
    put(report, "homa-ahuti-count", day.homa_ahuti.len().to_string());
    let tables = [
        (
            "lagnas",
            day.lagnas
                .iter()
                .map(|span| (span.member.full_key(), span.whole, span.inside))
                .collect::<Vec<_>>(),
        ),
        (
            "homa-ahuti",
            day.homa_ahuti
                .iter()
                .map(|span| (span.member.full_key(), span.whole, span.inside))
                .collect(),
        ),
    ];
    for (name, table) in tables {
        for (j, (member, whole, inside)) in table.into_iter().enumerate() {
            put(
                report,
                &format!("{name}-{j}"),
                format!(
                    "{member} {} {} {} {}",
                    number(whole.from.get()),
                    number(whole.to.get()),
                    number(inside.from.get()),
                    number(inside.to.get()),
                ),
            );
        }
    }
}

/// A day's markers, asked beside the day: 11 June 2025 at Kathmandu over
/// the built-in sky, the full Moon passing from Jyeshtha in Scorpio to Mula
/// (`03-design/day-markers.md` §3). The members only: where a marker
/// begins is where the Moon's star or sign changes, which the compact
/// tier moves by a second or so.
fn markers(report: &mut Report, place: &Place, offset: UtcOffset) {
    let sky = Context::builder()
        .profile("nepali-drik")
        .ephemeris([Ephemeris::Builtin])
        .build()
        .expect("a context over the built-in sky");
    let date = CalendarDate::defined(Calendar::Gregorian, 2025, 6, 11);
    let answer = sky
        .almanac()
        .asked(
            &date,
            &date,
            place,
            offset,
            &AlmanacRequest::new()
                .with_markers()
                .with_gowri()
                .with_velas()
                .with_uncertainty(),
        )
        .expect("the built-in sky's markers");
    let day = answer
        .days
        .value
        .first()
        .expect("a range of one day answers one");
    put(
        report,
        "markers",
        day.markers
            .iter()
            .map(|span| span.member.full_key())
            .collect::<Vec<_>>()
            .join(" "),
    );
    // And its Gowri panchangam, the names only for the same reason.
    put(
        report,
        "gowri",
        day.gowri
            .iter()
            .map(|part| part.gowri.full_key())
            .collect::<Vec<_>>()
            .join(" "),
    );
    // And its vara vela, kaala vela and kaala ratri (#533).
    put(
        report,
        "velas",
        day.velas
            .iter()
            .map(|part| part.vela.full_key())
            .collect::<Vec<_>>()
            .join(" "),
    );
    // And its times' band from Delta T (SR-104): the band's key, Delta T,
    // and the limbs', the sunrise's and the moonrise's one-sigma bands.
    let band = day.uncertainty.expect("asked for");
    put(report, "uncertainty.band", band.band.key().to_owned());
    // Each number its own line, so it is compared as a number.
    put(report, "uncertainty.delta-t", number(band.delta_t_seconds));
    put(
        report,
        "uncertainty.limbs",
        number_or_dash(band.limbs_seconds),
    );
    put(
        report,
        "uncertainty.sunrise",
        number_or_dash(band.sunrise_seconds),
    );
    put(
        report,
        "uncertainty.moonrise",
        number_or_dash(band.moonrise_seconds),
    );
}

/// Ashwini's navatara chakra, every row `star:tara:round:special`, the
/// special star `-` where the count names none
/// (`03-design/navatara-chakra.md`).
fn navatara(report: &mut Report, sdk: &Context) {
    put(
        report,
        "navatara",
        sdk.almanac()
            .navatara(Nakshatra::Ashwini)
            .iter()
            .map(|row| {
                format!(
                    "{}:{}:{}:{}",
                    row.nakshatra.full_key(),
                    tag(&row.tara),
                    row.cycle,
                    row.special
                        .map_or_else(|| String::from("-"), |star| tag(&star))
                )
            })
            .collect::<Vec<_>>()
            .join(" "),
    );
}

/// The sky at Kathmandu at 18:00 UTC on 31 October 2026 over the built-in
/// sky (`03-design/sky-view.md`): the hash, each list's length, the Moon
/// and the ascendant.
fn sky_view(report: &mut Report) {
    let sky = Context::builder()
        .profile("nepali-drik")
        .ephemeris([Ephemeris::Builtin])
        .build()
        .expect("a context over the built-in sky");
    let asked = teistro::SkyViewRequest::from_json(
        r#"{"latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "at": 2461345.25}"#,
    )
    .expect("a sky view request");
    let found = sky
        .almanac()
        .sky_view(&asked)
        .expect("the built-in sky draws the sky");
    // The boundary seals the full-keyed value, as it does the eclipses.
    let written = sky
        .almanac()
        .sky_view_query(&asked)
        .expect("the built-in sky draws the sky");
    put(
        report,
        "sky-view-hash",
        written.provenance.content_hash.to_string(),
    );
    let value = &found.value;
    put(
        report,
        "sky-view-count",
        format!(
            "{} {} {} {}",
            value.grahas.len(),
            value.stars.len(),
            value.ecliptic.len(),
            value.horizon.len()
        ),
    );
    let moon = value.graha(Graha::Moon).expect("the Moon was asked");
    put(
        report,
        "sky-view-moon",
        format!(
            "{} {} {}",
            number(moon.altitude_deg),
            number(moon.refracted_altitude_deg),
            number(moon.azimuth_deg)
        ),
    );
    let ascendant = value
        .ecliptic
        .iter()
        .find(|point| point.kind == teistro::sky_view::EclipticPointKind::Ascendant)
        .expect("an ascendant");
    put(
        report,
        "sky-view-ascendant",
        format!(
            "{} {}",
            number(ascendant.longitude_deg),
            number(ascendant.azimuth_deg)
        ),
    );
}

/// The sky at Kathmandu at 18:00 UTC on 31 October 2026 seen through a
/// phone's camera facing east-south-east, tipped up and turned
/// (`03-design/sky-pose.md`): the hash, the vertical field, how many of
/// each list are in view, the Moon's placement and the ascendant's.
fn sky_pose(report: &mut Report) {
    let sky = Context::builder()
        .profile("nepali-drik")
        .ephemeris([Ephemeris::Builtin])
        .build()
        .expect("a context over the built-in sky");
    let asked = teistro::SkyPoseRequest::from_json(
        r#"{"latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "at": 2461345.25,
            "pose": {"azimuthDeg": 100, "altitudeDeg": 25, "rollDeg": -12, "horizontalFovDeg": 66, "aspectRatio": 0.5625}}"#,
    )
    .expect("a sky pose request");
    let found = sky
        .almanac()
        .sky_pose(&asked)
        .expect("the built-in sky draws the sky");
    let written = sky
        .almanac()
        .sky_pose_query(&asked)
        .expect("the built-in sky draws the sky");
    put(
        report,
        "sky-pose-hash",
        written.provenance.content_hash.to_string(),
    );
    let value = &found.value;
    put(report, "sky-pose-vertical", number(value.vertical_fov_deg));
    let seen = |placements: &[teistro::sky_pose::Placement]| {
        placements.iter().filter(|placed| placed.in_view).count()
    };
    put(
        report,
        "sky-pose-in-view",
        format!(
            "{} {} {} {}",
            seen(&value.screen.grahas),
            seen(&value.screen.stars),
            seen(&value.screen.ecliptic),
            seen(&value.screen.horizon)
        ),
    );
    let placed = |placement: &teistro::sky_pose::Placement| {
        format!(
            "{} {} {} {}",
            placement.in_view,
            placement.x.map_or_else(|| String::from("null"), number),
            placement.y.map_or_else(|| String::from("null"), number),
            number(placement.off_axis_deg)
        )
    };
    let moon = value
        .sky
        .grahas
        .iter()
        .position(|one| one.graha == Graha::Moon)
        .and_then(|at| value.screen.grahas.get(at))
        .expect("the Moon was asked");
    put(report, "sky-pose-moon", placed(moon));
    let (_, rising) = value.ascendant().expect("an ascendant");
    put(report, "sky-pose-ascendant", placed(rising));
}

/// The panchanga's own longitudes at two instants in Kathmandu over the
/// built-in sky (`03-design/panchanga-reach.md` §3): the hash, then each
/// instant's Sun, Moon, elongation and yoga sum, and its tithi, nakshatra
/// and yoga keys.
fn limb_angles(report: &mut Report) {
    let sky = Context::builder()
        .profile("nepali-drik")
        .ephemeris([Ephemeris::Builtin])
        .build()
        .expect("a context over the built-in sky");
    let asked = teistro::LimbAnglesRequest::from_json(
        r#"{"instants": [2461345.25, 2461360.5], "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400}"#,
    )
    .expect("a limb angles request");
    let found = sky
        .almanac()
        .limb_angles_request(&asked)
        .expect("the built-in sky reads the angles");
    put(
        report,
        "limb-angles-hash",
        found.provenance.content_hash.to_string(),
    );
    put_list(
        report,
        "limb-angles",
        found.value.iter().map(|one| {
            format!(
                "{} {} {} {} {} {} {}",
                number(one.sun_deg),
                number(one.moon_deg),
                number(one.elongation_deg),
                number(one.yoga_deg),
                one.tithi().key(),
                one.nakshatra().key(),
                one.yoga().key()
            )
        }),
    );
}

/// The blackouts the Sun and the Moon make over 2026 by `nepali-drik`,
/// days read at +05:45 (`03-design/panchanga-reach.md` §2): the hash, then
/// each blackout's kind and its bounds.
fn blackouts(report: &mut Report) {
    let sky = Context::builder()
        .profile("nepali-drik")
        .ephemeris([Ephemeris::Builtin])
        .build()
        .expect("a context over the built-in sky");
    let asked = teistro::BlackoutsRequest::from_json(
        r#"{"first": {"year": 2026, "month": 1, "day": 1}, "last": {"year": 2026, "month": 12, "day": 31},
            "utcOffsetSeconds": 20700, "kinds": ["CHATURMAS", "ADHIKA_MASA", "KHARMAS"]}"#,
    )
    .expect("a blackouts request");
    let written = sky
        .almanac()
        .blackouts_request(&asked)
        .expect("the built-in sky reads the season");
    put(
        report,
        "blackouts-hash",
        written.provenance.content_hash.to_string(),
    );
    let found = sky
        .almanac()
        .blackouts(
            &asked.first,
            &asked.last,
            UtcOffset::try_from_seconds(20700).expect("+05:45"),
            &asked.kinds,
        )
        .expect("the built-in sky reads the season");
    put_list(
        report,
        "blackouts",
        found.value.iter().map(|one| {
            format!(
                "{} {} {}",
                one.kind.key(),
                number(one.at.from.get()),
                number(one.at.to.get())
            )
        }),
    );
}

/// The gloss's 29 by 7 hastas under *Muhurta Chintamani* for Anuradha's
/// owner and under *Samarangana* for Bharani's: each quantity
/// `QUANTITY:count`, then `vyaya:` its kind and `tara:` the owner's tara
/// (`-` where none), then each clause `CLAUSE:holds`
/// (`03-design/aayadi.md`).
fn aayadi(report: &mut Report, sdk: &Context) {
    use teistro::muhurta::aayadi::AayadiSystem;
    let read = |system, owner| {
        let asked = teistro::AayadiRequest {
            system,
            length: 29,
            breadth: 7,
            owner: Some(owner),
            measure: None,
        };
        let reading = sdk.almanac().aayadi(&asked).expect("a measure in range");
        let quantities = reading
            .quantities
            .iter()
            .map(|reckoned| format!("{}:{}", tag(&reckoned.quantity), reckoned.count));
        let clauses = reading
            .clauses
            .iter()
            .map(|judged| format!("{}:{}", tag(&judged.clause), judged.holds));
        let vyaya = reading
            .vyaya
            .map_or_else(|| String::from("-"), |kind| kind.full_key().to_owned());
        let tara = reading
            .tara
            .map_or_else(|| String::from("-"), |counted| tag(&counted));
        quantities
            .chain([format!("vyaya:{vyaya}"), format!("tara:{tara}")])
            .chain(clauses)
            .collect::<Vec<_>>()
            .join(" ")
    };
    put(
        report,
        "aayadi_chintamani",
        read(AayadiSystem::Chintamani, Nakshatra::Anuradha),
    );
    put(
        report,
        "aayadi_samarangana",
        read(AayadiSystem::Samarangana, Nakshatra::Bharani),
    );
}

/// The moonrise convention, one setting of its own (SR-102): Kathmandu on
/// 5 January 2026 over the built-in sky under `nepali-drik`, whose day
/// opens at the disc's centre with refraction while its Moon rises by the
/// upper limb; then the Moon asked for the centre too, and both under the
/// horizon model's refracted dip (`day.horizon`, SR-113).
const MOONRISE_CASES: [(&str, &str); 3] = [
    ("own", "{}"),
    (
        "centre",
        r#"{"day":{"moonrise":{"kind":"NAMED","which":"CENTRE_REFRACTION"}}}"#,
    ),
    ("dipped", r#"{"day":{"horizon":{"dip":"REFRACTED"}}}"#),
];

/// The day's sunrise and first moonrise under each of [`MOONRISE_CASES`].
fn moonrise_conventions(report: &mut Report, place: &Place, offset: UtcOffset) {
    let date = CalendarDate::defined(Calendar::Gregorian, 2026, 1, 5);
    for (name, patch) in MOONRISE_CASES {
        let sky = Context::builder()
            .profile("nepali-drik")
            .ephemeris([Ephemeris::Builtin])
            .settings_json(patch)
            .build()
            .expect("a context over the built-in sky");
        let days = sky
            .almanac()
            .of(&date, &date, place, offset)
            .expect("the built-in sky gives the day")
            .value;
        let day = days.first().expect("one day");
        let rise = day.moon.rises.first().map_or(0.0, |at| at.get());
        put(
            report,
            &format!("moonrise-{name}"),
            format!("{} {}", number(day.day.sunrise.get()), number(rise)),
        );
    }
}

/// The eclipses a panchanga request carries, as the report prints them.
///
/// September 2025 at Kathmandu over the built-in sky, which the test
/// provider cannot complete: a total lunar eclipse seen whole and a
/// partial solar one the place does not see (`03-design/eclipses.md`).
fn eclipses(report: &mut Report, place: &Place, offset: UtcOffset) {
    let sky = Context::builder()
        .profile("nepali-drik")
        .ephemeris([Ephemeris::Builtin])
        .build()
        .expect("a context over the built-in sky");
    let found = sky
        .almanac()
        .eclipses(
            &CalendarDate::defined(Calendar::Gregorian, 2025, 9, 1),
            &CalendarDate::defined(Calendar::Gregorian, 2025, 9, 30),
            place,
            offset,
        )
        .expect("the built-in sky finds eclipses");
    // The boundary seals the full-keyed value, as it does the years.
    let written = found.value.in_full().expect("written eclipses");
    put(
        report,
        "eclipses-hash",
        teistro_core::envelope::content_hash(&written).to_string(),
    );
    let value = &found.value;
    put(
        report,
        "eclipses-count",
        format!("{} {}", value.lunar.len(), value.solar.len()),
    );
    for (
        k,
        LunarHere {
            eclipse,
            here,
            vedha,
        },
    ) in value.lunar.iter().enumerate()
    {
        put(
            report,
            &format!("eclipses-lunar-{k}"),
            format!(
                "{} {} {} {} {} {}",
                eclipse.kind.full_key().to_owned(),
                tag(&eclipse.shadow),
                number(eclipse.greatest.get()),
                number(eclipse.gamma),
                number(eclipse.umbral_magnitude),
                number(eclipse.penumbral_magnitude),
            ),
        );
        let c = &eclipse.contacts;
        put(
            report,
            &format!("eclipses-lunar-{k}-contacts"),
            [Some(c.p1), c.u1, c.u2, c.u3, c.u4, Some(c.p4)]
                .map(maybe_at)
                .join(" "),
        );
        let mut line = [
            Some(&here.p1),
            here.u1.as_ref(),
            here.u2.as_ref(),
            Some(&here.greatest),
            here.u3.as_ref(),
            here.u4.as_ref(),
            Some(&here.p4),
        ]
        .map(moment)
        .to_vec();
        line.push(seen(here.seen.as_ref()));
        line.push(seen(here.umbral_seen.as_ref()));
        put(report, &format!("eclipses-lunar-{k}-here"), line.join(" "));
        let largest = &here.seen_maximum;
        put(
            report,
            &format!("eclipses-lunar-{k}-seen-maximum"),
            format!(
                "{} {} {} {}",
                largest.why.key(),
                moment(largest.moment.as_ref()),
                number_or_dash(largest.umbral_magnitude),
                number_or_dash(largest.penumbral_magnitude),
            ),
        );
        put(
            report,
            &format!("eclipses-lunar-{k}-vedha"),
            stretch(*vedha),
        );
    }
    solar_eclipses(report, &value.solar);
}

/// A contact, or `-` for one the eclipse never reaches.
fn maybe_at(at: Option<JulianDay<Ut1>>) -> String {
    at.map_or_else(|| "-".to_owned(), |at| number(at.get()))
}

/// A moment at the place as `at@altitude`, or `-`.
fn moment(m: Option<&LocalMoment>) -> String {
    m.map_or_else(
        || "-".to_owned(),
        |m| format!("{}@{}", number(m.at.get()), number(m.altitude_deg)),
    )
}

/// The stretch seen as `from..to`, or `-`.
fn seen(s: Option<&Visible>) -> String {
    s.map_or_else(
        || "-".to_owned(),
        |s| format!("{}..{}", number(s.from.get()), number(s.to.get())),
    )
}

/// The solar eclipses of [`eclipses`], as the report prints them.
fn solar_eclipses(report: &mut Report, solar: &[SolarHere]) {
    for (
        k,
        SolarHere {
            eclipse,
            here,
            vedha,
        },
    ) in solar.iter().enumerate()
    {
        put(
            report,
            &format!("eclipses-solar-{k}"),
            format!(
                "{} {} {} {} {} {}",
                eclipse.kind.full_key().to_owned(),
                number(eclipse.greatest.get()),
                number(eclipse.gamma),
                number(eclipse.magnitude),
                number(eclipse.point.latitude.get()),
                number(eclipse.point.longitude.get()),
            ),
        );
        let line = here.as_ref().map_or_else(
            || "-".to_owned(),
            |here| {
                let mut line = vec![
                    here.kind.full_key().to_owned(),
                    number(here.magnitude),
                    number(here.obscuration),
                ];
                line.extend(
                    [
                        Some(&here.first),
                        here.second.as_ref(),
                        here.third.as_ref(),
                        Some(&here.fourth),
                        Some(&here.maximum),
                    ]
                    .map(moment),
                );
                line.push(seen(here.seen.as_ref()));
                line.join(" ")
            },
        );
        put(report, &format!("eclipses-solar-{k}-here"), line);
        let largest = here.as_ref().map_or_else(
            || "-".to_owned(),
            |here| {
                let largest = &here.seen_maximum;
                format!(
                    "{} {} {} {}",
                    largest.why.key(),
                    moment(largest.moment.as_ref()),
                    number_or_dash(largest.magnitude),
                    number_or_dash(largest.obscuration),
                )
            },
        );
        put(report, &format!("eclipses-solar-{k}-seen-maximum"), largest);
        put(
            report,
            &format!("eclipses-solar-{k}-vedha"),
            stretch(*vedha),
        );
    }
}

/// An eclipse's vedha as `from..to`, or `-`.
fn stretch(s: Option<Interval>) -> String {
    s.map_or_else(
        || "-".to_owned(),
        |s| format!("{}..{}", number(s.from.get()), number(s.to.get())),
    )
}

/// A muhurta window's unwanted placements, as the report prints them.
fn placed(window: &teistro::muhurta::Judgement) -> String {
    listed(
        window
            .clauses
            .iter()
            .filter_map(|clause| match &clause.kind {
                teistro::muhurta::ClauseKind::UnwantedPlacement { house, by } => Some(format!(
                    "{house}:{}",
                    by.iter()
                        .map(|g| g.full_key())
                        .collect::<Vec<_>>()
                        .join(",")
                )),
                _ => None,
            }),
    )
}

/// A muhurta window's score, as the report prints it.
fn scored(window: &teistro::muhurta::Judgement) -> String {
    window.score.as_ref().map_or_else(
        || "none".to_owned(),
        |score| {
            format!(
                "{} {} {}",
                score.value,
                score
                    .capped_at
                    .map_or_else(|| "none".to_owned(), |cap| cap.to_string()),
                listed(score.factors.iter().map(|factor| format!(
                    "{}:{}:{}",
                    tag(&factor.dimension),
                    factor.weight,
                    factor.graha.map_or("none", |graha| graha.full_key()),
                ))),
            )
        },
    )
}

/// The muhurta search a panchanga request carries, under both rankings,
/// as the report prints it.
///
/// 2024-11-25..27 at the test provider: the texts bar all of the day's
/// windows for different reasons, and the baseline scores them, so both
/// the bars and the scores cross every layer; and a thread ceremony,
/// whose unwanted placements cross with their houses and grahas; and a
/// house's beginning, whose bull of the house no other rite reads.
/// Each sign's line of a rashifal answer: Saturn, the verdicts, each
/// event, and the baseline's score and the sign's plan when asked.
fn rashifal_signs(
    report: &mut Report,
    geo: &Context,
    key: &dyn Fn(&str) -> String,
    answer: &teistro::RashifalAnswer,
) {
    let period = &answer.period;
    for (r, reading) in period.readings.iter().enumerate() {
        let verdicts: Vec<String> = reading
            .gochar
            .grahas
            .iter()
            .map(|g| wire_key(&g.verdict))
            .collect();
        put(
            report,
            &key(&format!("-{r}")),
            format!(
                "{} {} {} {} {} {}",
                reading.rashi.full_key(),
                reading.saturn.house,
                reading
                    .saturn
                    .sade_sati
                    .map_or_else(|| "-".to_owned(), |phase| wire_key(&phase)),
                u8::from(reading.saturn.spell),
                verdicts.join(","),
                reading.events.len()
            ),
        );
        for (k, from) in reading.events.iter().enumerate() {
            put(
                report,
                &key(&format!("-{r}-event-{k}")),
                format!(
                    "{} {} {} {} {} {}",
                    number(from.event.hit.instant.get()),
                    from.event.hit.graha.full_key(),
                    wire_key(&from.event.hit.event),
                    from.event.sign.full_key(),
                    from.house,
                    u8::from(from.good_house)
                ),
            );
        }
        if let Some(score) = answer.baseline.as_ref().and_then(|scores| scores.get(r)) {
            let areas: Vec<String> = score
                .areas
                .iter()
                .map(|(_, value)| value.to_string())
                .collect();
            let named = listed(score.key_influences.iter().map(|k| {
                format!(
                    "{}:{}:{}",
                    k.graha.full_key(),
                    k.house,
                    wire_key(&k.verdict)
                )
            }));
            put(
                report,
                &key(&format!("-{r}-baseline")),
                format!(
                    "{} {} {} {} {} {} {} {}",
                    score.overall,
                    areas.join(","),
                    named.replace(' ', ","),
                    wire_key(&score.lucky.colour),
                    score.lucky.number,
                    score.lucky.day.full_key(),
                    score.lucky.direction.full_key(),
                    score.band().full_key()
                ),
            );
        }
        if let Some(plan) = answer.plans.as_ref().and_then(|plans| plans.get(r)) {
            said(report, geo, &key(&format!("-{r}-plan")), plan);
        }
    }
}

/// The rashifal batch every runner sends: a week read at sunrise with the
/// baseline's weekly scores, and a day read at 06:00 reporting only Mars's
/// and Saturn's events; both with each sign's plan.
const RASHIFAL_JSON: &str = r#"{"periods":[{"calendar":"GREGORIAN","first":{"year":2024,"month":6,"day":17},"last":{"year":2024,"month":6,"day":23},"latitudeDeg":27.7172,"longitudeDeg":85.324,"altitudeM":1400,"utcOffsetSeconds":20700},{"calendar":"GREGORIAN","first":{"year":2024,"month":6,"day":17},"latitudeDeg":27.7172,"longitudeDeg":85.324,"altitudeM":1400,"utcOffsetSeconds":20700,"snapshot":{"at":"CLOCK","hour":6,"minute":0},"events":["MARS","SATURN"]}],"baseline":"WEEKLY","plans":true}"#;

/// Each rashifal period as the other three print it: its days and
/// instant, the reference day's limbs, each graha's transit, and each
/// sign's Saturn, verdicts, events, baseline score and plan.
fn the_rashifal(report: &mut Report, geo: &Context) {
    let batch = teistro::RashifalBatch::from_json(RASHIFAL_JSON).expect("a rashifal batch");
    let sealed = geo
        .chart()
        .rashifal_answers(&batch)
        .expect("the test provider");
    put(
        report,
        "rashifal-hash",
        sealed.provenance.input_hash.to_string(),
    );
    let answers = sealed.value;
    let day = |date: &teistro::CalendarDate| format!("{}-{}-{}", date.year, date.month, date.day);
    for (n, answer) in answers.iter().enumerate() {
        let period = &answer.period;
        let key = |what: &str| format!("rashifal-{n}{what}");
        put(
            report,
            &key("-period"),
            format!(
                "{} {} {} {}",
                day(&period.first),
                day(&period.last),
                day(&period.reference),
                number(period.instant.get())
            ),
        );
        put(
            report,
            &key("-panchanga"),
            format!(
                "{} {} {}",
                period.panchanga.tithi.full_key(),
                period.panchanga.yoga.full_key(),
                period.panchanga.muhurta_yogas
            ),
        );
        for (g, (transit, backwards)) in period.transits.iter().zip(period.retrograde).enumerate() {
            put(
                report,
                &key(&format!("-transit-{g}")),
                format!(
                    "{} {} {}",
                    transit.sign.full_key(),
                    number(transit.degrees),
                    u8::from(backwards)
                ),
            );
        }
        rashifal_signs(report, geo, &key, answer);
    }
}

/// The Pancha Pakshi requests every runner sends, at Madras: a native by
/// birth star in the dark half under Pulippani's lengths and relations over
/// two days, and a bird named outright under the defaults for one.
const PAKSHI_JSON: [&str; 2] = [
    r#"{"calendar":"GREGORIAN","first":{"year":1984,"month":10,"day":30},"last":{"year":1984,"month":10,"day":31},"latitudeDeg":13.0827,"longitudeDeg":80.2707,"altitudeM":6,"utcOffsetSeconds":19800,"native":{"nakshatra":"nakshatra.UTTARA_ASHADHA","paksha":"paksha.KRISHNA","rule":"BY_PAKSHA"},"rules":{"subs":"PULIPPANI","relations":"PULIPPANI"}}"#,
    r#"{"calendar":"GREGORIAN","first":{"year":1991,"month":5,"day":21},"latitudeDeg":13.0827,"longitudeDeg":80.2707,"altitudeM":6,"utcOffsetSeconds":19800,"native":{"bird":"OWL"}}"#,
];

/// The studies every runner sends (`03-design/research.md`): eight births
/// at Kathmandu a few years apart, the shipped yogas as the predicates,
/// compared by alternate labels, read against their own recombined
/// population, each delivered by the Vimshottari at an event of its life
/// under the age shuffle, and compared again inside two strata of four.
/// Sent as the record a binding writes.
fn research_studies() -> [(&'static str, serde_json::Value); 6] {
    let births: Vec<serde_json::Value> = (0..8_u32)
        .map(|i| {
            serde_json::json!({
                "instant": 2_447_000.25 + 977.3 * f64::from(i),
                "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20_700,
            })
        })
        .collect();
    let subjects: Vec<serde_json::Value> = births
        .iter()
        .zip(0_u32..)
        .map(|(birth, i)| {
            let at = birth["instant"].as_f64().unwrap_or_default();
            serde_json::json!({"birth": birth, "event": at + 9000.5 + 211.0 * f64::from(i)})
        })
        .collect();
    let groups: Vec<u32> = (0..8).map(|i| i % 2).collect();
    let strata: Vec<u32> = (0..8).map(|i| i / 4).collect();
    let rules = serde_json::json!({"shipped": ["YOGAS"]});
    [
        (
            "counts",
            serde_json::json!({"study": "COUNTS", "rules": rules, "holds": "FORMED",
            "births": births, "design": {"groups": groups}}),
        ),
        (
            "compare",
            serde_json::json!({"study": "COMPARE", "rules": rules, "births": births,
            "design": {"groups": groups},
            "test": {"seed": 5, "permutations": 199,
                     "contrast": {"kind": "CASE_VS_REST", "case": 1}, "alpha": 0.05}}),
        ),
        (
            "expected",
            serde_json::json!({"study": "EXPECTED", "rules": rules, "births": births,
            "control": {"seed": 4, "replicates": 3}}),
        ),
        (
            "timed",
            serde_json::json!({"study": "TIMED", "rules": rules, "subjects": subjects,
            "dasha": "dasha_system.VIMSHOTTARI", "shuffle": "AGES_AT_EVENT",
            "test": {"seed": 3, "permutations": 49}}),
        ),
        (
            "matched",
            serde_json::json!({"study": "TIMED", "rules": rules, "subjects": subjects,
            "dasha": "dasha_system.VIMSHOTTARI", "shuffle": "SELF_MATCHED",
            "referents": {"windowDays": 365.25, "stepDays": 30},
            "test": {"seed": 7, "permutations": 99}}),
        ),
        (
            "strata",
            serde_json::json!({"study": "COMPARE", "rules": rules, "births": births,
            "design": {"groups": groups, "strata": strata},
            "test": {"seed": 6, "permutations": 199,
                     "contrast": {"kind": "CASE_VS_REST", "case": 1}}}),
        ),
    ]
}

/// Each study's answer as the other runners print it.
fn the_research(report: &mut Report, geo: &Context) {
    use teistro::ResearchAnswer;
    let counted = |counts: &[teistro::research::GroupCount]| {
        counts
            .iter()
            .map(|c| format!("{}:{}:{}:{}", c.present, c.absent, c.unreadable, c.unstable))
            .collect::<Vec<_>>()
            .join(",")
    };
    let optional = |value: Option<f64>| value.map_or_else(|| "none".to_owned(), number);
    for (name, study) in research_studies() {
        let asked = teistro::ResearchRequest::from_json(&study.to_string()).expect("a study");
        match geo.research().request(&asked).expect("the test provider") {
            ResearchAnswer::Counts(table) => {
                put(
                    report,
                    &format!("research-{name}-hash"),
                    table.provenance.input_hash.to_string(),
                );
                for (k, row) in table.value.rows.iter().enumerate() {
                    put(
                        report,
                        &format!("research-{name}-row-{k}"),
                        format!("{} {}", row.predicate, counted(&row.counts)),
                    );
                }
            }
            ResearchAnswer::Tested(tested) => {
                put(
                    report,
                    &format!("research-{name}-hash"),
                    tested.provenance.input_hash.to_string(),
                );
                let value = &tested.value;
                put(
                    report,
                    &format!("research-{name}-test"),
                    format!(
                        "{} {} {} {}",
                        value.permutations,
                        number(value.resolution),
                        value.enumerated,
                        value.shuffle.name()
                    ),
                );
                for (k, r) in value.rows.iter().enumerate() {
                    let pooled = r.effect.and_then(|e| e.pooled);
                    put(
                        report,
                        &format!("research-{name}-row-{k}"),
                        format!(
                            "{} {} {} {} {} {} {} {} {} {} {} {} {} {}",
                            r.predicate,
                            counted(&r.counts),
                            optional(r.observed),
                            r.p.exceed,
                            number(r.p.value),
                            number(r.adjusted.max_t),
                            number(r.adjusted.holm),
                            number(r.adjusted.bh),
                            optional(r.exact),
                            optional(r.effect.map(|e| e.risk_difference.estimate)),
                            optional(r.expected.map(|e| e.expected)),
                            optional(pooled.and_then(|p| p.risk_ratio).map(|i| i.estimate)),
                            optional(pooled.and_then(|p| p.odds_ratio).map(|i| i.estimate)),
                            optional(pooled.and_then(|p| p.homogeneity_p)),
                        ),
                    );
                }
            }
        }
    }
}

/// Each Pancha Pakshi day as the other runners print it: the day's bounds,
/// weekday, paksha and birds, and each yama with its sub-periods.
fn the_pakshi(report: &mut Report, geo: &Context) {
    for (r, json) in PAKSHI_JSON.iter().enumerate() {
        let asked = teistro::PakshiRequest::from_json(json).expect("a pakshi request");
        let sealed = geo
            .almanac()
            .pakshi_request(&asked)
            .expect("the test provider");
        put(
            report,
            &format!("pakshi-{r}-hash"),
            sealed.provenance.input_hash.to_string(),
        );
        for (n, one) in sealed.value.iter().enumerate() {
            let key = format!("pakshi-{r}-{n}");
            let civil = format!("{}-{}-{}", one.date.year, one.date.month, one.date.day);
            let Some(read) = &one.reading else {
                put(report, &key, format!("{civil} none"));
                continue;
            };
            let day = &read.day;
            put(
                report,
                &key,
                format!(
                    "{civil} {} {} {} {} {} {} {} {} {}",
                    day.vara.full_key(),
                    day.paksha.full_key(),
                    number(day.sunrise),
                    number(day.sunset),
                    number(day.next_sunrise),
                    wire_key(&read.bird),
                    wire_key(&read.death_bird),
                    read.dead_today,
                    read.eaters
                        .iter()
                        .map(wire_key)
                        .collect::<Vec<_>>()
                        .join(",")
                ),
            );
            for (k, yama) in read.yamas.iter().enumerate() {
                let subs: Vec<String> = yama
                    .subs
                    .iter()
                    .map(|sub| {
                        format!(
                            "{}:{}:{}:{}:{}",
                            wire_key(&sub.sub.activity),
                            wire_key(&sub.sub.owner),
                            sub.sub.share,
                            wire_key(&sub.owner_is),
                            number(sub.span.to)
                        )
                    })
                    .collect();
                put(
                    report,
                    &format!("{key}-yama-{k}"),
                    format!(
                        "{} {} {} {} {} {} {}",
                        wire_key(&yama.half),
                        yama.yama,
                        number(yama.span.from),
                        number(yama.span.to),
                        wire_key(&yama.activity),
                        wire_key(&yama.quality),
                        subs.join(",")
                    ),
                );
            }
        }
    }
}

fn a_muhurta(report: &mut Report, geo: &Context, place: &Place, offset: UtcOffset) {
    let from = CalendarDate::defined(Calendar::Gregorian, 2024, 11, 25);
    let to = CalendarDate::defined(Calendar::Gregorian, 2024, 11, 27);
    for (name, rules, ranking) in [
        ("raman", "RAMAN_MARRIAGE", "TEXTS"),
        ("baseline", "BASELINE_MARRIAGE", "BASELINE"),
        ("upanayana", "RAMAN_UPANAYANA", "TEXTS"),
        ("griharambha", "CHINTAMANI_GRIHARAMBHA", "TEXTS"),
        ("bratabandha", "CHINTAMANI_UPANAYANA", "TEXTS"),
    ] {
        let asked = teistro::MuhurtaRequest::from_json(&format!(
            r#"{{"rules":"{rules}","ranking":"{ranking}","native":{{"star":"ROHINI","moonSign":"TAURUS","lagna":"LEO"}},"daysWithWindows":3,"most":12}}"#
        ))
        .expect("a muhurta request");
        let answer = geo
            .almanac()
            .muhurta(&from, &to, place, offset, &asked)
            .expect("the test provider")
            .value;
        let key = |what: &str| format!("muhurta-{name}{what}");
        put(
            report,
            &key("-counts"),
            format!(
                "{} {} {} {} {} {}",
                answer.windows.len(),
                answer.closed.len(),
                answer.days_judged,
                answer.days_cut,
                answer.windows_blacked_out,
                tag(&answer.ranking),
            ),
        );
        // The boundary seals the full-keyed value, so the hash every
        // binding reads is of that.
        let written = teistro::muhurta::spelling::in_full(&answer).expect("a written answer");
        put(
            report,
            &key("-hash"),
            teistro_core::envelope::content_hash(&written).to_string(),
        );
        for (k, window) in answer.windows.iter().enumerate() {
            let at = format!("-{k}");
            put(
                report,
                &key(&at),
                format!(
                    "{} {}",
                    number(window.at.from.get()),
                    number(window.at.to.get())
                ),
            );
            put(
                report,
                &key(&format!("{at}-clauses")),
                window
                    .clauses
                    .iter()
                    .map(|clause| tag(&clause.kind.key()))
                    .collect::<Vec<_>>()
                    .join(" "),
            );
            put(
                report,
                &key(&format!("{at}-bars")),
                listed(window.barred_by.iter().map(|bar| match bar {
                    teistro::muhurta::Bar::Key(key) => tag(key),
                    teistro::muhurta::Bar::Clause(kind) => tag(&kind.key()),
                })),
            );
            put(report, &key(&format!("{at}-placed")), placed(window));
            put(report, &key(&format!("{at}-score")), scored(window));
        }
        for (j, day) in answer.closed.iter().enumerate() {
            put(
                report,
                &key(&format!("-closed-{j}")),
                format!(
                    "{}-{} {}",
                    day.date.month,
                    day.date.day,
                    listed(day.by.iter().map(|kind| kind.full_key().to_owned())),
                ),
            );
        }
    }
}

/// A unit enum's key, as serde writes it and every binding reads it.
fn tag<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|written| written.as_str().map(str::to_owned))
        .expect("a unit enum writes a string")
}

/// The items joined by spaces, or `none`.
fn listed(items: impl Iterator<Item = String>) -> String {
    let joined = items.collect::<Vec<_>>().join(" ");
    if joined.is_empty() {
        "none".to_owned()
    } else {
        joined
    }
}

/// A varga scheme the settings choose (`03-design/varga-schemes.md`):
/// Kashinatha's hora for the D2, and a consumer's broken row refused with
/// its field in the message.
fn a_varga_scheme(report: &mut Report, place: &Place, offset: UtcOffset) {
    let hora = Context::builder()
        .ephemeris([Ephemeris::Test])
        .settings_json(r#"{"vargas":{"schemes":{"D2":{"kind":"NAMED","which":"KASHINATHA"}}}}"#)
        .build()
        .expect("a named hora");
    let read = hora
        .chart()
        .reading(
            JulianDay::<Utc>::literal(2_451_545.0),
            &ChartRequest::at(*place, offset).with_vargas([Varga::D2]),
        )
        .expect("the hora chart")
        .value;
    if let Some(d2) = read.vargas.first() {
        for (j, placed) in d2.grahas.iter().enumerate() {
            put(
                report,
                &format!("varga-scheme-kashinatha-graha-{j}"),
                format!("{} {}", placed.graha.full_key(), placed.at.sign.full_key()),
            );
        }
    }
    let broken = r#"{"vargas":{"schemes":{"D9":{"kind":"CUSTOM","classifier":"ALL",
        "groups":[{"spans":{"spans":"EQUAL"},"map":{"map":"LISTED","signs":[0]}}]}}}}"#;
    let refused = Context::builder()
        .ephemeris([Ephemeris::Test])
        .settings_json(broken)
        .build()
        .err()
        .is_some_and(|error| {
            error
                .to_string()
                .contains("vargas.schemes.D9.groups[0].map.signs")
        });
    put(report, "varga-scheme-refused", refused.to_string());
}

/// The settings explained and compared (`03-design/settings-and-profiles.md`
/// §3.5): `nepali-drik` with the node patched per call, every knob
/// explained — how many, how many cited, the node's layer, the centre's
/// layer and profile, the node's note — and the knobs on which the
/// committee's profile and `nepali-drik` part, each `knob:MOVES`.
fn settings(report: &mut Report) {
    let drik = Context::builder()
        .profile("nepali-drik")
        .build()
        .expect("a context with no ephemeris");
    let mean = drik
        .with_patch_json(r#"{"frame": {"node": "MEAN"}}"#, None)
        .expect("a patch");
    let explained = mean
        .explain_settings(&teistro::settings::SettingsQuery::default())
        .expect("every knob");
    let knob = |name: &str| {
        explained
            .knobs
            .iter()
            .find(|knob| knob.knob == name)
            .expect("a knob")
    };
    let layer = |layer: teistro::settings::Layer| {
        serde_json::to_value(layer)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_default()
    };
    let (node, centre) = (knob("frame.node"), knob("frame.centre"));
    let cited = explained
        .knobs
        .iter()
        .filter(|knob| knob.citation.is_some())
        .count();
    put(
        report,
        "settings-explain",
        format!(
            "{} {} {} {} {}",
            explained.knobs.len(),
            cited,
            layer(node.layer),
            layer(centre.layer),
            centre.profile.as_ref().map_or("-", |id| id.as_str())
        ),
    );
    put(
        report,
        "settings-explain-hash",
        explained.settings_hash.to_string(),
    );
    put(report, "settings-explain-effect", node.effect.clone());
    let committee = Context::builder()
        .profile("nepali-committee")
        .build()
        .expect("a context with no ephemeris");
    let diff = committee
        .diff_settings(&drik, &teistro::settings::SettingsQuery::default())
        .expect("every knob");
    let parted: Vec<String> = diff
        .knobs
        .iter()
        .map(|knob| {
            let moves = serde_json::to_value(knob.moves)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_default();
            format!("{}:{moves}", knob.knob)
        })
        .collect();
    put(report, "settings-diff", parted.join(","));
    // The range as data (SR-136): the dates the built-in ephemeris answers
    // under `nepali-drik`, the Bikram Sambat table's years, official
    // and computed, and each holiday set's years.
    let coverage = Context::builder()
        .profile("nepali-drik")
        .ephemeris([teistro::Ephemeris::Builtin])
        .build()
        .and_then(|sky| sky.coverage())
        .expect("the built-in sky's coverage");
    let span = coverage.ephemeris.expect("a span");
    let day =
        |date: &teistro::CalendarDay| format!("{}-{:02}-{:02}", date.year, date.month, date.day);
    let bs = coverage.bikram_sambat;
    let sets: Vec<String> = coverage
        .holidays
        .iter()
        .map(|set| {
            let years: Vec<String> = set.years.iter().map(i32::to_string).collect();
            format!("{}:{}", set.set, years.join("+"))
        })
        .collect();
    put(
        report,
        "coverage",
        format!(
            "{} {} {} {} {} {} {}",
            day(&span.first),
            day(&span.last),
            bs.first_year,
            bs.last_year,
            bs.official_first_year,
            bs.official_last_year,
            sets.join(",")
        ),
    );
}

/// The days and the place the gate's two packs hold: a week about 1
/// November 2026.
fn the_packs_written(at: &std::path::Path, place: &Place) {
    use ed25519_dalek::Signer as _;

    let sky = the_packs_sky();
    let run = Interval::literal(2_461_342.5, 2_461_349.5);
    let day = |day| CalendarDate::defined(Calendar::Gregorian, 2026, 11, day);
    let change = sky
        .almanac()
        .write_change_pack(run)
        .expect("a week of the built-in sky");
    let sunrise = sky
        .almanac()
        .write_sunrise_pack(&[*place], &day(1), &day(2))
        .expect("two days of one place");
    let publisher = ed25519_dalek::SigningKey::from_bytes(&[7; 32]);
    let write = |name: &str, bytes: &[u8]| {
        std::fs::write(at.join(name), bytes).expect("the gate's own directory");
    };
    write("publisher.key", &publisher.verifying_key().to_bytes());
    for (name, bytes) in [
        ("change", change.to_bytes()),
        ("sunrise", sunrise.to_bytes()),
    ] {
        write(&format!("{name}.pack"), &bytes);
        write(&format!("{name}.sig"), &publisher.sign(&bytes).to_bytes());
    }
}

/// The context both packs are written by and read under.
fn the_packs_sky() -> Context {
    Context::builder()
        .profile("nepali-drik")
        .ephemeris([Ephemeris::Builtin])
        .build()
        .expect("a context over the built-in sky")
}

/// Both packs read (`03-design/change-packs.md`): each loaded and named, a
/// signature of the other's bytes refused, and a day read from them the day
/// computed.
fn the_packs_read(report: &mut Report, at: &std::path::Path, place: &Place, offset: UtcOffset) {
    let file = |name: &str| std::fs::read(at.join(name)).expect("the gate wrote it");
    let key = file("publisher.key");
    let (computed, packed) = (the_packs_sky(), the_packs_sky());
    let swapped =
        packed
            .almanac()
            .load_change_pack(&file("change.pack"), &file("sunrise.sig"), &key);
    put(
        report,
        "packs-swapped",
        match swapped {
            Ok(held) => held.hash.to_string(),
            Err(error) => format!("refused {}", error.field().unwrap_or("null")),
        },
    );
    let held = packed
        .almanac()
        .load_change_pack(&file("change.pack"), &file("change.sig"), &key)
        .expect("a pack of this sky");
    let (from, to) = (held.run.from.get(), held.run.to.get());
    put(
        report,
        "packs-change",
        format!("{from} {to} {} {}", held.sky, held.hash),
    );
    let held = packed
        .almanac()
        .load_sunrise_pack(&file("sunrise.pack"), &file("sunrise.sig"), &key)
        .expect("a pack of this sky");
    let (from, to) = (held.run.from.get(), held.run.to.get());
    put(
        report,
        "packs-sunrise",
        format!("{from} {to} {} {} {}", held.places, held.sky, held.hash),
    );
    let date = CalendarDate::defined(Calendar::Gregorian, 2026, 11, 1);
    let day = |sky: &Context| {
        sky.almanac()
            .day(&date, place, offset)
            .expect("a day of the built-in sky")
            .provenance
            .content_hash
    };
    put(
        report,
        "packs-day",
        if day(&packed) == day(&computed) {
            "as computed"
        } else {
            "another day"
        }
        .to_owned(),
    );
}

fn main() {
    let place = Place::new(
        Latitude::try_new(27.7172).expect("a latitude"),
        Longitude::try_new(85.324).expect("a longitude"),
        Altitude::try_new(1400.0).expect("an altitude"),
    );
    // The gate's packs: written on its first call, read by every runner.
    let packs = std::env::var("TEISTRO_PARITY_PACKS").expect("`check-parity` names the directory");
    let packs = std::path::Path::new(&packs);
    if std::env::args().any(|asked| asked == "--write-packs") {
        return the_packs_written(packs, &place);
    }
    let mut report = Report::new();
    // The **test** provider, as the other three runners use: the
    // point is that four layers agree, not that they agree with the
    // sky.
    let sdk = Context::builder()
        .profile("nepali-drik")
        .locale("ne-Deva-NP")
        .ephemeris([Ephemeris::Test])
        .build()
        .expect("the shipped profile, locale and test provider");
    a_context(&mut report, &sdk);
    the_calendars(&mut report, &sdk);
    time(&mut report, &sdk);
    keys(&mut report, &sdk);
    positions(&mut report, &sdk);
    the_locale(&mut report, &sdk);
    the_frame(&mut report, &sdk);
    the_constants(&mut report);
    the_surface(&mut report);
    the_naam(&mut report);
    the_naming(&mut report, &sdk);
    the_numerology(&mut report);
    let offset = UtcOffset::try_from_seconds(20700).expect("+05:45");
    a_topocentric_chart(&mut report, &sdk, &place, offset);
    a_classical_chart(&mut report, &place, offset);
    let (geo, place, offset) = charts(&mut report);
    an_almanac(&mut report, &geo, &place, offset);
    a_muhurta(&mut report, &geo, &place, offset);
    the_rashifal(&mut report, &geo);
    the_pakshi(&mut report, &geo);
    the_research(&mut report, &geo);
    festivals(&mut report, &geo, &place, offset);
    festival_observer(&mut report, &place, offset);
    lunar_years(&mut report, &geo, &place, offset);
    nepal_sambat(&mut report, &geo, &place, offset);
    day_sky(&mut report, &geo, &place, offset);
    the_rites(&mut report, &geo);
    the_published_and_tibetan(&mut report, &geo);
    eclipses(&mut report, &place, offset);
    moonrise_conventions(&mut report, &place, offset);
    lagnas(&mut report, &place, offset);
    markers(&mut report, &place, offset);
    navatara(&mut report, &geo);
    sky_view(&mut report);
    sky_pose(&mut report);
    limb_angles(&mut report);
    blackouts(&mut report);
    settings(&mut report);
    aayadi(&mut report, &geo);
    the_lilith(&mut report, &place, offset);
    the_zones(&mut report, &place, offset);
    the_packs_read(&mut report, packs, &place, offset);
    a_varga_scheme(&mut report, &place, offset);

    for (key, value) in &report {
        println!("{key}\t{value}");
    }
}
