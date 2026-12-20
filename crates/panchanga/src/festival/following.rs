//! Observances counted from another's day (`03-design/festival-rules.md`
//! §9.4).
//!
//! Some observances fall a number of civil days after another, whatever
//! tithi runs then: the ash of the Holika fire is honoured "the morning
//! after, on the pratipada" (*Dharmasindhu* p. 95), and Nepal's committee
//! prints the Terai's Holi on the day after the hills' (VS 2082 and 2083),
//! though the full moon still holds that day's sunrise. A rule of the tithi
//! would miss it by a day; this one counts days. It counts back as well:
//! the Mithila print keeps Othgan, the meal before dawn, on the day before
//! the Jitiya fast (Vishwavidyalaya Panchang 2022-23, PDF p. 15).

use serde::{Deserialize, Serialize};
use teistro_core::catalogue::RuleBasis;
use teistro_core::error::Error;

use super::{Decided, FestivalDay, FestivalMeta, Observance, Observances, Unjudged};

/// An observance on the day a number of civil days after another rule's,
/// or before it.
///
/// ```
/// use teistro_panchanga::festival::FollowingRule;
///
/// let terai = FollowingRule::nepal().into_iter().find(|rule| rule.key == "HOLI_TERAI").ok_or("shipped")?;
/// assert_eq!((terai.after.as_str(), terai.days), ("HOLIKA", 1));
/// # Ok::<(), &str>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct FollowingRule {
    /// The rule's key in its pack, `"HOLI_TERAI"`.
    pub key: String,
    /// Where the rule is stated.
    pub source: String,
    /// The key of the karmakala rule whose day it counts from.
    pub after: String,
    /// How many civil days after that day, 0 for the same day and a
    /// negative count for the days before it, at most
    /// [`FollowingRule::MOST_DAYS`] either way.
    pub days: i8,
    /// What the rule's festival is, as sourced (`03-design/festival-metadata.md`);
    /// a field no source gives stays unset, and a rule with none leaves it out.
    #[serde(default, skip_serializing_if = "FestivalMeta::is_empty")]
    pub meta: FestivalMeta,
    /// What the rule's day rests on (#537), as [`super::FestivalRule::basis`]
    /// says: a counted day rests on the print that counts it, or on a
    /// text that does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basis: Option<RuleBasis>,
}

impl FollowingRule {
    /// The most days a rule may count either way: a fortnight, past which
    /// the next fortnight's tithis would name the day better than a count.
    pub const MOST_DAYS: u8 = 15;

    /// How many days the rule counts, either way: the days a range is
    /// widened by so that a counted day and the day it counts from both
    /// fall in what is reckoned.
    ///
    /// ```
    /// use teistro_panchanga::festival::FollowingRule;
    ///
    /// let mut terai = FollowingRule::nepal().remove(1);
    /// assert_eq!(terai.reach(), 1);
    /// terai.days = -2;
    /// assert_eq!(terai.reach(), 2);
    /// ```
    #[must_use]
    pub fn reach(&self) -> u8 {
        self.days.unsigned_abs()
    }

    /// Refuses a rule that could not be judged: an empty key or `after`,
    /// a rule following itself, or a count past [`FollowingRule::MOST_DAYS`]
    /// either way.
    ///
    /// # Errors
    ///
    /// `INVALID_ARG`, naming the field that is wrong.
    pub fn check(&self) -> Result<(), Error> {
        if self.key.trim().is_empty() {
            return Err(Error::invalid_arg("a festival rule needs a key").with_field("key"));
        }
        if self.after.trim().is_empty() || self.after == self.key {
            return Err(Error::invalid_arg(format!(
                "{}: `after` names the karmakala rule whose day this one counts from, not `{}`",
                self.key, self.after
            ))
            .with_field("after"));
        }
        if self.reach() > FollowingRule::MOST_DAYS {
            return Err(Error::invalid_arg(format!(
                "{}: a rule counts at most {} days either way from another's, not {}; past a fortnight, name the day by its tithi",
                self.key,
                FollowingRule::MOST_DAYS,
                self.days
            ))
            .with_field("days"));
        }
        Ok(())
    }

    /// The days Nepal's national panchanga prints as counted from another:
    /// Holi in the hill districts on the Holika day, and in the Terai on the
    /// day after (VS 2082 p. 23, VS 2083 p. 25).
    #[must_use]
    pub fn nepal() -> Vec<FollowingRule> {
        vec![
            FollowingRule { basis: Some(RuleBasis::Fitted),
                key: "HOLI_HILLS".to_owned(),
                source: "Nepal's national panchanga, VS 2082 p. 23 and VS 2083 p. 25: \"पहाडी जिल्लामा होली\" on the day of the Holika fire".to_owned(),
                after: "HOLIKA".to_owned(),
                days: 0,
                meta: super::FestivalMeta::default(),
            },
            FollowingRule { basis: Some(RuleBasis::Text),
                key: "HOLI_TERAI".to_owned(),
                source: "Nepal's national panchanga, VS 2082 p. 23 and VS 2083 p. 25: \"तराईमा होली\" the day after the fire; Dharmasindhu p. 95: the ash is honoured the morning after".to_owned(),
                after: "HOLIKA".to_owned(),
                days: 1,
                meta: super::FestivalMeta::default(),
            },
        ]
    }
}

/// The observances each following rule gives, counted from the
/// observances `found` over the same `days`.
///
/// Each carries the facts of the observance it counts from, its tithi,
/// case and extents, with `decided_by` naming that rule and the count, but
/// not its parana: the fast is the counted-from rule's, broken once. An
/// observance whose counted day the days do not reach is unjudged.
///
/// # Errors
///
/// A rule's own refusal ([`FollowingRule::check`]).
pub fn following(
    rules: &[FollowingRule],
    found: &[Observance],
    days: &[FestivalDay],
) -> Result<Observances, Error> {
    for rule in rules {
        rule.check()?;
    }
    let mut answer = Observances::default();
    for observance in found {
        for rule in rules.iter().filter(|rule| rule.after == observance.rule) {
            let counted = days
                .iter()
                .position(|day| day.date == observance.day)
                .and_then(|at| at.checked_add_signed(isize::from(rule.days)))
                .and_then(|at| days.get(at));
            match counted {
                Some(day) => answer.observances.push(Observance {
                    rule: rule.key.clone(),
                    day: day.date.clone(),
                    decided_by: Decided::After {
                        rule: observance.rule.clone(),
                        days: rule.days,
                    },
                    parana: Vec::new(),
                    moonrise: None,
                    sait: None,
                    // A day of its own is not the tithi's day.
                    begins_after_sunrise: rule.days == 0 && observance.begins_after_sunrise,
                    ..observance.clone()
                }),
                None => answer.unjudged.push(Unjudged {
                    rule: rule.key.clone(),
                    tithi: observance.tithi,
                    why: format!(
                        "the days do not reach {} days {} {}'s day",
                        rule.reach(),
                        if rule.days < 0 { "before" } else { "after" },
                        observance.rule
                    ),
                }),
            }
        }
    }
    Ok(answer)
}
