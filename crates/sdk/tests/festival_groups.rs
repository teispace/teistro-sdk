//! Festival groups through the façade (`03-design/festival-groups.md`,
//! SR-125): BS 2083's Tihar with its gap day, Dashain in a year that
//! doubles a tithi and one that loses one, a range that cuts a span, a
//! consumer's own grouping, the meta filter, the next span, and every
//! refusal by its field; Nepal's Chhath, Teej and sixteen shraddhas
//! (SR-145), and the day a tithi begins after sunrise.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "tests fail by panicking and index what they asked for"
)]

use teistro::catalogue::Calendar;
use teistro::festival::{FestivalNames, GroupSpan, MetaPatch, Observance};
use teistro::quantity::{Altitude, Latitude, Longitude, Place};
use teistro::{
    CalendarDate, Context, Ephemeris, FestivalPack, FestivalRequest, NextRequest, UtcOffset,
};

fn committee() -> Context {
    Context::builder()
        .profile("nepali-committee")
        .ephemeris([Ephemeris::SuryaSiddhanta])
        .build()
        .unwrap()
}

fn kathmandu() -> Place {
    Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.324),
        Altitude::literal(1400.0),
    )
}

fn day(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate::defined(Calendar::Gregorian, year, month, day)
}

/// The spans a request's reckoning gives over a range at Kathmandu.
fn spans(from: &CalendarDate, to: &CalendarDate, request: &FestivalRequest) -> Vec<GroupSpan> {
    committee()
        .almanac()
        .festivals(
            from,
            to,
            &kathmandu(),
            UtcOffset::literal(5, 45, 0),
            request,
        )
        .unwrap()
        .value
        .groups
}

