//! The façade's record entry points: every area a binding reaches with one
//! JSON record, read by the request type's own reader and answered as
//! canonical JSON (`03-design/mcp-server.md` D3).
//!
//! One table, so that a caller dispatching records by name, the agent
//! server first, keeps no list of the SDK's operations of its own. Each
//! entry names the boundary function that crosses the same record, whose
//! documentation in `idl/api.json` is the record's description.

use teistro_core::envelope::{Envelope, Provenance, canonical_json};
use teistro_core::error::Error;

use crate::Context;

#[cfg(feature = "masks")]
mod answers;
mod detail;

#[cfg(feature = "masks")]
pub use detail::Narrowed;
pub use detail::{Brief, Detail, Fields};

/// One record entry point.
///
/// ```
/// # use teistro::{Context, Ephemeris};
/// # fn main() -> Result<(), teistro::Error> {
/// let sdk = Context::builder().ephemeris([Ephemeris::None]).build()?;
/// let convert = teistro::records::record("calendar.convert").expect("every build carries it");
/// let answered = convert.answer(
///     &sdk,
///     r#"{"date": {"year": 2026, "month": 10, "day": 10}, "into": "calendar.BIKRAM_SAMBAT"}"#,
/// )?;
/// assert_eq!(convert.boundary, "ts_calendar_convert");
/// assert_eq!(answered.value["weekday"], "SATURDAY");
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy)]
pub struct Record {
    /// Its name, `area.operation`, as a tool is called.
    pub name: &'static str,
    /// The boundary function that crosses the same record and documents it.
    pub boundary: &'static str,
    /// A title for a person choosing it.
    pub title: &'static str,
    /// What the record is, where the boundary function's documentation
    /// describes a C request rather than a JSON record.
    pub reads: Option<&'static str>,
    run: fn(&Context, &str) -> Result<Answered, Error>,
    /// The same record answered against a second context, for a record
    /// that compares two (`chart.disagreements`): `run` is then the
    /// comparison of the context with itself.
    compares: Option<Compare>,
    /// What its brief answer keeps of the full one.
    brief: Brief,
    #[cfg_attr(
        not(feature = "schema"),
        expect(dead_code, reason = "read only by the `schema` feature's methods")
    )]
    schemas: Schemas,
}

/// A record answered under two contexts: the call's, and the one it is
/// compared with.
type Compare = fn(&Context, &Context, &str) -> Result<Answered, Error>;

/// Writes one type's JSON Schema into a generator, answering the
/// reference to it.
#[cfg(feature = "schema")]
type SchemaFn = fn(&mut schemars::SchemaGenerator) -> schemars::Schema;

/// A record's request and answer as JSON Schema, each derived from the
/// type serde reads or writes; empty without the `schema` feature, and
/// either one absent where its type does not carry one yet.
#[derive(Clone, Copy, Default)]
struct Schemas {
    #[cfg(feature = "schema")]
    request: Option<SchemaFn>,
    #[cfg(feature = "schema")]
    answer: Option<SchemaFn>,
    /// The records the request carries inside it by name, each read by
    /// its own reader: what a caller may ask the schema of one at a time.
    #[cfg(feature = "schema")]
    parts: &'static [&'static str],
    /// One to three requests a tool shows as its input's `examples`, each
    /// one the record answers; none for most records yet.
    #[cfg(feature = "schema")]
    examples: &'static [&'static str],
}

/// What a record's schema says of a part whose reader reads no single
/// type yet: an object, which the reader checks; never stricter than it.
#[cfg(feature = "schema")]
pub(crate) const UNSTATED: &str = "its schema is not stated yet; the record's own reader checks it";

/// A part whose schema is not stated yet, by the name it is written under.
#[cfg(feature = "schema")]
pub(crate) fn unstated(name: &str) -> schemars::Schema {
    let said = format!("The `{name}` record: {UNSTATED}.");
    schemars::json_schema!({ "type": "object", "description": said })
}

/// A theme as a record writes it: a shipped theme to start from and the
/// changes laid over it, each group naming only what it changes, so no
/// part is required.
#[cfg(all(feature = "schema", feature = "svg"))]
pub(crate) struct ThemePatch;

#[cfg(all(feature = "schema", feature = "svg"))]
impl schemars::JsonSchema for ThemePatch {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        std::borrow::Cow::Borrowed("ThemePatch")
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "object",
            "properties": {
                "extends": {
                    "type": "string",
                    "description": "The shipped theme the changes are laid over; the light one when left out.",
                },
                "style": { "type": "object", "description": "The style's changes." },
                "content": { "type": "object", "description": "The content's changes." },
            },
        })
    }
}

/// `T`'s schema, inlined, with `extra`'s parts beside its own: the shape
/// of a reader that takes those parts out by name and reads the rest as
/// `T`, so the whole is as strict as `T` and no stricter.
#[cfg(feature = "schema")]
pub(crate) fn beside<T: schemars::JsonSchema>(
    generator: &mut schemars::SchemaGenerator,
    extra: Vec<(&str, schemars::Schema)>,
) -> schemars::Schema {
    let mut schema = T::json_schema(generator);
    if let Some(properties) = schema
        .get_mut("properties")
        .and_then(serde_json::Value::as_object_mut)
    {
        for (name, part) in extra {
            properties.insert(name.to_owned(), part.to_value());
        }
    }
    schema
}

/// `schema` as a definition of its own under `name`, answered as a
/// reference to it: a schema written by hand ([`beside`]) for a field of a
/// request is otherwise inlined, and a binding has to name its type after
/// the field it sits in.
#[cfg(all(feature = "schema", feature = "western"))]
pub(crate) fn defined(
    generator: &mut schemars::SchemaGenerator,
    name: &str,
    schema: schemars::Schema,
) -> schemars::Schema {
    let path = generator.settings().definitions_path.clone();
    let path = path.strip_prefix('#').unwrap_or(&path);
    let path = path.strip_suffix('/').unwrap_or(path);
    generator
        .definitions_mut()
        .insert(name.to_owned(), schema.to_value());
    schemars::Schema::new_ref(format!("#{path}/{name}"))
}

/// The schemas of a record whose request reader reads `$request` and
/// whose answer serde writes from `$answer`; `schemas!()` for one whose
/// types carry none yet.
macro_rules! schemas {
    () => {
        Schemas::default()
    };
    (fn $request:path => $answer:ty, parts: $parts:expr) => {
        Schemas {
            #[cfg(feature = "schema")]
            request: Some($request),
            #[cfg(feature = "schema")]
            answer: Some(schemars::SchemaGenerator::subschema_for::<$answer>),
            #[cfg(feature = "schema")]
            parts: &$parts,
            #[cfg(feature = "schema")]
            examples: &[],
        }
    };
    ($request:ty => $answer:ty) => {
        Schemas {
            #[cfg(feature = "schema")]
            request: Some(schemars::SchemaGenerator::subschema_for::<$request>),
            #[cfg(feature = "schema")]
            answer: Some(schemars::SchemaGenerator::subschema_for::<$answer>),
            #[cfg(feature = "schema")]
            parts: &[],
            #[cfg(feature = "schema")]
            examples: &[],
        }
    };
    ($request:ty => $answer:ty, parts: $parts:expr, examples: $examples:expr) => {
        Schemas {
            #[cfg(feature = "schema")]
            request: Some(schemars::SchemaGenerator::subschema_for::<$request>),
            #[cfg(feature = "schema")]
            answer: Some(schemars::SchemaGenerator::subschema_for::<$answer>),
            #[cfg(feature = "schema")]
            parts: &$parts,
            #[cfg(feature = "schema")]
            examples: &$examples,
        }
    };
    ($request:ty => $answer:ty, parts: $parts:expr) => {
        Schemas {
            #[cfg(feature = "schema")]
            request: Some(schemars::SchemaGenerator::subschema_for::<$request>),
            #[cfg(feature = "schema")]
            answer: Some(schemars::SchemaGenerator::subschema_for::<$answer>),
            #[cfg(feature = "schema")]
            parts: &$parts,
            #[cfg(feature = "schema")]
            examples: &[],
        }
    };
    ($request:ty => $answer:ty, examples: $examples:expr) => {
        Schemas {
            #[cfg(feature = "schema")]
            request: Some(schemars::SchemaGenerator::subschema_for::<$request>),
            #[cfg(feature = "schema")]
            answer: Some(schemars::SchemaGenerator::subschema_for::<$answer>),
            #[cfg(feature = "schema")]
            parts: &[],
            #[cfg(feature = "schema")]
            examples: &$examples,
        }
    };
}

impl core::fmt::Debug for Record {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Record")
            .field("name", &self.name)
            .field("boundary", &self.boundary)
            .finish_non_exhaustive()
    }
}

impl Record {
    /// The record `json` read and answered under `context`.
    ///
    /// ```
    /// # use teistro::{Context, Ephemeris};
    /// # fn main() -> Result<(), teistro::Error> {
    /// let sdk = Context::builder().ephemeris([Ephemeris::None]).build()?;
    /// let resolve = teistro::records::record("time.resolve").expect("every build carries it");
    /// // A field the record does not have is refused, not ignored.
    /// let refused = resolve.answer(&sdk, r#"{"when": "noon"}"#).unwrap_err();
    /// assert_eq!(refused.status, teistro::Status::InvalidArg);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Whatever the record's reader refuses, named under its area, and
    /// whatever the area refuses once it runs.
    pub fn answer(&self, context: &Context, json: &str) -> Result<Answered, Error> {
        (self.run)(context, json)
    }

    /// Whether the record compares two contexts, so a caller may name a
    /// second one ([`Record::answer_against`]).
    ///
    /// ```
    /// let compares = |name| teistro::records::record(name).is_some_and(|record| record.compares());
    /// assert!(!compares("calendar.convert"));
    /// ```
    #[must_use]
    pub const fn compares(&self) -> bool {
        self.compares.is_some()
    }

    /// The record `json` read and answered under `context`, compared with
    /// `other`; a record that compares nothing answers under `context`
    /// alone, as [`Record::answer`] does.
    ///
    /// ```
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// use teistro::{Context, Ephemeris};
    ///
    /// let classical = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
    /// let kp = Context::builder().profile("kp-default").ephemeris([Ephemeris::Builtin]).build()?;
    /// let compare = teistro::records::record("chart.disagreements").expect("a chart build carries it");
    /// let birth = r#"{"first": {"instant": 2447000.25, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700}}"#;
    /// let answered = compare.answer_against(&classical, &kp, birth)?;
    /// assert_eq!(answered.value["otherProfile"], "kp-default");
    /// # }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Record::answer`], under either context.
    pub fn answer_against(
        &self,
        context: &Context,
        other: &Context,
        json: &str,
    ) -> Result<Answered, Error> {
        match self.compares {
            Some(compare) => compare(context, other, json),
            None => (self.run)(context, json),
        }
    }