/// A span written as its days: `d:MEMBER+MEMBER`, `d:-` for a gap.
fn written(span: &GroupSpan) -> String {
    span.days
        .iter()
        .map(|d| {
            let on = if d.gap {
                "-".to_owned()
            } else {
                d.members.join("+")
            };
            format!("{}:{on}", d.day.day)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A date as its year, month and day.
fn ymd(date: &CalendarDate) -> (i32, u8, u8) {
    (date.year, date.month, date.day)
}

fn nepal() -> FestivalRequest {
    FestivalRequest::from(FestivalPack::NepalPanchanga)
}

#[test]
fn every_pack_checks_with_its_groups_each_member_a_rule_of_the_pack() {
    for pack in FestivalPack::ALL {
        let asked = FestivalRequest::from(pack);
        asked.check().unwrap();
        assert_eq!(asked.groups(), pack.groups().as_slice(), "{}", pack.key());
    }
}

#[test]
fn bs_2083_tihar_holds_the_cows_worship_on_kartik_23_however_short_the_range() {
    // Kartik 21 to 25, 2083 are 7 to 11 November 2026. The new moon holds
    // the 8th's evening and the 9th's sunrise, so Lakshmi puja falls on
    // the 8th with the dogs' day; the 1st begins on the 9th and lasts too
    // little past the 10th's sunrise, so the cows' worship is the 9th's
    // (Dharmasindhu p. 78, C2301), as the committee prints it.
    let whole = "7:KAG_TIHAR 8:LAKSHMI_PUJA+KUKUR_TIHAR+NARAK_CHATURDASHI+SUKHRATRI 9:GAI_PUJA \
                 10:GORU_PUJA+GOVARDHAN_PUJA+MHA_PUJA+HALI_TIHAR 11:YAMA_DWITIYA+KIJA_PUJA";
    for (from, to) in [
        (day(2026, 1, 1), day(2026, 12, 31)),
        (day(2026, 11, 9), day(2026, 11, 9)),
        (day(2026, 11, 11), day(2026, 11, 20)),
        (day(2026, 10, 30), day(2026, 11, 7)),
    ] {
        let found = spans(&from, &to, &nepal());
        let tihar: Vec<&GroupSpan> = found.iter().filter(|s| s.group == "TIHAR").collect();
        assert_eq!(tihar.len(), 1, "{from}..{to}");
        assert_eq!(written(tihar[0]), whole, "{from}..{to}");
        assert_eq!((tihar[0].first.day, tihar[0].last.day), (7, 11));
        assert_eq!(tihar[0].main_day().map(ymd), Some((2026, 11, 8)));
        assert!(tihar[0].is_whole());
        let cows = &tihar[0].days[2];
        assert!(!cows.gap && cows.members == ["GAI_PUJA"] && ymd(&cows.day) == (2026, 11, 9));
    }
}

#[test]
fn dashain_spans_a_doubled_tithi_and_a_lost_one() {
    // 2026: the 8th holds two sunrises, so 19 October lies between the
    // Mahashtami and the Mahanavami, a gap of the span.
    let doubled = spans(&day(2026, 10, 20), &day(2026, 10, 30), &nepal());
    let dashain = doubled.iter().find(|s| s.group == "DASHAIN").unwrap();
    assert_eq!(
        (ymd(&dashain.first), ymd(&dashain.last)),
        ((2026, 10, 11), (2026, 10, 25))
    );
    assert_eq!(dashain.days.len(), 15);
    let around: Vec<String> = dashain.days[7..10]
        .iter()
        .map(|d| format!("{}:{}", d.day.day, d.members.join("+")))
        .collect();
    assert_eq!(
        around,
        ["18:MAHA_ASHTAMI+KALARATRI", "19:", "20:MAHA_NAVAMI"]
    );
    assert!(dashain.days[8].gap);
    // 2024: the 8th holds no sunrise, so the Mahashtami and the Mahanavami
    // share 11 October and the span is a day shorter.
    let lost = spans(&day(2024, 10, 1), &day(2024, 10, 31), &nepal());
    let dashain = lost.iter().find(|s| s.group == "DASHAIN").unwrap();
    assert_eq!(
        (ymd(&dashain.first), ymd(&dashain.last)),
        ((2024, 10, 3), (2024, 10, 16))
    );
    let eleventh = dashain
        .days
        .iter()
        .find(|d| ymd(&d.day) == (2024, 10, 11))
        .unwrap();
    assert_eq!(
        eleventh.members,
        ["MAHA_ASHTAMI", "KALARATRI", "MAHA_NAVAMI"]
    );
    // Bilva nimantran on a day of its own fills one more.
    assert_eq!(dashain.days.iter().filter(|d| d.gap).count(), 14 - 6);
}

/// An answer gives a span by its group's key, so a shipped group with no
/// name is a festival an app can place and not say.
#[test]
fn every_shipped_group_has_a_name() {
    let sdk = Context::builder().build().unwrap();
    let unnamed: Vec<String> = FestivalPack::ALL
        .into_iter()
        .flat_map(FestivalPack::groups)
        .map(|group| group.key)
        .filter(|key| sdk.intl().entity(&format!("festival.{key}")).is_err())
        .collect();
    assert!(unnamed.is_empty(), "{unnamed:?}");
}

#[test]
fn a_request_regroups_by_key_and_a_filter_keeps_a_group_by_its_members() {
    // Dashain to the Tika alone, as the consumer's own grouping.
    let text = r#"{"rules": "NEPAL_PANCHANGA", "groups": [{"key": "DASHAIN",
        "members": ["NAVARATRA_ARAMBHA", "VIJAYA_DASHAMI"], "main": "VIJAYA_DASHAMI",
        "source": "the consumer's grouping"}]}"#;
    let asked = FestivalRequest::from_json(text).unwrap();
    assert_eq!(asked.groups().len(), 5);
    let found = spans(&day(2026, 10, 1), &day(2026, 11, 30), &asked);
    let dashain = found.iter().find(|s| s.group == "DASHAIN").unwrap();
    assert_eq!(ymd(&dashain.last), (2026, 10, 21));
    assert_eq!(
        found.iter().map(|s| s.group.as_str()).collect::<Vec<_>>(),
        ["SORHA_SHRADDHA", "DASHAIN", "TIHAR", "CHHATH"]
    );
    // The Newar filter keeps Tihar, whose Mha puja is the Newars'.
    let newar = r#"{"rules": "NEPAL_PANCHANGA", "only": {"communities": ["NEWAR"]}}"#;
    let found = spans(
        &day(2026, 10, 1),
        &day(2026, 11, 30),
        &FestivalRequest::from_json(newar).unwrap(),
    );
    assert_eq!(
        found.iter().map(|s| s.group.as_str()).collect::<Vec<_>>(),
        ["TIHAR"]
    );
    // A pack without groups answers none.
    let plain = spans(
        &day(2026, 10, 1),
        &day(2026, 11, 30),
        &FestivalRequest::from(FestivalPack::Dharmasindhu),
    );
    assert_eq!(plain, Vec::<GroupSpan>::new());
}