    /// The record `json` answered under `context` at `detail`: the full
    /// answer, as [`Record::answer`] gives it, or its brief
    /// ([`Record::brief_of`]).
    ///
    /// ```
    /// # use teistro::{Context, Ephemeris};
    /// use teistro::records::Detail;
    /// # fn main() -> Result<(), teistro::Error> {
    /// let sdk = Context::builder().ephemeris([Ephemeris::None]).build()?;
    /// let convert = teistro::records::record("calendar.convert").expect("every build carries it");
    /// let asked = r#"{"date": {"year": 2026, "month": 10, "day": 10}, "into": "calendar.BIKRAM_SAMBAT"}"#;
    /// let brief = convert.answer_at(&sdk, asked, Detail::Brief)?;
    /// assert_eq!(brief.detail, Detail::Brief);
    /// assert_eq!(brief.value, convert.brief().of(convert.answer(&sdk, asked)?.value));
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Record::answer`].
    pub fn answer_at(
        &self,
        context: &Context,
        json: &str,
        detail: Detail,
    ) -> Result<Answered, Error> {
        let full = self.answer(context, json)?;
        Ok(self.at(full, detail))
    }

    /// The record answered against `other` at `detail`, as
    /// [`Record::answer_against`] and [`Record::answer_at`] together.
    ///
    /// ```
    /// # use teistro::{Context, Ephemeris};
    /// use teistro::records::Detail;
    /// # fn main() -> Result<(), teistro::Error> {
    /// let sdk = Context::builder().ephemeris([Ephemeris::None]).build()?;
    /// let convert = teistro::records::record("calendar.convert").expect("every build carries it");
    /// let asked = r#"{"date": {"year": 2026, "month": 10, "day": 10}, "into": "calendar.BIKRAM_SAMBAT"}"#;
    /// // A record that compares nothing answers under the first context alone.
    /// let brief = convert.answer_against_at(&sdk, &sdk, asked, Detail::Brief)?;
    /// assert_eq!(brief.value, convert.answer_at(&sdk, asked, Detail::Brief)?.value);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Record::answer_against`].
    pub fn answer_against_at(
        &self,
        context: &Context,
        other: &Context,
        json: &str,
        detail: Detail,
    ) -> Result<Answered, Error> {
        let full = self.answer_against(context, other, json)?;
        Ok(self.at(full, detail))
    }

    /// What its brief answer keeps of the full one, as the record
    /// declares it.
    ///
    /// ```
    /// let records = teistro::records::records();
    /// assert!(records.iter().any(|record| matches!(record.brief(), teistro::records::Brief::Keeps(_))));
    /// ```
    #[must_use]
    pub const fn brief(&self) -> Brief {
        self.brief
    }

    /// The brief of a full answer of this record's: its value projected
    /// by [`Record::brief`], its provenance kept whole for the caller and
    /// written by [`Brief::PROVENANCE`]. So an answer kept in full serves
    /// a brief one without being asked again. An answer already brief, or
    /// already selected by a caller's mask, is answered as it is.
    ///
    /// ```
    /// # use teistro::{Context, Ephemeris};
    /// use teistro::records::Detail;
    /// # fn main() -> Result<(), teistro::Error> {
    /// let sdk = Context::builder().ephemeris([Ephemeris::None]).build()?;
    /// let convert = teistro::records::record("calendar.convert").expect("every build carries it");
    /// let asked = r#"{"date": {"year": 2026, "month": 10, "day": 10}, "into": "calendar.BIKRAM_SAMBAT"}"#;
    /// let full = convert.answer(&sdk, asked)?;
    /// let brief = convert.brief_of(full);
    /// assert_eq!(brief.detail, Detail::Brief);
    /// assert_eq!(brief.value, convert.answer_at(&sdk, asked, Detail::Brief)?.value);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn brief_of(&self, full: Answered) -> Answered {
        match (full.detail, &full.fields) {
            (Detail::Brief, _) | (Detail::Full, Some(_)) => full,
            (Detail::Full, None) => Answered {
                value: self.brief.of(full.value),
                provenance: full.provenance,
                detail: Detail::Brief,
                fields: None,
            },
        }
    }

    fn at(&self, full: Answered, detail: Detail) -> Answered {
        match detail {
            Detail::Full => full,
            Detail::Brief => self.brief_of(full),
        }
    }

    /// `paths` as a caller's field mask over this record's full answer,
    /// each checked against its answer schema ([`Fields`]).
    ///
    /// ```
    /// let convert = teistro::records::record("calendar.convert").expect("every build carries it");
    /// assert!(convert.fields(["weekday"]).is_ok());
    /// let refused = convert.fields(["date.yaer"]).unwrap_err();
    /// assert_eq!(refused.status, teistro::Status::InvalidArg);
    /// assert_eq!(refused.field(), Some("fields[0]"));
    /// assert!(refused.message.contains("date.yaer"), "{}", refused.message);
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on `fields` for no path at all, and on `fields[i]`
    /// for a path that is not property names joined by `.` or that names
    /// a field the answer does not have; `UNSUPPORTED` for a record that
    /// states no answer schema.
    #[cfg(feature = "masks")]
    pub fn fields<I, S>(&self, paths: I) -> Result<Fields, Error>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let answers = answers::shapes();
        Fields::checked(
            self.name,
            paths.into_iter().map(Into::into).collect(),
            answers.of(self.name),
            answers.definitions(),
        )
    }

    /// The record `json` answered under `context`, its value selected by
    /// a caller's mask ([`Record::fields_of`]).
    ///
    /// ```
    /// # use teistro::{Context, Ephemeris};
    /// # fn main() -> Result<(), teistro::Error> {
    /// # #[cfg(feature = "schema")] {
    /// let sdk = Context::builder().ephemeris([Ephemeris::None]).build()?;
    /// let convert = teistro::records::record("calendar.convert").expect("every build carries it");
    /// let mask = convert.fields(["weekday"])?;
    /// let asked = r#"{"date": {"year": 2026, "month": 10, "day": 10}, "into": "calendar.BIKRAM_SAMBAT"}"#;
    /// let answered = convert.answer_fields(&sdk, asked, &mask)?;
    /// assert_eq!(answered.value, serde_json::json!({"weekday": "SATURDAY"}));
    /// assert_eq!(answered.fields, Some(mask));
    /// # }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Record::answer`], and as [`Record::fields_of`].
    pub fn answer_fields(
        &self,
        context: &Context,
        json: &str,
        fields: &Fields,
    ) -> Result<Answered, Error> {
        let full = self.answer(context, json)?;
        self.fields_of(full, fields)
    }

    /// The fields of a full answer of this record's a caller's mask keeps:
    /// its value projected by `fields`, its provenance kept whole for the
    /// caller and written as a brief one's ([`Answered::envelope`]).
    ///
    /// ```
    /// # use teistro::{Context, Ephemeris};
    /// use teistro::records::Detail;
    /// # fn main() -> Result<(), teistro::Error> {
    /// # #[cfg(feature = "schema")] {
    /// let sdk = Context::builder().ephemeris([Ephemeris::None]).build()?;
    /// let convert = teistro::records::record("calendar.convert").expect("every build carries it");
    /// let asked = r#"{"date": {"year": 2026, "month": 10, "day": 10}, "into": "calendar.BIKRAM_SAMBAT"}"#;
    /// let mask = convert.fields(["date.year"])?;
    /// let masked = convert.fields_of(convert.answer(&sdk, asked)?, &mask)?;
    /// assert_eq!(masked.value, serde_json::json!({"date": {"year": 2083}}));
    /// // Never of a brief answer: a mask selects from the full one.
    /// let brief = convert.answer_at(&sdk, asked, Detail::Brief)?;
    /// assert!(convert.fields_of(brief, &mask).is_err());
    /// # }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on `fields` for a mask made for another record, and
    /// for an answer that is not the full one: a brief answer, or one
    /// already masked (crux C1260).
    pub fn fields_of(&self, full: Answered, fields: &Fields) -> Result<Answered, Error> {
        if fields.record() != self.name {
            return Err(Error::invalid_arg(format!(
                "the mask was checked against `{}`, not `{}`",
                fields.record(),
                self.name
            ))
            .with_field("fields"));
        }
        if full.detail != Detail::Full || full.fields.is_some() {
            return Err(Error::invalid_arg(
                "a field mask selects from the full answer, not from a brief or masked one",
            )
            .with_field("fields")
            .with_hint("ask for the full answer, or leave the mask out for the brief one"));
        }
        Ok(Answered {
            value: fields.of(full.value),
            provenance: full.provenance,
            detail: Detail::Full,
            fields: Some(fields.clone()),
        })
    }

    /// The record's answer value as JSON Schema at `detail`, as
    /// [`Record::answer_schema`] writes it; at [`Detail::Brief`] narrowed
    /// ([`Brief::narrow`]) so that both a brief and a full answer hold to
    /// it, with what narrowing found.
    #[cfg(feature = "schema")]
    #[must_use]
    pub fn answer_schema_at(
        &self,
        generator: &mut schemars::SchemaGenerator,
        detail: Detail,
    ) -> Option<(serde_json::Value, Narrowed)> {
        let mut schema = self.answer_schema(generator)?.to_value();
        let narrowed = match detail {
            Detail::Full => Narrowed::default(),
            Detail::Brief => self.brief.narrow(&mut schema, generator.definitions()),
        };
        Some((schema, narrowed))
    }

    /// The record's request as JSON Schema, written into `generator`:
    /// the reference to it, its definitions left in the generator. Never
    /// stricter than the reader, because it is derived from the type the
    /// reader deserialises. `None` where that type carries no schema yet.
    #[cfg(feature = "schema")]
    #[must_use]
    pub fn request_schema(
        &self,
        generator: &mut schemars::SchemaGenerator,
    ) -> Option<schemars::Schema> {
        self.schemas.request.map(|schema| schema(generator))
    }

    /// The records the request carries inside it by name, each read by
    /// its own reader (`chart.found`'s `kp`, `almanac.days`'s `muhurta`),
    /// the `place` `geo.resolve` answers, and the festival rule language
    /// (`almanac.cells`'s `festivals`, `almanac.observance`'s
    /// `traditions`): the parts a caller may ask the schema of one at a
    /// time, where the whole would be more than a tool list should carry.
    #[cfg(feature = "schema")]
    #[must_use]
    pub fn parts(&self) -> &'static [&'static str] {
        self.schemas.parts
    }

    /// Requests the record answers, each as JSON, which a tool shows as
    /// its input schema's `examples`: one to three for the finders, none
    /// yet for most records.
    ///
    /// ```
    /// # #[cfg(feature = "muhurta")] {
    /// let elect = teistro::records::record("almanac.elect").expect("a muhurta build carries it");
    /// assert!((1..=3).contains(&elect.examples().len()));
    /// # }
    /// ```
    #[cfg(feature = "schema")]
    #[must_use]
    pub fn examples(&self) -> &'static [&'static str] {
        self.schemas.examples
    }

    /// The record's answer value as JSON Schema, as
    /// [`Record::request_schema`] writes the request's.
    #[cfg(feature = "schema")]
    #[must_use]
    pub fn answer_schema(
        &self,
        generator: &mut schemars::SchemaGenerator,
    ) -> Option<schemars::Schema> {
        self.schemas.answer.map(|schema| schema(generator))
    }
}

/// What a record answers: its value, and its provenance where the area
/// seals one. An answer that reads no sky and no setting, a numerology
/// profile or a match of two names, has none.
///
/// ```
/// # use teistro::{Context, Ephemeris};
/// # fn main() -> Result<(), teistro::Error> {
/// let sdk = Context::builder().ephemeris([Ephemeris::None]).build()?;
/// let convert = teistro::records::record("calendar.convert").expect("every build carries it");
/// let answered = convert.answer(
///     &sdk,
///     r#"{"date": {"year": 2026, "month": 10, "day": 10}, "into": "calendar.BIKRAM_SAMBAT"}"#,
/// )?;
/// // The answer speaks serde's bare spelling of a catalogue member.
/// assert_eq!(answered.value["date"]["calendar"], "BIKRAM_SAMBAT");
/// assert_eq!(answered.value["date"]["year"], 2083);
/// assert!(answered.provenance.is_none(), "a date converts without a sky");
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Answered {
    /// The value, as serde writes it.
    pub value: serde_json::Value,
    /// How it was produced: whole, whichever the detail, so its answer
    /// key identifies the full answer.
    pub provenance: Option<Provenance>,
    /// Whether `value` is the full answer or its brief.
    pub detail: Detail,
    /// The caller's mask `value` was selected by from the full answer,
    /// if one was named; `detail` is then [`Detail::Full`], the answer
    /// the mask selects from.
    pub fields: Option<Fields>,
}

impl Answered {
    fn sealed<T: serde::Serialize>(answer: Envelope<T>) -> Result<Answered, Error> {
        Ok(Answered {
            value: written(&answer.value)?,
            provenance: Some(answer.provenance),
            detail: Detail::Full,
            fields: None,
        })
    }

    fn plain<T: serde::Serialize>(value: &T) -> Result<Answered, Error> {
        Ok(Answered {
            value: written(value)?,
            provenance: None,
            detail: Detail::Full,
            fields: None,
        })
    }

    /// The answer as canonical JSON: `{value, provenance}` where it is
    /// sealed, the value alone where it is not.
    ///
    /// ```
    /// # use teistro::{Context, Ephemeris};
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let sdk = Context::builder().ephemeris([Ephemeris::None]).build()?;
    /// let convert = teistro::records::record("calendar.convert").expect("every build carries it");
    /// let answered = convert.answer(
    ///     &sdk,
    ///     r#"{"date": {"year": 2026, "month": 10, "day": 10}, "into": "calendar.BIKRAM_SAMBAT"}"#,
    /// )?;
    /// let json = answered.json();
    /// assert!(json.starts_with(r#"{"date":"#), "{json}");
    /// assert_eq!(serde_json::from_str::<serde_json::Value>(&json)?, answered.value);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn json(&self) -> String {
        match &self.provenance {
            Some(provenance) if self.detail == Detail::Full && self.fields.is_none() => {
                canonical_json(&Envelope::new(&self.value, provenance.clone()))
            }
            Some(_) => match self.envelope() {
                Ok(envelope) => canonical_json(&envelope),
                // A provenance serde cannot write is a type defect, as
                // `canonical_json` treats one: loud in a debug build.
                Err(why) => {
                    debug_assert!(false, "{why}");
                    String::new()
                }
            },
            None => canonical_json(&self.value),
        }
    }

    /// The answer as the envelope an agent reads: `{value, provenance}`,
    /// `provenance` left out where the area seals none; at
    /// [`Detail::Brief`], the provenance written by
    /// [`Brief::PROVENANCE`] and `detail: "brief"` beside them, saying
    /// that the answer key names the full answer this one is the brief of;
    /// under a caller's mask, the same provenance and `fields`, the paths
    /// the value was selected by, written even where no provenance is.
    ///
    /// ```
    /// use teistro::records::{Answered, Detail};
    /// use teistro_core::envelope::{Hash, Provenance, Version};
    ///
    /// let provenance = Provenance::new(
    ///     Version::new(0, 1, 0), 1, 1, "nepali-drik",
    ///     Hash::of(b"settings"), Hash::of(b"input"),
    /// );
    /// let key = provenance.answer_key().to_string();
    /// let brief = Answered {
    ///     value: serde_json::json!({"tithi": "SHUKLA_TRITIYA"}),
    ///     provenance: Some(provenance),
    ///     detail: Detail::Brief,
    ///     fields: None,
    /// };
    /// let envelope = brief.envelope()?;
    /// assert_eq!(envelope["detail"], "brief");
    /// assert_eq!(envelope["provenance"]["answer_key"], key);
    /// assert!(envelope["provenance"].get("input_hash").is_none());
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `INTERNAL` for a provenance serde cannot write, a type defect.
    pub fn envelope(&self) -> Result<serde_json::Value, Error> {
        let mut envelope = serde_json::Map::new();
        envelope.insert(String::from("value"), self.value.clone());
        if let Some(provenance) = &self.provenance {
            let written = written(provenance)?;
            let whole = self.detail == Detail::Full && self.fields.is_none();
            let provenance = if whole {
                written
            } else {
                Brief::PROVENANCE.of(written)
            };
            envelope.insert(String::from("provenance"), provenance);
            if self.detail == Detail::Brief {
                envelope.insert(
                    String::from("detail"),
                    serde_json::Value::from(Detail::Brief.name()),
                );
            }
        }
        // A masked value is marked whether or not it is sealed: its shape
        // is the call's, which nothing else in the envelope says.
        if let Some(fields) = &self.fields {
            envelope.insert(
                String::from("fields"),
                serde_json::Value::from(fields.paths()),
            );
        }
        Ok(serde_json::Value::Object(envelope))
    }
}

/// `almanac.observance`: each tradition reckoned `OTHER` under `other`,
/// the rest under `context`.
fn observance(context: &Context, other: &Context, json: &str) -> Result<Answered, Error> {
    let asked = crate::finders::ObservanceRequest::from_json(json)?;
    Answered::sealed(context.almanac().observance(&asked, Some(other))?)
}

/// `chart.disagreements`: the record's two charts, the first under
/// `context` and the second under `other`.
#[cfg(feature = "chart")]
fn disagreements(context: &Context, other: &Context, json: &str) -> Result<Answered, Error> {
    let asked = crate::ChartDisagreementRequest::from_json(json)?;
    Answered::sealed(context.chart().disagreements(other, &asked)?)
}

fn written<T: serde::Serialize>(value: &T) -> Result<serde_json::Value, Error> {
    serde_json::to_value(value)
        .map_err(|why| Error::internal(format!("an answer serde cannot write: {why}")))
}

/// What a pakshi day keeps in brief: the bird, its death bird and each yama's activity.
#[cfg(feature = "pakshi")]
const PAKSHI_BRIEF: Brief = Brief::Keeps(&[
    "date",
    "reading.day",
    "reading.bird",
    "reading.deathBird",
    "reading.deadToday",
    "reading.eaters",
    "reading.yamas.half",
    "reading.yamas.yama",
    "reading.yamas.span",
    "reading.yamas.activity",
    "reading.yamas.quality",
]);

/// What a rashifal answer keeps in brief: the period, its sky, each sign's readings and their words.
#[cfg(feature = "rashifal")]
const RASHIFAL_BRIEF: Brief = Brief::Keeps(&[
    "period.first",
    "period.last",
    "period.instant",
    "period.transits",
    "period.retrograde",
    "period.panchanga",
    "period.readings.rashi",
    "period.readings.saturn",
    "period.readings.events",
    "baseline",
    "plans",
]);

/// The records that read one subject and no place's day: numerology,
/// the navatara, the pakshi, the rashifal and a study.
fn reading_records() -> Vec<Record> {
    vec![
        #[cfg(feature = "numerology")]
        Record {
            name: "numerology.profile",
            boundary: "ts_numerology_profile",
            title: "A name and a birth date read under numerology",
            reads: None,
            run: |_, json| Answered::plain(&crate::NumerologyRequest::from_json(json)?.answer()?),
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::NumerologyRequest => teistro_numerology::Profile),
        },
        #[cfg(feature = "muhurta")]
        Record {
            name: "almanac.aayadi",
            boundary: "ts_aayadi",
            title: "A building's measure read by remainders under one vastu text",
            reads: None,
            run: |_, json| Answered::plain(&crate::AayadiRequest::from_json(json)?.answer()?),
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::AayadiRequest => teistro_muhurta::aayadi::Aayadi),
        },
        #[cfg(feature = "muhurta")]
        Record {
            name: "almanac.navatara",
            boundary: "ts_navatara",
            title: "The navatara chakra of a birth star",
            reads: None,
            run: |_, json| Answered::plain(&crate::NavataraRequest::from_json(json)?.answer()),
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::NavataraRequest => Vec<teistro_muhurta::tara::NavataraRow>),
        },
        #[cfg(feature = "pakshi")]
        Record {
            name: "almanac.pakshi",
            boundary: "ts_pakshi",
            title: "A native's bird over days, by Pancha Pakshi",
            reads: None,
            run: |context, json| {
                let asked = crate::PakshiRequest::from_json(json)?;
                Answered::sealed(context.almanac().pakshi_request(&asked)?)
            },
            compares: None,
            brief: PAKSHI_BRIEF,
            schemas: schemas!(crate::pakshi_request::RequestAsked => Vec<crate::PakshiDay>),
        },
        #[cfg(feature = "rashifal")]
        Record {
            name: "chart.rashifal",
            boundary: "ts_rashifal",
            title: "A period read for each of the twelve signs",
            reads: None,
            run: |context, json| {
                let asked = crate::RashifalBatch::from_json(json)?;
                Answered::sealed(context.chart().rashifal_answers(&asked)?)
            },
            compares: None,
            brief: RASHIFAL_BRIEF,
            schemas: schemas!(crate::rashifal_request::BatchAsked => Vec<crate::RashifalAnswer>),
        },
        #[cfg(feature = "research")]
        Record {
            name: "research.study",
            boundary: "ts_research",
            title: "Count or test rules over a batch of births",
            reads: None,
            run: |context, json| {
                let asked = crate::ResearchRequest::from_json(json)?;
                match context.research().request(&asked)? {
                    crate::ResearchAnswer::Counts(table) => Answered::sealed(table),
                    crate::ResearchAnswer::Tested(tested) => Answered::sealed(tested),
                }
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::research_request::RequestAsked => crate::research_request::Studied),
        },
    ]
}