#[test]
fn a_group_is_refused_by_its_field() {
    for (group, field) in [
        (
            r#"{"key": "X", "members": ["VIJAYA_DASHAMI", "NO_SUCH_RULE"], "main": "VIJAYA_DASHAMI", "source": "s"}"#,
            "festivals.groups[0].members[1]",
        ),
        (
            r#"{"key": "X", "members": ["VIJAYA_DASHAMI"], "main": "LAKSHMI_PUJA", "source": "s"}"#,
            "festivals.groups[0].main",
        ),
        (
            r#"{"key": "X", "members": [], "main": "LAKSHMI_PUJA", "source": "s"}"#,
            "festivals.groups[0].members",
        ),
        (
            r#"{"key": "X", "members": ["VIJAYA_DASHAMI", "VIJAYA_DASHAMI"], "main": "VIJAYA_DASHAMI", "source": "s"}"#,
            "festivals.groups[0].members[1]",
        ),
        (
            r#"{"key": "X", "members": ["VIJAYA_DASHAMI"]}"#,
            "festivals.groups[0]",
        ),
    ] {
        let text = format!(r#"{{"rules": "NEPAL_PANCHANGA", "groups": [{group}]}}"#);
        let refused = FestivalRequest::from_json(&text).unwrap_err();
        assert!(
            refused.field().is_some_and(|at| at.starts_with(field)),
            "{group}: {:?}",
            refused.field()
        );
    }
}

#[test]
fn bihar_keeps_chhath_from_kharna_to_the_morning_arghya() {
    let bihar = FestivalRequest::from(FestivalPack::IndiaBihar);
    let found = spans(&day(2026, 11, 1), &day(2026, 11, 30), &bihar);
    let chhath = found.iter().find(|s| s.group == "CHHATH").unwrap();
    assert_eq!(
        written(chhath),
        "14:CHHATH_KHARNA 15:CHHATH 16:CHHATH_SECOND_DAY"
    );
}

fn next(after: f64, group: &str) -> NextRequest {
    NextRequest::from_json(&format!(
        r#"{{"after": {after}, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
            "utcOffsetSeconds": 20700, "group": "{group}", "festivals": {{"rules": "NEPAL_PANCHANGA"}}}}"#
    ))
    .unwrap()
}

#[test]
fn the_next_span_of_a_group_counts_one_under_way() {
    let sdk = committee();
    // Noon of 1 January 2026 at Kathmandu: the next Dashain.
    let found = sdk
        .almanac()
        .next(&next(2_461_041.76, "DASHAIN"))
        .unwrap()
        .value;
    let span = found.group.clone().unwrap();
    assert_eq!(
        (ymd(&found.day), ymd(&span.last)),
        ((2026, 10, 11), (2026, 10, 25))
    );
    assert_eq!(found.keys.len(), 8);
    assert_eq!(found.festivals.observances.len(), 8);
    // Noon of 9 November 2026, Tihar's gap day: Tihar under way.
    let under_way = sdk
        .almanac()
        .next(&next(2_461_353.76, "TIHAR"))
        .unwrap()
        .value;
    assert_eq!(ymd(&under_way.day), (2026, 11, 7));
    assert_eq!(ymd(&under_way.group.unwrap().days[2].day), (2026, 11, 9));
    // A key no group of the request has.
    let refused = sdk.almanac().next(&next(2_461_041.76, "HOLI")).unwrap_err();
    assert_eq!(refused.field(), Some("group"));
    // A group and a rule both.
    let both = NextRequest::from_json(
        r#"{"after": 2461041.76, "latitudeDeg": 27.7172, "longitudeDeg": 85.324,
            "utcOffsetSeconds": 20700, "group": "TIHAR", "kind": "PURNIMA"}"#,
    )
    .unwrap_err();
    assert_eq!(both.field(), Some("next.group"));
}

/// The observances a request's reckoning gives over a range at Kathmandu.
fn observances(from: &CalendarDate, to: &CalendarDate) -> Vec<Observance> {
    committee()
        .almanac()
        .festivals(
            from,
            to,
            &kathmandu(),
            UtcOffset::literal(5, 45, 0),
            &nepal(),
        )
        .unwrap()
        .value
        .observances
}

#[test]
fn bs_2083_names_every_day_of_chhath_teej_and_the_sixteen_shraddhas() {
    let found = spans(&day(2026, 8, 1), &day(2026, 11, 30), &nepal());
    let span = |key: &str| found.iter().find(|s| s.group == key).unwrap();
    // Chhath: the evening arghya on Kartika's bright 6th, Nahay-Khay and
    // Kharna the two days before, the morning arghya the day after (C2306).
    assert_eq!(
        written(span("CHHATH")),
        "13:CHHATH_NAHAY_KHAY 14:CHHATH_KHARNA 15:CHHATH 16:CHHATH_SECOND_DAY"
    );
    // Teej: the feast, the fast and the Rishi panchami, as VS 2083 p. 13
    // prints them (C2307).
    assert_eq!(
        written(span("TEEJ")),
        "13:DAR_KHANE_DIN 14:HARITALIKA 15:RISHI_PANCHAMI"
    );
    // The shraddhas from the full moon's (26 September) to the new moon's
    // (10 October), the Magha shraddha among them (C2302).
    let shraddhas = span("SORHA_SHRADDHA");
    assert_eq!(
        (ymd(&shraddhas.first), ymd(&shraddhas.last)),
        ((2026, 9, 26), (2026, 10, 10))
    );
    assert_eq!(shraddhas.days[0].members, ["PRAUSHTHAPADI_SHRADDHA"]);
    assert!(
        shraddhas
            .days
            .iter()
            .any(|d| d.members.contains(&"MAGHA_SHRADDHA".to_owned()))
    );
    let last = shraddhas.days.last().unwrap();
    assert_eq!(
        last.members,
        ["AMAVASYA_SHRADDHA", "SORHA_SHRADDHA_SAMAPTI"]
    );
}

#[test]
fn a_day_whose_tithi_begins_after_sunrise_says_so() {
    // 9 November 2026: the new moon holds the sunrise and the 1st begins
    // before noon, so the cows' worship is kept on a day whose tithi
    // changes during it (the print's *), and Lakshmi puja's day the 8th
    // is the 14th's at sunrise too.
    let found = observances(&day(2026, 11, 7), &day(2026, 11, 11));
    let of = |key: &str| found.iter().find(|o| o.rule == key).unwrap();
    assert!(of("GAI_PUJA").begins_after_sunrise);
    assert!(of("LAKSHMI_PUJA").begins_after_sunrise);
    // Its sunrise holds Kag Tihar's 13th: no mark.
    assert!(!of("KAG_TIHAR").begins_after_sunrise);
    // A day counted on another's keeps its mark; one counted to a day of
    // its own does not.
    assert!(of("SUKHRATRI").begins_after_sunrise);
    let wire = serde_json::to_value(of("KAG_TIHAR")).unwrap();
    assert!(wire.get("beginsAfterSunrise").is_none());
}

#[test]
fn nepal_s_names_lead_with_its_own_and_a_request_checks_them() {
    let pack = nepal();
    let names = &pack.meta_of("YAMA_DWITIYA").unwrap().names;
    assert_eq!(names[0].lead.as_deref(), Some("BHAI_TIKA"));
    let ghatasthapana = &pack.meta_of("NAVARATRA_ARAMBHA").unwrap().names;
    assert_eq!(ghatasthapana[0].lead.as_deref(), Some("GHATASTHAPANA"));
    // A name that is no key is refused by its field.
    let bad = nepal().with_meta(
        "LAKSHMI_PUJA",
        &MetaPatch {
            names: Some(vec![FestivalNames {
                region: "NP".to_owned(),
                lead: Some("लक्ष्मीपूजा".to_owned()),
                aliases: Vec::new(),
                rank: None,
                source: "a test".to_owned(),
            }]),
            ..MetaPatch::default()
        },
    );
    let refused = bad.check().unwrap_err();
    assert!(
        refused
            .field()
            .is_some_and(|at| at.contains("meta.names[0]")),
        "{:?}",
        refused.field()
    );
}

/// VS 2082's Dashain, Tihar and Chhath (2025), each member's day as the
/// national holiday notice and the committee print them: Ghatasthapana
/// on Asoj 6 (22 September), Vijaya Dashami on Asoj 16 (2 October),
/// Lakshmi puja with the dogs' day on Kartik 3 (20 October), Bhai Tika
/// on Kartik 6 (23 October), Chhath's evening arghya on Kartik 10 (27
/// October) (#560).
#[test]
fn bs_2082_dashain_tihar_and_chhath_fall_on_their_printed_days() {
    let found = spans(&day(2025, 9, 1), &day(2025, 11, 30), &nepal());
    let member = |group: &str, rule: &str| {
        found
            .iter()
            .filter(|span| span.group == group)
            .flat_map(|span| &span.members)
            .find(|member| member.rule == rule)
            .and_then(|member| member.day.as_ref())
            .map(ymd)
    };
    for (group, rule, on) in [
        ("DASHAIN", "NAVARATRA_ARAMBHA", (2025, 9, 22)),
        ("DASHAIN", "VIJAYA_DASHAMI", (2025, 10, 2)),
        ("TIHAR", "LAKSHMI_PUJA", (2025, 10, 20)),
        ("TIHAR", "KUKUR_TIHAR", (2025, 10, 20)),
        ("TIHAR", "YAMA_DWITIYA", (2025, 10, 23)),
        ("CHHATH", "CHHATH", (2025, 10, 27)),
    ] {
        assert_eq!(member(group, rule), Some(on), "{group} {rule}");
    }
    for group in ["DASHAIN", "TIHAR", "CHHATH"] {
        let of: Vec<&GroupSpan> = found.iter().filter(|span| span.group == group).collect();
        assert_eq!(of.len(), 1, "{group}");
        assert!(
            of[0].members.iter().all(|m| m.day.is_some()),
            "{group}: {}",
            written(of[0])
        );
    }
}