/// Every record entry point this build carries, in name order.
///
/// ```
/// let names: Vec<&str> = teistro::records::records().iter().map(|record| record.name).collect();
/// assert!(names.contains(&"calendar.convert"));
/// assert!(names.is_sorted());
/// ```
#[must_use]
pub fn records() -> Vec<Record> {
    let mut all = reading_records();
    all.extend(map_records());
    all.extend(intl_records());
    #[cfg(feature = "chart")]
    all.extend(chart_records());
    #[cfg(feature = "chart")]
    all.extend(naming_records());
    all.extend(almanac_records());
    all.push(cells_record());
    all.push(sky_view_record());
    all.push(sky_pose_record());
    all.push(sky_state_record());
    all.push(day_series_record());
    all.extend(reach_records());
    all.extend(ashauch_records());
    all.extend(almanac_lookup_records());
    all.extend(almanac_words_records());
    all.extend(sankalpa_records());
    all.extend(time_records());
    all.extend(calendar_records());
    all.extend(settings_records());
    all.extend(geo_records());
    all.extend(engine_records());
    all.push(verify_record());
    all.extend(receipt_records());
    all.extend(finder_records());
    all.sort_by_key(|record| record.name);
    all
}

/// What `chart.found`'s brief keeps: every chart section but the
/// foundation's working (its day, chalit, timing and steps) and each
/// graha's components of strength, and every table asked but the
/// batch's hashes, the KP cusps and the fortitudes' working.
#[cfg(feature = "chart")]
const FOUND_BRIEF: Brief = Brief::Keeps(&[
    "charts.foundation.instant",
    "charts.foundation.place",
    "charts.foundation.kind",
    "charts.foundation.zodiac",
    "charts.foundation.lagna_deg",
    "charts.foundation.houses",
    "charts.foundation.grahas.graha",
    "charts.foundation.grahas.longitude_deg",
    "charts.foundation.grahas.speed_deg_per_day",
    "charts.foundation.grahas.placement",
    "charts.foundation.grahas.house",
    "charts.panchanga",
    "charts.vargas",
    "charts.state",
    "charts.aspects",
    "charts.points",
    "charts.houses",
    "charts.ashtakavarga",
    "charts.vimshopaka",
    "charts.vaiseshikamsa",
    "charts.shadbala.grahas.graha",
    "charts.shadbala.grahas.rupas",
    "charts.shadbala.grahas.required_rupas",
    "charts.shadbala.grahas.strong",
    "charts.bhava_bala",
    "charts.dasha_phala",
    "charts.jaimini",
    "charts.avakahada",
    "charts.moment",
    "charts.drawings",
    "charts.dashas",
    "readings",
    "plans",
    "sade_sati",
    "gochar",
    "hits",
    "sarvatobhadra",
    "dossier",
    "dignities",
    "fortitudes.scores",
    "fortitudes.planets",
    "fortitudes.almutens",
    "lots.sect",
    "lots.lots",
    "considerations",
    "perfections",
    "matchings",
    "svgs",
    "kp.chart.planets",
    "kp.significators",
    "kp.ruling",
    "prashna",
    "remedies",
    "lalkitab",
    "rectification",
    "varsha",
    "tithi_pravesha",
    "masa_pravesha",
    "western",
]);

/// The chart's records: founding, comparing, matching two names, and
/// grading a guna total into bands.
#[cfg(feature = "chart")]
fn chart_records() -> [Record; 4] {
    [
        Record {
            name: "matching.band",
            boundary: "ts_matching_band",
            title: "Grade a guna total out of 36 into bands, by a shipped table or a consumer's own, and say the band in words",
            reads: None,
            run: |context, json| {
                Answered::plain(
                    &context
                        .matching()
                        .band_words(&crate::BandRequest::from_json(json)?)?,
                )
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::BandRequest => crate::BandWords),
        },
        Record {
            name: "matching.naam",
            boundary: "ts_naam_milan",
            title: "Match two names by their first syllables",
            reads: None,
            run: |_, json| Answered::plain(&crate::NaamRequest::from_json(json)?.answer()?),
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::NaamRequest => crate::NaamMilan),
        },
        Record {
            name: "chart.found",
            boundary: "ts_chart_found",
            title: "Found charts and read every table asked of them",
            reads: Some(crate::FoundRequest::DESCRIPTION),
            run: |context, json| {
                let found = crate::FoundRequest::from_json(json)?.resolved(context.keys())?;
                let composed =
                    context
                        .chart()
                        .compose(&found.instants, &found.request, &found.records)?;
                let mut provenance = composed.founded.provenance.clone();
                // Where a resolved place's height came from (SR-90).
                provenance.applied_conventions.extend(
                    found
                        .height()
                        .cloned()
                        .map(|height| crate::asked::height_as_read(height, context.settings())),
                );
                Ok(Answered {
                    value: written(&composed)?,
                    provenance: Some(provenance),
                    detail: Detail::Full,
                    fields: None,
                })
            },
            compares: None,
            brief: FOUND_BRIEF,
            schemas: schemas!(fn crate::found_request::schema => crate::Composed<'static>, parts: crate::found_request::PARTS),
        },
        Record {
            name: "chart.disagreements",
            boundary: "ts_chart_disagreements",
            title: "Where two charts disagree: one birth under two settings, or two births",
            reads: None,
            run: |context, json| disagreements(context, context, json),
            compares: Some(disagreements),
            brief: Brief::Keeps(&[
                "otherProfile",
                "at",
                "compared",
                "lagna",
                "grahas",
                "nakshatra",
                "dashas",
                "yogas",
            ]),
            schemas: schemas!(fn crate::area::disagreement_schema => crate::ChartDisagreements, parts: []),
        },
    ]
}

/// The mundane, relocation and map records (`03-design/mundane-charts.md`,
/// `03-design/astrocartography.md`), each present with its feature.
fn map_records() -> Vec<Record> {
    vec![
        #[cfg(feature = "chart")]
        Record {
            name: "chart.mundane",
            boundary: "ts_chart_mundane",
            title: "The moment of a mundane chart: an ingress, a lunation, an eclipse, a conjunction or an event",
            reads: None,
            run: |context, json| {
                let asked = crate::MundaneRequest::from_json(json)?;
                Answered::sealed(context.chart().mundane_moment(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::MundaneRequest => crate::MundaneMoment),
        },
        #[cfg(feature = "western")]
        Record {
            name: "chart.relocated",
            boundary: "ts_chart_relocated",
            title: "A chart's angles and houses recast at other places",
            reads: None,
            run: |context, json| {
                let asked = crate::RelocationRequest::from_json(json)?;
                Answered::sealed(context.chart().relocated(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::RelocationRequest => crate::Relocation),
        },
        #[cfg(feature = "western")]
        Record {
            name: "chart.astrocartography",
            boundary: "ts_chart_astrocartography",
            title: "Each body's MC, IC, ASC and DSC lines on the Earth",
            reads: None,
            run: |context, json| {
                let asked = crate::AstrocartographyRequest::from_json(json)?;
                Answered::sealed(context.chart().astrocartography(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::AstrocartographyRequest => crate::Astrocartography),
        },
    ]
}

/// The locale engine's records.
fn intl_records() -> [Record; 7] {
    [
        Record {
            name: "intl.inWords",
            boundary: "ts_intl_in_words",
            title: "A number or an amount of money in words and figures",
            reads: None,
            run: |context, json| {
                Answered::plain(
                    &context
                        .intl()
                        .in_words(&crate::InWordsRequest::from_json(json)?)?,
                )
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::InWordsRequest => crate::InWords),
        },
        Record {
            name: "intl.time",
            boundary: "ts_intl_time",
            title: "A time of day as text and parts, in the locale's pattern",
            reads: None,
            run: |context, json| {
                Answered::plain(
                    &context
                        .intl()
                        .time(&crate::TimeTextRequest::from_json(json)?)?,
                )
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::TimeTextRequest => crate::CivilText),
        },
        Record {
            name: "intl.date",
            boundary: "ts_intl_date",
            title: "A date as text and parts, in the locale's pattern",
            reads: None,
            run: |context, json| {
                Answered::plain(
                    &context
                        .intl()
                        .date(&crate::DateTextRequest::from_json(json)?)?,
                )
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::DateTextRequest => crate::CivilText),
        },
        Record {
            name: "intl.lexicon",
            boundary: "ts_intl_lexicon",
            title: "Every catalogue member's names in a locale, romanised forms too",
            reads: None,
            run: |context, json| {
                Answered::plain(
                    &context
                        .intl()
                        .lexicon(&crate::LexiconRequest::from_json(json)?)?,
                )
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::LexiconRequest => crate::Lexicon),
        },
        render_record(),
        Record {
            name: "intl.lookup",
            boundary: "ts_intl_lookup",
            title: "The catalogue members a text may name, every candidate of each span",
            reads: None,
            run: |context, json| {
                Answered::plain(
                    &context
                        .intl()
                        .lookup(&crate::LookupRequest::from_json(json)?)?,
                )
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::LookupRequest => crate::Lookup),
        },
        Record {
            name: "intl.dates",
            boundary: "ts_intl_dates",
            title: "The Bikram Sambat and Gregorian dates a text names, every reading of each",
            reads: None,
            run: |context, json| {
                Answered::plain(
                    &context
                        .intl()
                        .dates(&crate::DatesRequest::from_json(json)?)?
                        .in_full()?,
                )
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::DatesRequest => crate::FoundDates),
        },
    ]
}

/// `intl.render`: a plan's items said in the context's locale.
fn render_record() -> Record {
    Record {
        name: "intl.render",
        boundary: "ts_intl_render",
        title: "A plan's items said in the context's locale",
        reads: Some(
            "`request` is `{\"items\": [{\"key\", \"params\"}]}`, each item as a composer's \
             plan writes it (a rashifal's `plans`, an interpretation's), its slots the JSON \
             `ts_intl_render` takes. Answers each item's `{key, text, resolvedFrom, fallback, \
             draft, warnings}` in order; a message no locale has is said as its key with a \
             warning. No item is `INVALID_ARG` on `render.items`.",
        ),
        run: |context, json| {
            Answered::plain(&context.intl().say(&crate::RenderRequest::from_json(json)?))
        },
        compares: None,
        brief: Brief::Whole,
        schemas: schemas!(crate::RenderRequest => Vec<crate::Said>),
    }
}

/// The naming of a child's records: the five `NamingArea` operations a
/// request answers whole. `load` is none, since what it answers is the
/// context it changes (`03-design/namakarana.md` §10).
#[cfg(feature = "chart")]
fn naming_records() -> [Record; 5] {
    [
        Record {
            name: "naming.syllables",
            boundary: "ts_naming_syllables",
            title: "The syllables a pada, a star or a sign names a child by",
            reads: None,
            run: |context, json| {
                Answered::plain(&crate::NamingSyllablesRequest::from_json(json)?.answer(context)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::NamingSyllablesRequest => Vec<teistro_matching::PadaSyllable>),
        },
        Record {
            name: "naming.read",
            boundary: "ts_naming_read",
            title: "Names read into the cakra, each with its clauses",
            reads: None,
            run: |context, json| {
                Answered::plain(&crate::NamingReadRequest::from_json(json)?.answer(context))
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::NamingReadRequest => Vec<crate::NameRead>),
        },
        Record {
            name: "naming.check",
            boundary: "ts_naming_check",
            title: "Names checked against a birth's pada",
            reads: None,
            run: |context, json| {
                Answered::plain(&crate::NamingCheckRequest::from_json(json)?.answer(context)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::NamingCheckRequest => Vec<crate::NameChecked>),
        },
        Record {
            name: "naming.of",
            boundary: "ts_naming_of",
            title: "The names a birth gives",
            reads: None,
            run: |context, json| {
                Answered::plain(&crate::NamingOfRequest::from_json(json)?.answer(context)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::NamingOfRequest => teistro_matching::Names),
        },
        Record {
            name: "naming.suggest",
            boundary: "ts_naming_suggest",
            title: "The names a book suggests for a birth",
            reads: None,
            run: |context, json| {
                Answered::plain(&crate::NamingSuggestRequest::from_json(json)?.answer(context)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::NamingSuggestRequest => teistro_matching::Suggestions),
        },
    ]
}

/// The almanac's records every build carries over a range: its change
/// points, anniversaries, its days with what is asked beside them, and its
/// festivals as a feed.
fn almanac_records() -> [Record; 4] {
    [
        Record {
            name: "almanac.anniversaries",
            boundary: "ts_almanac_anniversaries",
            title: "Anniversaries kept by the tithi over a span of years, for many people in one call, each day naming the rule that chose it",
            reads: None,
            run: |context, json| {
                let asked = crate::AnniversariesRequest::from_json(json)?;
                Answered::sealed(context.almanac().anniversaries_in_full(&asked)?)
            },
            compares: None,
            brief: Brief::Keeps(&[
                "anniversaries.key",
                "anniversaries.kind",
                "anniversaries.origin",
                "anniversaries.observance.rule",
                "anniversaries.observance.day",
                "anniversaries.observance.tithi",
                "anniversaries.observance.month",
                "anniversaries.observance.adhika",
                "anniversaries.observance.case",
                "anniversaries.observance.choice",
                "ekadashis",
                "observances",
                "unjudged",
            ]),
            schemas: schemas!(crate::area::AnniversariesAsked => teistro_panchanga::festival::Observances),
        },
        Record {
            name: "almanac.changes",
            boundary: "ts_almanac_changes",
            title: "Every instant in a range at which the tithi, nakshatra, yoga, karana, the Moon's or Sun's sign or the vara changes, one sorted list",
            reads: None,
            run: |context, json| {
                let asked = crate::ChangesRequest::from_json(json)?;
                Answered::sealed(context.almanac().changes(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::area::ChangesAsked => crate::ChangePoints),
        },
        Record {
            name: "almanac.days",
            boundary: "ts_panchanga_days",
            title: "Every day of a range at a place, and what is asked beside them",
            reads: Some(crate::DaysRequest::DESCRIPTION),
            run: days,
            compares: None,
            brief: Brief::Keeps(&[
                "days.day",
                "days.limbs",
                "days.kaalas",
                "days.durmuhurtas",
                "days.month",
                "days.moon",
                "days.sun",
                "days.omens",
                "festivals.value",
                "years.value",
                "eclipses.value",
                "nepalSambat.value",
                "muhurta.value.windows.at",
                "muhurta.value.windows.barredBy",
                "muhurta.value.windows.score",
                "muhurta.value.closed",
                "muhurta.value.daysJudged",
                "muhurta.value.daysCut",
                "muhurta.value.windowsBlackedOut",
                "muhurta.value.ranking",
                "muhurta.value.unjudged",
                "sky.value.from",
                "sky.value.to",
                "sky.value.sun.state",
                "sky.value.moon.state",
                "visible.value",
            ]),
            schemas: schemas!(fn crate::days_request::schema => crate::days_request::DaysWritten<'static>, parts: crate::days_request::PARTS),
        },
        Record {
            name: "almanac.festival_calendar",
            boundary: "ts_almanac_festival_calendar",
            title: "A range's festivals as an iCalendar feed",
            reads: None,
            run: festival_calendar,
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::area::FestivalCalendarAsked => String, parts: ["festivals"]),
        },
    ]
}

/// The almanac's records of a birth or a death: an ashauch, a household's,
/// a kin's relation, a rite's leave, a death's time and its first year.
fn ashauch_records() -> [Record; 6] {
    [
        Record {
            name: "almanac.ashauch",
            boundary: "ts_almanac_ashauch",
            title: "The period of impurity after a birth or a death, and the clause that set it",
            reads: None,
            run: |context, json| {
                let asked = crate::AshauchQuery::from_json(json)?;
                Answered::sealed(context.almanac().ashauch_query(&asked)?)
            },
            compares: None,
            brief: Brief::Keeps(&["key", "kind", "relation", "start", "end", "length", "days"]),
            schemas: schemas!(crate::ashauch_request::AshauchAsked => crate::ashauch::Ashauch),
        },
        Record {
            name: "almanac.household",
            boundary: "ts_almanac_household",
            title: "Several births and deaths and several observers in one request, each observer's overlapping periods resolved",
            reads: None,
            run: |context, json| {
                let asked = crate::HouseholdQuery::from_json(json)?;
                Answered::sealed(context.almanac().household_query(&asked)?)
            },
            compares: None,
            brief: Brief::Keeps(&[
                "observers.key",
                "observers.pureAt",
                "observers.periods.key",
                "observers.periods.kind",
                "observers.periods.relation",
                "observers.periods.start",
                "observers.periods.end",
                "observers.periods.length",
                "observers.periods.days",
            ]),
            schemas: schemas!(crate::ashauch_request::HouseholdAsked => crate::ashauch::HouseholdAnswer),
        },
        Record {
            name: "almanac.ashauchKin",
            boundary: "ts_almanac_ashauch_kin",
            title: "The ashauch relation and the sapinda degree a path in a family gives",
            reads: None,
            run: |_, json| Answered::plain(&crate::KinQuery::from_json(json)?.answer()?),
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::KinQuery => crate::ashauch::Kin),
        },
        Record {
            name: "almanac.ashauchRite",
            boundary: "ts_almanac_ashauch_rite",
            title: "Whether a rite may go on during a period of impurity, and the clause that says so",
            reads: None,
            run: |_, json| Answered::plain(&crate::RiteQuery::from_json(json)?.answer()?),
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::RiteQuery => crate::ashauch::RiteAnswer),
        },
        Record {
            name: "almanac.deathTime",
            boundary: "ts_almanac_death_time",
            title: "The panchaka, tripada and dvipada nakshatras and pushkara yogas at a death and its cremation, and the rites the texts tie to them",
            reads: None,
            run: |context, json| {
                let asked = crate::DeathTimeQuery::from_json(json)?;
                Answered::sealed(context.almanac().death_time_query(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::ashauch_request::DeathTimeAsked => crate::death_time::DeathTime),
        },
        Record {
            name: "almanac.firstYear",
            boundary: "ts_almanac_first_year",
            title: "A death's first year: the sixteen shraddhas, the sapindana and the first abdika, each on its day",
            reads: None,
            run: |context, json| {
                let asked = crate::FirstYearQuery::from_json(json)?;
                Answered::sealed(context.almanac().first_year_query(&asked)?)
            },
            compares: None,
            brief: Brief::Keeps(&[
                "key",
                "origin",
                "dayOne",
                "eleventhDay",
                "sapindana",
                "rites.rite",
                "rites.place",
                "rites.month",
                "rites.adhika",
                "rites.day",
                "rites.form",
                "rites.year",
                "rites.observance.day",
            ]),
            schemas: schemas!(crate::first_year_request::FirstYearAsked => crate::first_year::FirstYearSchedule),
        },
    ]
}

/// The almanac's lookups: what a pack holds, a digest, the next day of a
/// rule, and its days year by year.
fn almanac_lookup_records() -> [Record; 4] {
    [
        Record {
            name: "almanac.festivalPack",
            boundary: "ts_almanac_festival_pack",
            title: "Every rule of a festival pack with what it is: kind, tradition, communities, regions and fast, and the fields no source gives",
            reads: None,
            run: |context, json| {
                let asked = crate::PackRequest::from_json(json)?;
                Answered::plain(&context.almanac().festival_pack(&asked))
            },
            compares: None,
            brief: Brief::Keeps(&[
                "pack",
                "rules.key",
                "rules.form",
                "rules.meta",
                "rules.subjectTo",
                "rules.lastYear",
            ]),
            schemas: schemas!(crate::area::PackAsked => crate::PackListing),
        },
        Record {
            name: "almanac.digest",
            boundary: "ts_almanac_digest",
            title: "A range of days as a compact digest a small process reads with no engine",
            reads: None,
            run: digest,
            compares: None,
            brief: Brief::Keeps(&["format", "days", "size", "seal"]),
            schemas: schemas!(crate::area::DigestAsked => DigestWritten, parts: ["festivals"]),
        },
        Record {
            name: "almanac.next",
            boundary: "ts_almanac_next",
            title: "The next day a festival rule or a kind of day (Ekadashi, Purnima, Amavasya, Sankranti) falls on after an instant at a place",
            reads: None,
            run: |context, json| {
                let asked = crate::NextRequest::from_json(json)?;
                Answered::sealed(context.almanac().next_in_full(&asked)?)
            },
            compares: None,
            brief: Brief::Keeps(&[
                "day",
                "keys",
                "from",
                "searchedDays",
                "festivals.observances.rule",
                "festivals.observances.day",
                "festivals.observances.tithi",
                "festivals.observances.month",
                "festivals.observances.choice",
                "festivals.ekadashis",
                "festivals.unjudged",
            ]),
            schemas: schemas!(crate::area::NextAsked => crate::NextOccurrence, parts: ["festivals"]),
        },
        Record {
            name: "almanac.occurrences",
            boundary: "ts_almanac_occurrences",
            title: "Every day a festival rule or a kind of day falls on, year by year over a span of years, a year it falls on no day or on two said so",
            reads: None,
            run: |context, json| {
                let asked = crate::OccurrencesRequest::from_json(json)?;
                Answered::sealed(context.almanac().occurrences_in_full(&asked)?)
            },
            compares: None,
            brief: Brief::Keeps(&[
                "keys",
                "years.year",
                "years.days",
                "years.festivals.observances.rule",
                "years.festivals.observances.day",
                "years.festivals.observances.tithi",
                "years.festivals.observances.month",
                "years.festivals.ekadashis",
                "years.festivals.unjudged",
            ]),
            schemas: schemas!(crate::area::OccurrencesAsked => crate::Occurrences, parts: ["festivals"]),
        },
    ]
}

/// The rest of the almanac's records: the day in sentences, why a
/// published day differs, and where two reckonings disagree.
fn almanac_words_records() -> [Record; 3] {
    [
        Record {
            name: "almanac.sentences",
            boundary: "ts_almanac_sentences",
            title: "One day's facts as short declarative sentences, every value taken from the day's answer, in a locale that carries the templates",
            reads: None,
            run: |context, json| {
                let asked = crate::SentencesRequest::from_json(json)?;
                Answered::sealed(context.almanac().sentences(&asked)?)
            },
            compares: None,
            brief: Brief::Keeps(&["sentences.text", "locale", "withheld", "draft"]),
            schemas: schemas!(crate::area::SentencesAsked => crate::DaySentences),
        },
        Record {
            name: "almanac.publishedReasons",
            boundary: "ts_almanac_published_reasons",
            title: "Why each published festival day differs from the rule's: the place, the sky or the shipped rule that gives it, or the publisher's own choice",
            reads: None,
            // The agent server computes over the one engine its command
            // line chose (`mcp-server.md` D6), so no other sky is tried;
            // the places and the shipped packs are.
            run: |context, json| {
                let asked = crate::PublishedReasonsRequest::from_json(json)?;
                Answered::sealed(context.almanac().published_reasons_request(&[], &asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::area::ReasonsAsked => crate::PublishedReasons, parts: ["festivals"]),
        },
        Record {
            name: "almanac.disagreements",
            boundary: "ts_almanac_disagreements",
            title: "Where two reckonings of a range disagree: each month, day and festival that differs, both answers, the reason and the margin",
            reads: None,
            run: |context, json| almanac_disagreements(context, context, json),
            compares: Some(almanac_disagreements),
            brief: Brief::Keeps(&[
                "days.value.otherProfile",
                "days.value.compared",
                "days.value.months.first",
                "days.value.months.last",
                "days.value.months.official.amanta",
                "days.value.months.official.kind",
                "days.value.months.other.amanta",
                "days.value.months.other.kind",
                "days.value.months.reason",
                "days.value.months.marginMinutes",
                "days.value.days.date",
                "days.value.days.tithi.official.member",
                "days.value.days.tithi.other.member",
                "days.value.days.tithi.reason",
                "days.value.days.tithi.marginMinutes",
                "festivals.value.otherProfile",
                "festivals.value.compared",
                "festivals.value.observances.rule",
                "festivals.value.observances.official.day",
                "festivals.value.observances.other.day",
                "festivals.value.observances.reason",
                "festivals.value.observances.marginMinutes",
                "festivals.value.ekadashis.rule",
                "festivals.value.ekadashis.official.day",
                "festivals.value.ekadashis.other.day",
                "festivals.value.ekadashis.reason",
                "festivals.value.ekadashis.marginMinutes",
            ]),
            schemas: schemas!(crate::area::DisagreementAsked => crate::Disagreements, parts: ["festivals"]),
        },
    ]
}

/// `almanac.disagreements`: one range reckoned under two contexts, the
/// first the call's (`03-design/setup-disagreements.md`).
fn almanac_disagreements(
    context: &Context,
    other: &Context,
    json: &str,
) -> Result<Answered, Error> {
    let asked = crate::DisagreementRequest::from_json(json)?;
    Answered::plain(&context.almanac().disagreements_request(other, &asked)?)
}

/// A sankalpa's records (`03-design/sankalpa.md`): the time it recites,
/// and the sankalpa in words by a tradition's template.
fn sankalpa_records() -> [Record; 2] {
    [
        Record {
            name: "almanac.sankalpa",
            boundary: "ts_almanac_sankalpa",
            title: "The time a sankalpa recites at an instant and a place",
            reads: None,
            run: |context, json| {
                let asked = crate::SankalpaRequest::from_json(json)?;
                Answered::sealed(context.almanac().sankalpa_request(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::sankalpa_request::SankalpaAsked => crate::Sankalpa),
        },
        Record {
            name: "almanac.sankalpaWords",
            boundary: "ts_almanac_sankalpa_words",
            title: "A sankalpa said in words by a tradition's template, filled with the time at an instant and a place and the performer, gotra, purpose, place and pitris given",
            reads: None,
            run: |context, json| {
                let asked = crate::SankalpaWordsRequest::from_json(json)?;
                Answered::sealed(context.almanac().sankalpa_words_request(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::sankalpa_request::SankalpaWordsAsked => crate::SankalpaWords),
        },
    ]
}

/// `almanac.cells`: a month grid's cells (SR-84).
fn cells_record() -> Record {
    Record {
        name: "almanac.cells",
        boundary: "ts_almanac_cells",
        title: "What a month grid prints of every date in a range: the sunrise tithi and its paksha, the lunar month, the tithis ending before the next sunrise, kshaya or vriddhi, and the festivals when asked",
        reads: None,
        run: |context, json| {
            let asked = crate::CellsRequest::from_json(json)?;
            Answered::sealed(context.almanac().cells(&asked)?)
        },
        compares: None,
        brief: Brief::Whole,
        schemas: schemas!(crate::area::CellsAsked => crate::DayCells, parts: ["festivals"]),
    }
}

/// The sky view at a place and an instant (`03-design/sky-view.md`).
fn sky_view_record() -> Record {
    Record {
        name: "almanac.skyView",
        boundary: "ts_almanac_sky_view",
        title: "Where every graha and junction star stands in the local sky, with the ecliptic and the horizon",
        reads: None,
        run: |context, json| {
            let asked = crate::SkyViewRequest::from_json(json)?;
            Answered::sealed(context.almanac().sky_view_query(&asked)?)
        },
        compares: None,
        brief: Brief::Keeps(&["at", "grahas", "stars"]),
        schemas: schemas!(crate::sky_view_request::SkyViewAsked => crate::sky_view::SkyView),
    }
}

/// A device's camera pointed at the sky view (`03-design/sky-pose.md`).
fn sky_pose_record() -> Record {
    Record {
        name: "almanac.skyPose",
        boundary: "ts_almanac_sky_pose",
        title: "Where every graha, junction star, ecliptic point and horizon point falls in a device camera's picture",
        reads: None,
        run: |context, json| {
            let asked = crate::SkyPoseRequest::from_json(json)?;
            Answered::sealed(context.almanac().sky_pose_query(&asked)?)
        },
        compares: None,
        brief: Brief::Keeps(&[
            "pose",
            "sky.at",
            "sky.grahas",
            "sky.stars",
            "screen.grahas",
            "screen.stars",
        ]),
        schemas: schemas!(fn crate::sky_view_request::pose_schema => crate::sky_pose::SkyPose, parts: []),
    }
}

/// The sky state at a place and some instants (#558): the Sun's and the
/// Moon's altitude and azimuth, and the Moon's light.
fn sky_state_record() -> Record {
    Record {
        name: "almanac.skyState",
        boundary: "ts_almanac_sky_state",
        title: "The sky at a place at instants: the Sun's and the Moon's altitude and azimuth, and the Moon's phase angle, lit fraction and bright limb",
        reads: None,
        run: |context, json| {
            let asked = crate::SkyStateRequest::from_json(json)?;
            Answered::sealed(context.almanac().sky_state(&asked)?)
        },
        compares: None,
        brief: Brief::Whole,
        schemas: schemas!(crate::area::SkyStateAsked => Vec<crate::SkyMoment>),
    }
}

/// A day's full series from sunrise to sunrise (#556): every window the
/// day holds, in the order they begin.
fn day_series_record() -> Record {
    Record {
        name: "almanac.daySeries",
        boundary: "ts_almanac_day_series",
        title: "A day's full series from sunrise to sunrise: choghadiya, muhurtas, kaalas, Abhijit, Brahma muhurta, durmuhurtas, varjyam, amrit kalam, horas, velas and vasas, each with its kind, member, start, end and nature",
        reads: None,
        run: |context, json| {
            let asked = crate::DaySeriesRequest::from_json(json)?;
            Answered::sealed(context.almanac().day_series(&asked)?)
        },
        compares: None,
        brief: Brief::Whole,
        schemas: schemas!(crate::area::DaySeriesAsked => crate::DaySeries),
    }
}

/// What reaches past the muhurta family (`03-design/panchanga-reach.md`):
/// the panchanga's own longitudes at instants, the season's blackouts
/// over a range, and positions in any frame (`03-design/frame-knobs.md`
/// §4), the JSON twin of `ts_positions`, the Sun's crossings of any
/// altitude over a range (#547), each day's limbs explained (#557), and
/// the spans of a range by kind (#555).
fn reach_records() -> [Record; 6] {
    [
        Record {
            name: "almanac.limbAngles",
            boundary: "ts_almanac_limb_angles",
            title: "The Sun's and the Moon's sidereal longitudes at instants as the panchanga's limbs read them, with the elongation and the yoga's sum",
            reads: None,
            run: |context, json| {
                let asked = crate::LimbAnglesRequest::from_json(json)?;
                Answered::sealed(context.almanac().limb_angles_request(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::limb_angles_request::LimbAnglesAsked => Vec<crate::LimbAngles>),
        },
        Record {
            name: "almanac.rangeSpans",
            boundary: "ts_almanac_range_spans",
            title: "The spans of a range of days by kind, each joined across midnight and clipped to the range: the panchaka as one run, bhadra, kharmas, malmas and the rikta tithis",
            reads: None,
            run: |context, json| {
                let asked = crate::RangeSpansRequest::from_json(json)?;
                Answered::sealed(context.almanac().range_spans(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::area::RangeSpansAsked => Vec<crate::RangeSpan>),
        },
        Record {
            name: "almanac.sunCrossings",
            boundary: "ts_almanac_sun_crossings",
            title: "The Sun's crossings of any altitudes on every date of a range: the twilights, the golden hour's edge or any altitude named, rising and setting, or whether it stays above or below",
            reads: None,
            run: |context, json| {
                let asked = crate::SunCrossingsRequest::from_json(json)?;
                Answered::sealed(context.almanac().sun_crossings(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::area::SunCrossingsAsked => Vec<crate::SunCrossingDay>),
        },
        Record {
            name: "almanac.limbDetails",
            boundary: "ts_almanac_limb_details",
            title: "Each day's limbs explained over a range of dates: the angles at sunrise, each tithi, nakshatra, yoga and karana with its place, arc, times and the sunrises it held (a vriddhi or a kshaya), and the nakshatras' padas with their navamsha signs",
            reads: None,
            run: |context, json| {
                let asked = crate::LimbDetailsRequest::from_json(json)?;
                Answered::sealed(context.almanac().limb_details(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::area::LimbDetailsAsked => Vec<crate::LimbDetailDay>),
        },
        Record {
            name: "almanac.blackouts",
            boundary: "ts_almanac_blackouts",
            title: "The blackouts the Sun and the Moon make over a range of days (Chaturmas, an adhika month, Kharmas and the rest) by the profile",
            reads: None,
            run: |context, json| {
                let asked = crate::BlackoutsRequest::from_json(json)?;
                Answered::sealed(context.almanac().blackouts_request(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::blackouts_request::BlackoutsAsked => Vec<crate::Blackout>),
        },
        Record {
            name: "frame.positions",
            boundary: "ts_frame_positions",
            title: "Positions of bodies at instants in any frame: geocentric, topocentric, heliocentric or barycentric; of date or J2000; ecliptic or equatorial; tropical or sidereal; apparent, true or between",
            reads: None,
            run: |context, json| {
                let asked = crate::FramePositionsRequest::from_json(json)?;
                Answered::sealed(context.frame().positions(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::positions_request::FramePositionsAsked => crate::Completed),
        },
    ]
}

/// What a text claims of the time, checked against the sankalpa at an
/// instant and a place (`03-design/lexicon.md` §3), sealed with the
/// sankalpa's provenance.
fn verify_record() -> Record {
    Record {
        name: "verify.claims",
        boundary: "ts_verify_claims",
        title: "What a text claims of the time, each claim held, contradicted or unread",
        reads: None,
        run: |context, json| {
            let asked = crate::verify::ClaimsRequest::from_json(json)?;
            Answered::sealed(context.verify().claims(&asked)?)
        },
        compares: None,
        brief: Brief::Whole,
        schemas: schemas!(crate::area::verify::ClaimsAsked => crate::verify::Claims),
    }
}

/// Receipts (`03-design/receipts-and-datasets.md` §1, SR-51): a record
/// answered with a receipt, and a receipt checked by answering it again.
/// Neither is sealed: what each answers carries its own versions.
fn receipt_records() -> [Record; 2] {
    [
        Record {
            name: "verify.issue",
            boundary: "ts_verify_issue",
            title: "A record answered with a receipt that lets it be computed again",
            reads: None,
            run: |context, json| {
                let asked = crate::verify::IssueRequest::from_json(json)?;
                Answered::plain(&context.verify().issue(&asked)?)
            },
            compares: None,
            brief: Brief::Keeps(&[
                "answer",
                "receipt.format",
                "receipt.record",
                "receipt.requestDigest",
                "receipt.outputDigest",
                "receipt.digest",
            ]),
            schemas: schemas!(crate::verify::IssueRequest => crate::verify::Issued),
        },
        Record {
            name: "verify.receipt",
            boundary: "ts_verify_receipt",
            title: "A receipt checked: its record answered again and the digests compared",
            reads: None,
            run: |context, json| {
                let receipt = crate::verify::Receipt::from_json(json)?;
                Answered::plain(&context.verify().receipt(&receipt))
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::verify::Receipt => crate::verify::ReceiptCheck),
        },
    ]
}

/// The election search's examples: a month's marriage windows at
/// Kathmandu, and a week's journey east read against a native.
#[cfg(all(feature = "schema", feature = "muhurta"))]
const ELECT_EXAMPLES: [&str; 2] = [
    r#"{"first": {"year": 2026, "month": 11, "day": 20}, "last": {"year": 2026, "month": 12, "day": 15}, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "utcOffsetSeconds": 20700, "muhurta": {"rules": "RAMAN_MARRIAGE", "most": 3}}"#,
    r#"{"first": {"year": 2026, "month": 12, "day": 1}, "last": {"year": 2026, "month": 12, "day": 7}, "latitudeDeg": 28.6139, "longitudeDeg": 77.209, "utcOffsetSeconds": 19800, "muhurta": {"rules": "RAMAN_YATRA", "direction": "EAST", "native": {"star": "ROHINI", "moonSign": "TAURUS"}, "most": 5}}"#,
];

/// The observance finder's examples: the Smarta and the Vaishnava
/// Ekadashi over a year, and Haribodhini Ekadashi at Kathmandu in 2025.
#[cfg(feature = "schema")]
const OBSERVANCE_EXAMPLES: [&str; 2] = [
    r#"{"year": 2026, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "utcOffsetSeconds": 20700, "traditions": [{"name": "smarta", "festivals": {"rules": "DHARMASINDHU"}, "rule": "EKADASHI_SMARTA"}, {"name": "vaishnava", "festivals": {"rules": "DHARMASINDHU"}, "rule": "EKADASHI_VAISHNAVA"}]}"#,
    r#"{"first": {"year": 2025, "month": 10, "day": 15}, "last": {"year": 2025, "month": 11, "day": 15}, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700, "traditions": [{"name": "nepal", "festivals": {"rules": "NEPAL_PANCHANGA"}, "rule": "HARIBODHINI_EKADASHI"}]}"#,
];

/// The people digest's example: two births read on one day at Kathmandu.
#[cfg(all(feature = "schema", feature = "chart", feature = "muhurta"))]
const PEOPLE_EXAMPLES: [&str; 1] = [
    r#"{"day": {"year": 2026, "month": 11, "day": 1}, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "utcOffsetSeconds": 20700, "people": [{"name": "Asha", "instant": 2447000.25, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700}, {"name": "Ravi", "instant": 2451545.0, "latitudeDeg": 19.076, "longitudeDeg": 72.8777, "utcOffsetSeconds": 19800}]}"#,
];

/// The finders (A2-1): the election search, the observance finder and the
/// people digest, each with the examples its tool shows. The observance
/// finder compares: a tradition reckoned `OTHER` is reckoned under the
/// second context a caller names (an agent's `other`, a binding's second
/// argument), and refused by its field when there is none.
fn finder_records() -> Vec<Record> {
    vec![
        #[cfg(feature = "muhurta")]
        Record {
            name: "almanac.elect",
            boundary: "ts_almanac_elect",
            title: "The times a muhurta rule set leaves over a range at a place, ranked, each with the clauses that hold for it and against it",
            reads: None,
            run: |context, json| {
                let asked = crate::finders::ElectRequest::from_json(json)?;
                Answered::sealed(context.almanac().elect(&asked)?)
            },
            compares: None,
            brief: Brief::Keeps(&[
                "windows.rank",
                "windows.at",
                "windows.open",
                "windows.holds.clause",
                "windows.holds.grade",
                "windows.fails.clause",
                "windows.barredBy",
                "closed",
                "daysJudged",
                "daysCut",
                "windowsBlackedOut",
                "ranking",
                "unjudged",
            ]),
            schemas: schemas!(crate::area::almanac::elect::ElectAsked => crate::finders::Elections, parts: ["muhurta"], examples: ELECT_EXAMPLES),
        },
        Record {
            name: "almanac.observance",
            boundary: "ts_almanac_observance",
            title: "When an observance falls in a year or a window under each named tradition, paired, with what differs and why where they part",
            reads: None,
            run: |context, json| {
                let asked = crate::finders::ObservanceRequest::from_json(json)?;
                Answered::sealed(context.almanac().observance(&asked, None)?)
            },
            compares: Some(observance),
            brief: Brief::Keeps(&[
                "traditions.name",
                "traditions.rule",
                "traditions.reckoning",
                "traditions.profile",
                "occurrences.month",
                "occurrences.adhika",
                "occurrences.kept.tradition",
                "occurrences.kept.day",
                "occurrences.kept.fast.rule",
                "occurrences.kept.fast.tithi",
                "occurrences.kept.fast.month",
                "occurrences.kept.fast.adhika",
                "occurrences.kept.fast.choice",
                "occurrences.kept.fast.day",
                "occurrences.kept.fast.parana.day",
                "occurrences.kept.fast.parana.kept.span",
                "occurrences.agree",
                "occurrences.differs",
                "occurrences.reason",
                "unjudged",
                "parted",
            ]),
            schemas: schemas!(crate::area::almanac::observance::ObservanceAsked => crate::finders::ObservanceFinding, parts: ["traditions"], examples: OBSERVANCE_EXAMPLES),
        },
        #[cfg(all(feature = "chart", feature = "muhurta"))]
        Record {
            name: "almanac.people",
            boundary: "ts_almanac_people",
            title: "A day for many people at once: each one's running dasha, transits, the day's hits on their chart, tara and chandrabala",
            reads: None,
            run: |context, json| {
                let asked = crate::finders::PeopleRequest::from_json(json)?;
                Answered::sealed(context.almanac().people(&asked)?)
            },
            compares: None,
            brief: Brief::Keeps(&[
                "day",
                "sunrise",
                "nextSunrise",
                "nakshatra",
                "moonSign",
                "dasha",
                "people.name",
                "people.birthStar",
                "people.moonSign",
                "people.lagna",
                "people.dasha",
                "people.tara",
                "people.chandraHouse",
                "people.chandrashtama",
                "people.sadeSati",
                "people.transits.graha",
                "people.transits.house",
                "people.transits.verdict",
                "people.hits",
            ]),
            schemas: schemas!(crate::area::almanac::people::PeopleAsked => crate::finders::PeopleDigest, examples: PEOPLE_EXAMPLES),
        },
    ]
}

/// The engine passthrough (ADR-0030): what the engine says it offers,
/// and one of its own operations called by name. Each answer is sealed
/// with a provenance naming the engine, because nothing of the SDK
/// computed it.
fn engine_records() -> [Record; 2] {
    [
        Record {
            name: "engine.call",
            boundary: "ts_ephemeris_call",
            title: "One of the engine's own operations, called by name",
            reads: Some(crate::EngineCall::DESCRIPTION),
            run: |context, json| {
                let asked = crate::EngineCall::from_json(json)?;
                let arguments = serde_json::Value::Object(asked.arguments.clone());
                let value = context.engine().call(&asked.name, &arguments)?;
                engine_answer(context, &asked, &asked.name, value)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::EngineCall => serde_json::Value),
        },
        Record {
            name: "engine.manifest",
            boundary: "ts_ephemeris_manifest",
            title: "Everything the engine offers of its own, with each operation's parameters",
            reads: Some(crate::ManifestRequest::DESCRIPTION),
            run: |context, json| {
                let asked = crate::ManifestRequest::from_json(json)?;
                let manifest = context.engine().manifest()?;
                engine_answer(context, &asked, "manifest", written(&manifest)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::ManifestRequest => crate::NativeManifest),
        },
    ]
}

/// An engine's answer sealed: the request's hash, and the engine's
/// identity with the operation as its one step.
fn engine_answer<T: serde::Serialize>(
    context: &Context,
    asked: &T,
    step: &str,
    value: serde_json::Value,
) -> Result<Answered, Error> {
    let provenance = context.stamped(
        teistro_core::envelope::content_hash(asked),
        teistro_port_ephemeris::Frame::CANONICAL,
        vec![format!("engine.{step}")],
    );
    Answered::sealed(Envelope::sealing(value, provenance))
}

/// The geo port's records: a place resolved through the context's
/// provider, and the place catalogue's questions (`03-design/geo-port.md`
/// §5 and §12).
fn geo_records() -> [Record; 6] {
    [
        Record {
            name: "geo.resolve",
            boundary: "ts_geo_resolve",
            title: "A place's IANA zone, ground height and ISO 3166 admin codes, from the context's geo provider",
            reads: None,
            run: |context, json| {
                Answered::plain(
                    &context
                        .geo()
                        .resolve(&crate::PlaceRequest::from_json(json)?)?,
                )
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::PlaceRequest => crate::ResolvedPlace),
        },
        Record {
            name: "geo.search",
            boundary: "ts_geo_search",
            title: "Places matching a name in any script, ranked as the context's geo provider ranks them",
            reads: None,
            run: |context, json| {
                let asked: crate::PlaceSearch = teistro_core::strict::read(json, "geo")?;
                Answered::plain(&context.geo().search(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::PlaceSearch => Vec<crate::FoundPlace>),
        },
        Record {
            name: "geo.reverse",
            boundary: "ts_geo_reverse",
            title: "The named places nearest a point and the admin units holding it, from the context's geo provider",
            reads: None,
            run: |context, json| {
                let asked: crate::PlaceReverse = teistro_core::strict::read(json, "geo")?;
                Answered::plain(&context.geo().reverse(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::PlaceReverse => crate::NearbyPlaces),
        },
        Record {
            name: "geo.names",
            boundary: "ts_geo_names",
            title: "A place's names by language and script, and the one chosen for each language asked",
            reads: None,
            run: |context, json| {
                let asked: crate::PlaceNamesRequest = teistro_core::strict::read(json, "geo")?;
                Answered::plain(&context.geo().names(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::PlaceNamesRequest => crate::PlaceNames),
        },
        Record {
            name: "geo.place",
            boundary: "ts_geo_place",
            title: "A place by its id, a retired id followed to its survivor, with its id line, zone and population",
            reads: None,
            run: |context, json| {
                let asked: crate::PlaceLookup = teistro_core::strict::read(json, "geo")?;
                Answered::plain(&context.geo().place(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::PlaceLookup => crate::LookedUpPlace),
        },
        Record {
            name: "geo.list",
            boundary: "ts_geo_list",
            title: "The places of an admin unit, by level and kind, ranked by population counted or modelled",
            reads: None,
            run: |context, json| {
                let asked: crate::PlaceListing = teistro_core::strict::read(json, "geo")?;
                Answered::plain(&context.geo().list(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::PlaceListing => Vec<crate::NamedPlace>),
        },
    ]
}

/// The clock records: what `TimeArea` answers, each read from its own
/// request record.
fn time_records() -> [Record; 3] {
    [
        Record {
            name: "time.resolve",
            boundary: "ts_time_resolve",
            title: "A civil date and time in a zone, as an instant",
            reads: Some(crate::ResolveRequest::DESCRIPTION),
            run: |context, json| {
                let asked = crate::ResolveRequest::from_json(json)?;
                Answered::plain(&context.time().resolve(&asked.civil, &asked.zone)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::time_request::ResolveAsked => crate::Resolved),
        },
        Record {
            name: "time.civil",
            boundary: "ts_time_civil",
            title: "An instant read on a zone's clock, in a calendar",
            reads: Some(crate::CivilRequest::DESCRIPTION),
            run: |context, json| {
                let asked = crate::CivilRequest::from_json(json)?;
                let (civil, zone) =
                    context
                        .time()
                        .civil_of(asked.instant, &asked.zone, asked.calendar)?;
                Answered::plain(&crate::CivilReading { civil, zone })
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::time_request::CivilAsked => crate::CivilReading),
        },
        Record {
            name: "time.convert",
            boundary: "ts_time_convert",
            title: "An instant carried between UT1, TT and UTC, and what was applied",
            reads: Some(crate::ScaleRequest::DESCRIPTION),
            run: |context, json| {
                let asked = crate::ScaleRequest::from_json(json)?;
                Answered::plain(&context.time().convert(asked.jd, asked.from, asked.to)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::ScaleRequest => crate::scale::Conversion),
        },
    ]
}

/// The calendar records: what `CalendarArea` answers, each read from its
/// own request record.
fn calendar_records() -> [Record; 4] {
    [
        Record {
            name: "calendar.convert",
            boundary: "ts_calendar_convert",
            title: "A date written in another calendar, with its weekday",
            reads: Some(crate::CalendarRequest::DESCRIPTION),
            run: |context, json| {
                let asked = crate::CalendarRequest::from_json(json)?;
                let calendars = context.calendar();
                let date = calendars.convert(&asked.date, asked.into)?;
                let weekday = calendars.weekday_of(&date)?;
                Answered::plain(&crate::CalendarReading { date, weekday })
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::time_request::CalendarAsked => crate::CalendarReading),
        },
        Record {
            name: "calendar.in_era",
            boundary: "ts_calendar_in_era",
            title: "A date viewed in a named era, with its weekday",
            reads: Some(crate::InEraRequest::DESCRIPTION),
            run: |context, json| {
                let asked = crate::InEraRequest::from_json(json)?;
                let calendars = context.calendar();
                let date = calendars.in_era(&asked.date, asked.era)?;
                let weekday = calendars.weekday_of(&date)?;
                Answered::plain(&crate::CalendarReading { date, weekday })
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::time_request::InEraAsked => crate::CalendarReading),
        },
        Record {
            name: "calendar.add",
            boundary: "ts_calendar_add",
            title: "A date moved by years, months and days, with its weekday",
            reads: Some(crate::AddRequest::DESCRIPTION),
            run: |context, json| {
                let asked = crate::AddRequest::from_json(json)?;
                let calendars = context.calendar();
                let date = calendars.add(&asked.date, asked.span, asked.overflow)?;
                let weekday = calendars.weekday_of(&date)?;
                Answered::plain(&crate::CalendarReading { date, weekday })
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::time_request::AddAsked => crate::CalendarReading),
        },
        Record {
            name: "calendar.between",
            boundary: "ts_calendar_between",
            title: "The years, months and days between two dates, counted as an age",
            reads: Some(crate::BetweenRequest::DESCRIPTION),
            run: |context, json| {
                let asked = crate::BetweenRequest::from_json(json)?;
                Answered::plain(&context.calendar().between(
                    &asked.from,
                    &asked.to,
                    asked.overflow,
                )?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(crate::time_request::BetweenAsked => crate::DateSpan),
        },
    ]
}

/// The settings records: why each knob has its value, and where two
/// contexts' settings part (`03-design/settings-and-profiles.md` §3.5).
fn settings_records() -> [Record; 2] {
    [
        Record {
            name: "settings.explain",
            boundary: "ts_context_explain_settings",
            title: "Why each settings knob has its value: the layer that set it, its source and its effect",
            reads: None,
            run: |context, json| {
                let asked = teistro_core::settings::SettingsQuery::from_json(json)?;
                Answered::plain(&context.explain_settings(&asked)?)
            },
            compares: None,
            brief: Brief::Whole,
            schemas: schemas!(teistro_core::settings::SettingsQuery => teistro_core::settings::SettingsExplained),
        },
        Record {
            name: "settings.diff",
            boundary: "ts_context_diff_settings",
            title: "The settings knobs on which two contexts differ, and what each moves",
            reads: None,
            run: |context, json| settings_diff(context, context, json),
            compares: Some(settings_diff),
            brief: Brief::Whole,
            schemas: schemas!(teistro_core::settings::SettingsDiffQuery => teistro_core::settings::SettingsDiff),
        },
    ]
}

/// `settings.diff`: the knobs on which `context`'s settings and
/// `other`'s part.
fn settings_diff(context: &Context, other: &Context, json: &str) -> Result<Answered, Error> {
    let asked = teistro_core::settings::SettingsDiffQuery::from_json(json)?.query();
    Answered::plain(&context.diff_settings(other, &asked)?)
}

/// The record entry point called `name`, if this build carries it.
///
/// ```
/// let convert = teistro::records::record("calendar.convert").expect("every build carries it");
/// assert_eq!(convert.name, "calendar.convert");
/// assert!(teistro::records::record("calendar.unknown").is_none());
/// ```
#[must_use]
pub fn record(name: &str) -> Option<Record> {
    records().into_iter().find(|record| record.name == name)
}

/// `almanac.festival_calendar`: the feed's text, sealed with the festival
/// answer's provenance (`03-design/icalendar.md`).
fn festival_calendar(context: &Context, json: &str) -> Result<Answered, Error> {
    let asked = crate::FestivalCalendarRequest::from_json(json)?;
    Answered::sealed(context.almanac().festival_calendar_request(&asked)?)
}

/// What a tool answers for a digest, whose bytes a text answer cannot
/// hold as they are.
#[derive(serde::Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
struct DigestWritten {
    /// The format's major version.
    format: u32,
    /// How many days it holds.
    days: u32,
    /// Its length in bytes.
    size: usize,
    /// Its seal: the last 64 bytes, SHA-256 in hexadecimal.
    seal: String,
    /// The bytes, as standard Base64.
    base64: String,
}

/// `almanac.digest`: the bytes, for a tool, as text
/// (`03-design/digest-format.md` §6).
fn digest(context: &Context, json: &str) -> Result<Answered, Error> {
    let asked = crate::DigestRequest::from_json(json)?;
    let answer = context.almanac().digest(&asked)?;
    let seal = answer.value.len().saturating_sub(64);
    let written = DigestWritten {
        format: crate::DIGEST_FORMAT_MAJOR,
        days: asked.days,
        size: answer.value.len(),
        seal: String::from_utf8_lossy(answer.value.get(seal..).unwrap_or_default()).into_owned(),
        base64: base64(&answer.value),
    };
    Answered::sealed(Envelope {
        value: written,
        provenance: answer.provenance,
    })
}

/// Standard Base64 with padding (RFC 4648 §4).
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let at = |index: usize| u32::from(chunk.get(index).copied().unwrap_or(0));
        let triple = (at(0) << 16) | (at(1) << 8) | at(2);
        for position in 0..4_usize {
            let sextet = (triple >> (18 - 6 * position)) & 63;
            let letter = ALPHABET.get(sextet as usize).copied().unwrap_or(b'=');
            out.push(if position <= chunk.len() {
                char::from(letter)
            } else {
                '='
            });
        }
    }
    out
}

/// `almanac.days`: the range's days founded once, with their own hashes
/// and every section asked beside them, each sealed as the boundary seals
/// it ([`AlmanacAnswer::sections`](crate::AlmanacAnswer::sections)); the
/// days' provenance is the answer's.
fn days(context: &Context, json: &str) -> Result<Answered, Error> {
    let asked = crate::DaysRequest::from_json(json)?;
    let mut answer = asked.clock.asked_on(
        context.almanac(),
        (&asked.first, &asked.last),
        &asked.place,
        &asked.beside,
    )?;
    // Where a resolved place's height came from (SR-90).
    answer.days.provenance.applied_conventions.extend(
        asked
            .height
            .clone()
            .map(|height| crate::asked::height_as_read(height, context.settings())),
    );
    let value = written(&crate::days_request::DaysWritten {
        days: &answer.days.value,
        day_hashes: &answer.day_hashes,
        sections: answer.sections()?,
    })?;
    Ok(Answered {
        value,
        provenance: Some(answer.days.provenance),
        detail: Detail::Full,
        fields: None,
    })
}
