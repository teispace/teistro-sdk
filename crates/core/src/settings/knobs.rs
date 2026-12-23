//! The closed value sets of the knobs. Each is a small enum with a key
//! form (`SCREAMING_SNAKE_CASE`) that is what the canonical document,
//! the C boundary and every binding use.

macro_rules! knob {
    ($(#[$m:meta])* $name:ident {
        $(#[$fm:meta])* $first:ident = $first_key:literal
        $(, $(#[$vm:meta])* $variant:ident = $key:literal )* $(,)?
    }) => {
        $(#[$m])*
        ///
        #[doc = concat!("```\nuse teistro_core::settings::knobs::", stringify!($name), ";\n\nlet value: ", stringify!($name), " = \"", $first_key, "\".parse()?;\nassert_eq!(value, ", stringify!($name), "::", stringify!($first), ");\n// The key is the JSON form too.\nassert_eq!(serde_json::to_string(&value).unwrap(), r#\"\"", $first_key, "\"\"#);\n# Ok::<(), teistro_core::quantity::InvalidValue>(())\n```")]
        #[non_exhaustive]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
        #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
        pub enum $name {
            $(#[$fm])* #[serde(rename = $first_key)] $first,
            $( $(#[$vm])* #[serde(rename = $key)] $variant ),*
        }

        impl $name {
            /// Every value, in declaration order.
            ///
            #[doc = concat!("```\nuse teistro_core::settings::knobs::", stringify!($name), ";\n\nassert_eq!(", stringify!($name), "::ALL.first(), Some(&", stringify!($name), "::", stringify!($first), "));\n```")]
            pub const ALL: &'static [$name] = &[ $name::$first, $( $name::$variant ),* ];

            /// The key form.
            ///
            #[doc = concat!("```\nuse teistro_core::settings::knobs::", stringify!($name), ";\n\nassert_eq!(", stringify!($name), "::", stringify!($first), ".key(), \"", $first_key, "\");\n```")]
            #[must_use]
            pub const fn key(self) -> &'static str {
                match self { $name::$first => $first_key, $( $name::$variant => $key ),* }
            }

            /// The value with a key.
            ///
            #[doc = concat!("```\nuse teistro_core::settings::knobs::", stringify!($name), ";\n\nassert_eq!(", stringify!($name), "::from_key(\"", $first_key, "\"), Some(", stringify!($name), "::", stringify!($first), "));\n// The key form only, in its case.\nassert_eq!(", stringify!($name), "::from_key(\"not a key\"), None);\n```")]
            #[must_use]
            pub fn from_key(key: &str) -> Option<$name> {
                match key { $first_key => Some($name::$first), $( $key => Some($name::$variant), )* _ => None }
            }
        }

        impl crate::settings::KnobValue for $name {
            const SHAPE: crate::settings::KnobShape = crate::settings::KnobShape::Closed {
                name: stringify!($name),
                keys: &[ $first_key, $( $key ),* ],
            };
        }

        impl core::fmt::Display for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str(self.key())
            }
        }

        impl core::str::FromStr for $name {
            type Err = crate::quantity::InvalidValue;

            fn from_str(key: &str) -> Result<$name, crate::quantity::InvalidValue> {
                $name::from_key(key).ok_or_else(|| crate::quantity::InvalidValue {
                    quantity: stringify!($name),
                    value: key.to_string(),
                    accepted: concat!("one of ", $first_key, " ", $( $key, " " ),*),
                    field: None,
                })
            }
        }
    };
}

knob!(
    /// Tropical or sidereal longitudes.
    Zodiac { /// Tropical.
        Tropical = "TROPICAL", /// Sidereal, with the ayanamsha knob.
        Sidereal = "SIDEREAL" }
);
knob!(
    /// Whether the ayanamsha carries the nutation in longitude.
    AyanamshaBasis { /// The mean value.
        Mean = "MEAN", /// With nutation.
        True = "TRUE" }
);
knob!(
    /// Which lunar node.
    Node { /// The mean node.
        Mean = "MEAN", /// The true (osculating) node.
        True = "TRUE" }
);
knob!(
    /// Where positions are observed from.
    ///
    /// Only a topocentric centre reads the place for positions: under the
    /// geocentric default a place does not move a single position. It
    /// still serves the houses and the lagna, which are the place's
    /// under either centre.
    ///
    /// The Sun's and the solar system's centres serve a position alone: a
    /// sign, a nakshatra and a panchanga limb are read from the Earth, and
    /// a lagna or a house from a place on it, so a reader of those refuses
    /// them (`03-design/frame-knobs.md` §3.2, C2436).
    Centre { /// The Earth's centre; the place serves the houses and the
        /// lagna, never the positions.
        Geocentric = "GEOCENTRIC", /// The place of birth, for the positions as
        /// well as the houses and the lagna.
        Topocentric = "TOPOCENTRIC", /// The Sun's centre: the Earth becomes a
        /// body, and no lagna or house is defined.
        Heliocentric = "HELIOCENTRIC", /// The solar system's barycentre.
        Barycentric = "BARYCENTRIC" }
);
knob!(
    /// Which corrections a position carries: the five combinations a
    /// reduction uses, not three switches, since none applies aberration
    /// without light time (`03-design/frame-knobs.md` §3.1, C2436).
    Positions { /// Light time, aberration and deflection applied.
        Apparent = "APPARENT", /// Geometric positions.
        True = "TRUE", /// Light time alone: the astrometric place.
        Astrometric = "ASTROMETRIC", /// Light time and aberration, without the
        /// Sun's light deflection.
        NoDeflection = "NO_DEFLECTION", /// Light time and deflection, without
        /// aberration.
        NoAberration = "NO_ABERRATION" }
);
knob!(
    /// Which equinox a position is referred to. Signs, nakshatras and the
    /// panchanga are defined on the equinox of date, so they refuse
    /// `J2000` (`03-design/frame-knobs.md` §3.2).
    Equinox { /// The true equinox of date: nutation applied.
        TrueOfDate = "TRUE_OF_DATE", /// The mean equinox of date: no nutation.
        MeanOfDate = "MEAN_OF_DATE", /// The fixed equinox of J2000.0.
        J2000 = "J2000" }
);
knob!(
    /// True or mean planets: a mean planet is its mean longitude on the
    /// mean equinox of date, with no equation of centre, for the texts
    /// that read madhyama grahas (`03-design/frame-knobs.md` §4, C2434);
    /// under a classical siddhanta, the text's own madhyama.
    Planets { /// The true places the ephemeris gives.
        True = "TRUE", /// The mean longitudes (IERS 2003, Simon et al. 1994);
        /// Mercury and Venus take the mean Sun (C2435).
        Mean = "MEAN" }
);
knob!(
    /// Ecliptic or equatorial coordinates. Signs, nakshatras and the
    /// panchanga are ecliptic longitudes, so they refuse `EQUATORIAL`.
    Coordinates { /// Longitude and latitude on the ecliptic.
        Ecliptic = "ECLIPTIC", /// Right ascension and declination.
        Equatorial = "EQUATORIAL" }
);
knob!(
    /// Which nakshatra scheme.
    NakshatraScheme { /// Twenty-seven equal spans.
        TwentySeven = "TWENTY_SEVEN", /// Twenty-eight with Abhijit.
        TwentyEight = "TWENTY_EIGHT" }
);
knob!(
    /// What to do where a house system has no solution.
    PolarPolicy { /// Refuse the chart.
        Error = "ERROR", /// Whole-sign houses.
        FallbackWholeSign = "FALLBACK_WHOLE_SIGN", /// Porphyry houses.
        FallbackPorphyry = "FALLBACK_PORPHYRY", /// The nearest defined latitude.
        Clamp = "CLAMP" }
);
knob!(
    /// Which moment sunrise is.
    Sunrise { /// The centre of the disc on the geometric horizon.
        CentreNoRefraction = "CENTRE_NO_REFRACTION", /// The upper limb with refraction.
        UpperLimbRefraction = "UPPER_LIMB_REFRACTION", /// The lower limb with refraction.
        LowerLimbRefraction = "LOWER_LIMB_REFRACTION", /// The centre of the disc
        /// with standard refraction: the Indian almanacs' disc middle,
        /// and Nepal's daily print (`03-design/nepal-day-measured.md`, C39).
        CentreRefraction = "CENTRE_REFRACTION", /// The upper limb on the geometric
        /// horizon, without refraction.
        UpperLimbNoRefraction = "UPPER_LIMB_NO_REFRACTION", /// The lower limb on the
        /// geometric horizon, without refraction.
        LowerLimbNoRefraction = "LOWER_LIMB_NO_REFRACTION" }
);
knob!(
    /// When the day begins.
    DayBoundary { /// Civil midnight.
        Midnight = "MIDNIGHT", /// Sunrise at the place.
        Sunrise = "SUNRISE", /// Sunset at the place.
        Sunset = "SUNSET", /// Local apparent noon.
        Noon = "NOON" }
);
knob!(
    /// What a day without a sunrise is.
    PolarDayPolicy { /// An undefined state.
        Undefined = "UNDEFINED", /// A day of each date's own, its sunrise carried between the season's nearest real ones (C1900).
        NearestEvent = "NEAREST_EVENT", /// Civil midnight.
        CivilMidnight = "CIVIL_MIDNIGHT" }
);
knob!(
    /// How ghatis are counted.
    GhatiReckoning { /// Twenty-four minutes each.
        Civil = "CIVIL", /// Thirty over the actual day and night.
        Proportional = "PROPORTIONAL" }
);
knob!(
    /// How a rashi dasha finds the stronger lord of Scorpio and Aquarius (crux
    /// C51).
    DualLord { /// BPHS ch. 46 vv. 158 to 166: a lord standing in the sign counts to the
        /// other; else the lord in the stronger sign, a sign with an exalted
        /// graha, then more grahas, then a dual over a fixed over a movable
        /// sign, and on a tie the lord the greater count reaches.
        Bphs = "BPHS", /// The recording engine: the lord in a kendra from the sign when only one
        /// is, else Ketu or Rahu.
        Kendra = "KENDRA" }
);
knob!(
    /// Where the rashi dashas BPHS starts from the stronger of several signs
    /// begin: Mandooka, Shoola and Trikona (crux C53).
    RashiStart { /// BPHS ch. 46 vv. 179 to 184: Mandooka from the stronger of the lagna and
        /// the seventh, Shoola of the second and the eighth, Trikona the
        /// strongest of the trines, by vv. 158 to 166's strength; and v.
        /// 174, the Yogardha from the stronger of the lagna and the seventh.
        Stronger = "STRONGER", /// The recording engine: each from the lagna.
        Lagna = "LAGNA" }
);
knob!(
    /// Where releasing from Daimon begins when Daimon falls in Fortune's
    /// sign, as it does at a new or a full moon (*Anthologies* IV.4; crux
    /// C223).
    ReleasingSharedSign { /// Valens: the body is read from the shared sign and activity "from the
        /// sign immediately following", so Daimon's releasing begins there.
        Next = "NEXT", /// Daimon's own sign, shared or not: the count as the lot falls.
        Same = "SAME" }
);
knob!(
    /// Where the Dragon's Head and Tail take their years in the firdaria of
    /// a night birth (crux C225).
    FirdariaNodes { /// After the seven, by day and by night: al-Biruni's table (§438) and
        /// Abu Ma'shar's "after the years of Mercury" by night.
        End = "END", /// After Mars in both sects, as Bonatti gives it after al-Qabisi.
        AfterMars = "AFTER_MARS" }
);
knob!(
    /// How the decennials divide a period below the second level (crux
    /// C228).
    DecennialDivision { /// In proportion to the minor years at every level, as Valens's tables
        /// of the third stage give it (*Anthologies* VI.6).
        Proportional = "PROPORTIONAL", /// In equal cycles of 129 days at the third level and the minor years
        /// as days below them, as his worked nativity counts (VI.5).
        Cycles = "CYCLES" }
);
knob!(
    /// How a graha dasha whose lords and years come from the chart divides
    /// a period among its sub-periods, which BPHS ch. 46 v. 178 leaves
    /// unstated for the Karaka dasha (crux C737).
    GrahaDivision { /// In proportion to each karaka's own years against their total, from
        /// the period's own lord in the karakas' order: ch. 51 vv. 1 and 2,
        /// the antardashas of every dasha whose years add to a total.
        Proportional = "PROPORTIONAL", /// In equal parts, from the period's own lord in the karakas' order:
        /// ch. 51 vv. 3 and 4's equal ninths, one part a karaka.
        Equal = "EQUAL" }
);
knob!(
    /// What makes a graha the strongest where a dasha begins from "the
    /// strongest" and names no measure, as the Tara dasha does (BPHS ch. 46
    /// v. 208, crux C735).
    StrongestGraha { /// The most shadbala, its six strengths together in virupas (ch. 27).
        ShadbalaTotal = "SHADBALA_TOTAL", /// The most shadbala against the rupas the graha must reach to be
        /// strong (ch. 27 vv. 32 and 33, as `required_rupas` gives them),
        /// the reading that weighs a graha by its own measure.
        ShadbalaRatio = "SHADBALA_RATIO" }
);
knob!(
    /// Which of several bodies in one place takes the share in an ayurdaya
    /// dasha's antardashas, where BPHS ch. 51 v. 14 says "of many, one, the
    /// strong graha" (crux C741).
    AntardashaPlace { /// One for each share the verse names: with the lord, in a trikona, in
        /// the fourth or the eighth, and in the seventh. The verse gives
        /// the share by its place's name, so the two trikonas are one
        /// place, and the fourth and the eighth another.
        Share = "SHARE", /// One for each house, so a body in the fifth and one in the ninth
        /// both take a third.
        House = "HOUSE" }
);
knob!(
    /// How the Naisargika dasha divides a period among its sub-periods,
    /// which ch. 43 vv. 16 and 17 leave unstated (crux C743).
    NaisargikaDivision { /// Ch. 51 vv. 13 to 16's shares, which v. 13 gives "the three pinda
        /// dashas" of ch. 46 v. 201, the natural one among them: the lord a
        /// full share, a graha with it a half, in a trikona a third, in the
        /// fourth or eighth a quarter, in the seventh a seventh, read as
        /// `ayurdaya_place` says.
        Shares = "SHARES", /// In proportion to each lord's natural years against 120, from the
        /// period's own lord: ch. 51 vv. 1 and 2.
        Proportional = "PROPORTIONAL", /// In equal sevenths from the period's own lord: ch. 51 vv. 3 and 4.
        Equal = "EQUAL" }
);
knob!(
    /// Which span's years an ayurdaya dasha runs (BPHS ch. 46 v. 201): the
    /// one the chart names, or one chosen (crux C742).
    AyurdayaSpan { /// The span of the strongest of the lagna, the Sun and the Moon: Amsayu,
        /// Pindayu or Nisargayu (ch. 43 vv. 30 to 32), so the Amshi, Paindi
        /// or Naisargi dasha as v. 201 names them.
        Strongest = "STRONGEST", /// Pindayu's, the Paindi dasha.
        Pindayu = "PINDAYU", /// Amsayu's, the Amshi dasha.
        Amsayu = "AMSAYU", /// Nisargayu's, the Naisargi dasha.
        Nisargayu = "NISARGAYU" }
);
knob!(
    /// Whose readings of the reductions give the ayurdaya dashas' years
    /// (BPHS ch. 46 v. 201), as the longevity spans read them (crux C742).
    AyurdayaReadings { /// BPHS's own, the dashas' source.
        Bphs = "BPHS", /// *Jataka Parijata* ch. 5's: Mars keeps his years in an enemy's
        /// sign, enmity is compound, and a rising malefic takes from every
        /// giver.
        JatakaParijata = "JATAKA_PARIJATA" }
);
knob!(
    /// Which friendly signs make a dasha favourable, BPHS ch. 47 vv. 5 and 6
    /// naming a "Shant" sign against an "inimical" one (crux C79).
    ShantaSign { /// A friend's or a great friend's sign, the friendly signs set against
        /// the inimical ones, which are an enemy's and a great enemy's.
        Friendly = "FRIENDLY", /// A friend's sign alone, as ch. 45 v. 9 names Shanta (a great friend's
        /// is Pramudita).
        Friend = "FRIEND" }
);
knob!(
    /// Which count of the ghatis of birth the Sayanadi avasthas add (crux C78).
    SayanadiGhatis { /// The whole ghatis elapsed since the chart's sunrise.
        Elapsed = "ELAPSED", /// The ghati running at birth: one more than those elapsed, unless birth
        /// falls exactly on a ghati's start.
        Running = "RUNNING" }
);
knob!(
    /// The numbers Rahu and Ketu multiply by in the Sayanadi avasthas, which
    /// BPHS ch. 45 v. 30 gives only for the Sun to Saturn (crux C78).
    SayanadiNodes { /// Rahu 8 and Ketu 9, the nine grahas' order of BPHS ch. 3 carried on.
        NineGrahaOrder = "NINE_GRAHA_ORDER", /// Both 8, as v. 37 pairs "Rahu (Ketu)" for the sub-state's additive.
        SharedWithRahu = "SHARED_WITH_RAHU" }
);
knob!(
    /// Which degrees of a sign are pushkara bhagas (crux C767).
    ///
    /// *Vidyamadhaviyam* ch. 1 v. 18 gives one degree per triplicity, for
    /// whatever stands in the sign; *Jataka Parijata* ch. 1 v. 58 gives the
    /// Moon a row of her own that agrees with it in four signs of twelve.
    PushkaraBhaga { /// *Vidyamadhaviyam* ch. 1 v. 18: the 21st degree of the fiery signs,
        /// the 14th of the earthy, the 24th of the airy and the 7th of the
        /// watery, for every graha.
        Vidyamadhaviya = "VIDYAMADHAVIYA", /// *Jataka Parijata* ch. 1 v. 58: the Moon's row, 21, 14, 18, 8, 19, 9,
        /// 24, 11, 23, 14, 19 and 9 from Aries, and no row for any other graha.
        JatakaParijata = "JATAKA_PARIJATA" }
);
knob!(
    /// Where Saturn's marana karaka sthana is: *Jataka Parijata* ch. 17
    /// v. 34's *janmagata*, which the verse's list of houses makes the
    /// lagna and its translator renders "the natal star" (crux C768).
    MaranaSaturn { /// The first house: Saturn in the lagna's sign.
        First = "FIRST", /// The natal star: Saturn in the Moon's nakshatra.
        BirthStar = "BIRTH_STAR" }
);
knob!(
    /// Where Venus's marana karaka sthana is: *Jataka Parijata* ch. 17
    /// v. 35's *śatrurāśiga*, the sixth sign by the verse's own *navamarāśiga*
    /// beside it, or an enemy's sign as its translator renders it (crux C768).
    MaranaVenus { /// The sixth house from the lagna, as Phaladeepika ch. 26 v. 34 also
        /// puts Venus.
        Sixth = "SIXTH", /// A sign whose lord is Venus's natural enemy.
        EnemySign = "ENEMY_SIGN" }
);
knob!(
    /// Which window a daily panchanga finds the Moon's rise and set in.
    ///
    /// Every other field of an almanac day is bounded by sunrise; the
    /// recording engine's moonrise and moonset are the first at or after
    /// local civil midnight, so a quarter of them fall outside the day
    /// its own limbs occupy (entry 18 of the deliberate-difference
    /// registry). The SDK uses the day's own window and offers the other
    /// reading rather than hiding it.
    MoonEvents { /// The rises and sets inside the panchanga day.
        Window = "WINDOW", /// The first rise and the first set at or after local civil midnight.
        CivilDay = "CIVIL_DAY" }
);
knob!(
    /// Where panchaka begins (crux C158).
    ///
    /// Raman's *Muhurtha* (ch. IV, p. 26) begins it "from the third
    /// quarter of Dhanishta", which is the Moon entering Aquarius; the
    /// recording engine begins it with Dhanishtha itself. The two part
    /// only while the Moon crosses Dhanishtha's first half, about eleven
    /// hours a month, and the corpus records no day with it there.
    PanchakaStart { /// Dhanishtha's third quarter: the Moon in Aquarius or Pisces.
        Aquarius = "AQUARIUS", /// The whole of Dhanishtha, the recording engine's.
        Dhanishtha = "DHANISHTHA" }
);
knob!(
    /// Which table places each nakshatra's varjyam, its four ghatis of
    /// poison (*vishaghati*, *tyajya kala*; crux C165).
    ///
    /// Each table gives the ghati, of a star sixty ghatis long, that its
    /// four begin after, and the window is scaled to the star's own span.
    /// Muhurta Chintamani (Vivaha Prakarana vv. 49 to 51) and Raman's
    /// *Muhurtha* (ch. II, p. 15) differ in five stars: Bharani 24 against
    /// 4, Uttara Phalguni 18 against 1, Mula 56 against 20, Purva Ashadha
    /// 24 against 20 and Uttara Bhadrapada 24 against 30.
    Varjyam { /// Muhurta Chintamani's, which Kashyapa's verse and Ojha's
        /// commentary on Phaladeepika repeat.
        MuhurtaChintamani = "MUHURTA_CHINTAMANI", /// Raman's, as printed.
        Raman = "RAMAN", /// None: the day carries no varjyam.
        None = "NONE" }
);
knob!(
    /// Which reading places each nakshatra's amrita kalam, the four
    /// auspicious ghatis beside its varjyam (`03-design/amrit-kalam-and-lagnas.md`,
    /// crux C677).
    ///
    /// Each start is a ghati of a star sixty ghatis long, and the window is
    /// scaled to the star's own span, as the varjyam is (C679).
    AmritKalam { /// The table printed in Raman's translation of the *Praśna Mārga* (ch. 2 v. 21), which the published panchangas print: Drik Panchang's every window over a week at Delhi, to the minute.
        Raman = "RAMAN", /// The *Praśna Mārga* commentary's own reading, from its page: the four ghatis right after the varjyam, on whichever table `panchanga.varjyam` names (C678); none in a star whose varjyam ends it.
        PrasnaMarga = "PRASNA_MARGA", /// None: the day carries no amrita kalam.
        None = "NONE" }
);
knob!(
    /// Which muhurtas of each weekday are censured, the durmuhurtas
    /// (`03-design/panchanga-day.md` §21, crux C398).
    ///
    /// Muhurta Chintamani (*Vivaha Prakarana* v. 52) names them by their
    /// presiding deities over the two lists of vv. 50–51, so one name can
    /// fall in the night; Raman's *Muhurtha* (ch. V, p. 32) numbers them
    /// over a daylight list of his own, which has no Abhijit.
    DurmuhurtaTable { /// Muhurta Chintamani's: Sunday the 14th; Monday the 9th and 12th; Tuesday the 4th and the night's 7th; Wednesday the 8th; Thursday the 6th and 12th; Friday the 4th and 9th; Saturday the 1st and 2nd.
        MuhurtaChintamani = "MUHURTA_CHINTAMANI", /// Raman's as printed: Sunday the 14th; Monday the 8th and 12th; Tuesday the 4th and 11th; Wednesday the 8th (Abhijit); Thursday the 12th and 13th; Friday the 4th and 8th; Saturday the 1st and 2nd, all of the daylight.
        Raman = "RAMAN" }
);
knob!(
    /// How long godhuli lasts about sunset (`03-design/panchanga-day.md`
    /// §21.7, crux C401).
    ///
    /// *Muhurta Ganapati* (*Vivaha*, v. 253) gives both spans about the
    /// Sun's half setting: its own, and one it reports of others.
    GodhuliSpan { /// Half a ghati before and half a ghati after, 24 minutes in all: *Muhurta Ganapati*'s own.
        HalfGhati = "HALF_GHATI", /// Two ghatis after, 48 minutes: what *Muhurta Ganapati* says some hold.
        TwoGhatis = "TWO_GHATIS", /// No godhuli.
        None = "NONE" }
);
knob!(
    /// What the panchaka a day holds is named, a printed convention
    /// with no text behind it (`03-design/printed-conventions.md`, crux
    /// C821).
    ///
    /// Almanacs name a panchaka by the vara its first instant falls in:
    /// Sunday Roga, Monday Raja, Tuesday Agni, Friday Chora, Saturday
    /// Mrityu, and Wednesday and Thursday none. No text read gives the
    /// list; Muhurta Chintamani's weekday table (Vivaha-prakarana v. 72)
    /// is the bana's, a different reading.
    PanchakaName { /// By the vara the panchaka begins on, as the almanacs print it.
        Weekday = "WEEKDAY", /// No name: the day's panchaka spans alone.
        None = "NONE" }
);
knob!(
    /// Where Shiva dwells on each tithi, the Shiva vasa an almanac prints
    /// before a rudri: a printed convention with no text behind it
    /// (`03-design/printed-conventions.md`, crux C750).
    ///
    /// The Surya Panchanga (VS 2082, p. 60) prints it for every tithi and
    /// names the *Meru Tantra*; the 1908 edition of that tantra does not
    /// show it, so the SDK flags it as a convention in every answer that
    /// carries it.
    ShivaVasaReading { /// The tithi t, 1 to 30 from Shukla Pratipada, as (2t + 5) mod 7, as the almanacs print it.
        Printed = "PRINTED", /// No Shiva vasa.
        None = "NONE" }
);
knob!(
    /// How many ghatis around each sankranti are its punya kala, the
    /// window for the bath and the gifts (`03-design/panchanga-day.md`
    /// §21.5, crux C752).
    ///
    /// The *Dharmasindhu* (pp. 2–3) and the *Nirnayasindhu* (pp. 3–4)
    /// give one table and differ only at the two equinoxes and Makara: the
    /// sixteen ghatis before Vrisha, Simha, Vrischika and Kumbha, the
    /// sixteen after Mithuna, Kanya, Dhanu and Mina, and the thirty before
    /// Karka are common to both.
    PunyaKalaTable { /// The *Dharmasindhu*'s: fifteen ghatis either side of Mesha and Tula, and the forty after Makara.
        Dharmasindhu = "DHARMASINDHU", /// The *Nirnayasindhu*'s, which it gives as Hemadri's: ten ghatis either side of Mesha and Tula, and the forty after Makara.
        Hemadri = "HEMADRI", /// Madhava's, as the *Nirnayasindhu* reports it: Hemadri's but for the twenty after Makara.
        Madhava = "MADHAVA" }
);
knob!(
    /// Which season a day falls in (crux C178).
    ///
    /// The Surya Siddhanta (XIV.10) counts the six seasons from the Sun's
    /// entry into Capricorn, two signs each, and Nepal's daily panchanga
    /// changes its season on the solar months that reading gives
    /// (`03-design/ritu-measured.md`). Many Indian almanacs name the
    /// season of the lunar month instead, and some the tropical Sun's.
    RituReckoning { /// Two sidereal solar months each from Makara sankranti: the season of the solar month the day belongs to, its first day placed by `panchanga.solar_month_start`.
        Solar = "SOLAR", /// The season of the day's lunar month, an adhika month taking its name's.
        Lunar = "LUNAR", /// Two tropical signs each from the winter solstice: the season of the sign the tropical Sun holds as the day opens.
        Tropical = "TROPICAL" }
);
knob!(
    /// How much the Earth's shadow is enlarged beyond the geometric cone
    /// at the Moon's distance, which sets a lunar eclipse's magnitudes and
    /// contacts (`03-design/eclipses.md` §4.2).
    ///
    /// The atmosphere widens the shadow. Danjon's rule adds 1% of the
    /// Moon's parallax to both radii, which NASA's canon and the French
    /// almanac use and which `eclipses-measured.md` finds the canon's;
    /// Chauvenet's enlarges both by 1/50, the Astronomical Almanac's until
    /// 2015.
    EclipseShadow { /// Both radii grown by 1% of the Moon's horizontal parallax (Danjon, 1951).
        Danjon = "DANJON", /// Both radii multiplied by 1.02 (Chauvenet, 1891).
        Chauvenet = "CHAUVENET" }
);
knob!(
    /// How far before an eclipse its vedha opens, the almanacs' *sutak*
    /// (`03-design/muhurta.md` §4.1.1, crux C192).
    ///
    /// *Dharmasindhu* (p. 28) counts it in praharas, the quarters of the
    /// day and of the night, back from the one holding the eclipse's first
    /// seen moment: four before a solar eclipse, three before a lunar one,
    /// and four before a Moon that rises eclipsed. It gives a second view
    /// as some authorities': four for a lunar eclipse the umbra covers
    /// whole. Nepal's committee counts fixed three-hour praharas back from
    /// the first moment seen, whatever the length of the day: twelve hours
    /// before a solar eclipse and nine before a lunar one, a Moon rising
    /// eclipsed included.
    EclipseVedha { /// Four praharas solar, three lunar, four for a Moon rising eclipsed.
        Dharmasindhu = "DHARMASINDHU", /// As `DHARMASINDHU`, and four for a total lunar eclipse too.
        FullLunarFour = "FULL_LUNAR_FOUR", /// Twelve hours before the first moment seen of a solar eclipse, nine of a lunar one (Nepal's committee).
        FixedHours = "FIXED_HOURS" }
);
knob!(
    /// Which civil day a sidereal solar month begins on (crux C186).
    ///
    /// A sankranti falls at an instant and a month begins on a day, and
    /// each regional solar calendar places it by its own rule (Sewell and
    /// Dikshit, *The Indian Calendar*, 1896, §28). Nepal's official
    /// calendar places the Surya Siddhanta's sankrantis by the
    /// Dharmasindhu's punya-kala, and its daily panchanga changes season on
    /// that calendar's months (`03-design/ritu-measured.md`).
    SolarMonthStart { /// The civil day, except that a Karka sankranti before dawn belongs to the day before and a Makara sankranti after sunset to the day after (the Dharmasindhu's; Nepal's).
        Punyakala = "PUNYAKALA", /// The civil day the sankranti falls in.
        SankrantiDay = "SANKRANTI_DAY", /// The civil day after it (Bengal's).
        FollowingDay = "FOLLOWING_DAY", /// The day from whose sunrise to the next the sankranti falls, the almanac day (Odisha's).
        SunriseToSunrise = "SUNRISE_TO_SUNRISE", /// The sankranti's day when it falls before sunset, the next day after (Tamil Nadu's).
        BeforeSunset = "BEFORE_SUNSET", /// The sankranti's day when it falls before three fifths of the daylight, the next day after (Malabar's).
        BeforeAparahna = "BEFORE_APARAHNA", /// The month the shipped Bikram Sambat calendar gives the day: the official table where it is published, the Surya Siddhanta under punya-kala beyond it (Nepal's).
        BikramSambat = "BIKRAM_SAMBAT" }
);
knob!(
    /// How the planetary hours (horas) are counted.
    HoraReckoning { /// Twelve over the daylight and twelve over the night.
        Proportional = "PROPORTIONAL", /// Twenty-four of sixty minutes from sunrise.
        Equal = "EQUAL" }
);
knob!(
    /// A civil time inside a daylight-saving gap.
    DstGap { /// Refuse.
        Error = "ERROR", /// Add the gap.
        ShiftForward = "SHIFT_FORWARD" }
);
knob!(
    /// A civil time repeated by a daylight-saving overlap.
    DstOverlap { /// The earlier offset.
        Earlier = "EARLIER", /// The later offset.
        Later = "LATER", /// Refuse.
        Error = "ERROR" }
);
knob!(
    /// A birth without a time.
    UnknownTime { /// Refuse.
        Refuse = "REFUSE", /// Noon.
        Noon = "NOON", /// Sunrise at the place.
        Sunrise = "SUNRISE", /// Midnight.
        Midnight = "MIDNIGHT" }
);
knob!(
    /// Which Delta T.
    DeltaT { /// The measured table, then the model.
        TableThenModel = "TABLE_THEN_MODEL", /// Espenak and Meeus 2006.
        EspenakMeeus2006 = "ESPENAK_MEEUS_2006", /// Stephenson, Morrison and Hohenkerk 2016.
        StephensonMorrisonHohenkerk2016 = "STEPHENSON_MORRISON_HOHENKERK_2016", /// The provider's own.
        Provider = "PROVIDER" }
);
knob!(
    /// Which precession carries a position or an ayanamsha from one epoch
    /// to another: the equinox step of the completion and every
    /// epoch-defined ayanamsha (`03-design/ephemeris-port-and-adapters.md`
    /// §12). Asked of an engine with every position, so it answers under
    /// it or refuses.
    Precession { /// Vondrák, Capitaine and Wallace (2011), *A&A* 534, A22:
        /// valid over two hundred millennia either side of J2000.0, which
        /// the ayanamsha catalogue's first-millennium epochs need; the
        /// default.
        Vondrak2011 = "VONDRAK_2011", /// IAU 2006 (Capitaine, Wallace and
        /// Chapront 2003, *A&A* 412, 567): the short-term model.
        Iau2006 = "IAU_2006", /// IAU 1976 (Lieske et al. 1977, *A&A* 58, 1):
        /// for ayanamsha constants fitted with it.
        Iau1976 = "IAU_1976", /// Newcomb's, in Kinoshita's (1975) form.
        Newcomb = "NEWCOMB" }
);
knob!(
    /// Which nutation series an apparent position, the true obliquity and
    /// the true ayanamsha take.
    Nutation { /// IAU 2000B (McCarthy and Luzum 2003, *Celest. Mech.* 85, 37):
        /// within a milliarcsecond of 2000A over 1995 to 2050; the default,
        /// and the series the SDK's own completion computes.
        Iau2000B = "IAU_2000B", /// IAU 2000A (Mathews, Herring and Buffett
        /// 2002, *J. Geophys. Res.* 107): the full series, for
        /// milliarcsecond work; an engine's.
        Iau2000A = "IAU_2000A", /// IAU 1980 (Wahr 1981; Seidelmann 1982):
        /// for reproducing ephemerides computed before 2003; an engine's.
        Iau1980 = "IAU_1980" }
);
knob!(
    /// The frame bias between the ICRS and the mean equator and equinox of
    /// J2000.0 an engine applies before precessing.
    FrameBias { /// IAU 2006 (IERS Conventions 2010, §5.4.4): the default.
        Iau2006 = "IAU_2006", /// IAU 2000 (IERS Conventions 2003, §5.4).
        Iau2000 = "IAU_2000", /// None: the dynamical J2000 frame taken as
        /// the ICRS, as ephemerides before 2000 did.
        None = "NONE" }
);
knob!(
    /// Which sidereal time turns the Earth: the meridian a house, the lagna
    /// and a rise or set are read against.
    SiderealTime { /// The IAU 2006 mean sidereal time plus the equation of
        /// the equinoxes, the equinox-based expression of IERS Conventions
        /// 2010 (§5.5.7, eq. 5.32): the default, and the SDK's own.
        Iers2010 = "IERS_2010", /// The IAU 2006 sidereal time of Capitaine,
        /// Guinot and McCarthy (2000), *A&A* 355, 398; an engine's.
        Iau2006 = "IAU_2006", /// The IAU 1982 sidereal time (Aoki et al.
        /// 1982, *A&A* 105, 359), with the IAU 1976 precession; an engine's.
        Iau1976 = "IAU_1976", /// IERS 2010 near the present and a long-term
        /// expression consistent with Vondrák (2011) beyond it, the Swiss
        /// Ephemeris's default; an engine's.
        LongTerm = "LONG_TERM" }
);
knob!(
    /// Which formula refracts a horizon given an air
    /// (`03-design/horizon-atmosphere.md`): the almanac's standard
    /// refraction is a stated 34′ and takes none.
    RefractionFormula { /// Bennett (1982), *J. Navigation* 35, 255; Meeus,
        /// *Astronomical Algorithms*, eq. 16.4: `cot(h + 7.31 / (h + 4.4))`
        /// arcminutes at the apparent altitude, scaled by
        /// `(P / 1010) · (283 / (273 + T))`; the default.
        Bennett = "BENNETT", /// Saemundsson (1986), *Sky and Telescope*
        /// 72, 70; Meeus eq. 16.4: `1.02 cot(h + 10.3 / (h + 5.11))` at the
        /// true altitude, scaled alike.
        Saemundsson = "SAEMUNDSSON", /// Sinclair (1982), through the
        /// layered atmosphere and its lapse rate, as the Swiss Ephemeris's
        /// `swe_refrac_extended` reckons it; an engine's.
        Sinclair = "SINCLAIR" }
);
knob!(
    /// Which latitude a rising body has: its own, or none, the "Hindu
    /// rising" that times the rising of the point of the ecliptic the body
    /// occupies.
    RisingLatitude { /// The body's own latitude: the default.
        Body = "BODY", /// The body's ecliptic latitude set to zero
        /// (the Swiss Ephemeris's `SE_BIT_GEOCTR_NO_ECL_LAT`).
        Zero = "ZERO" }
);
knob!(
    /// The dip of the horizon an observer above the ground sees: the
    /// visible horizon lies below the ideal one.
    Dip { /// No dip: the ideal horizon at every height; the default, and
        /// what every almanac reckons by.
        None = "NONE", /// The geometric dip, `−acos(R / (R + h))` with the WGS 84
        /// equatorial radius.
        Geometric = "GEOMETRIC", /// The dip seen through the air near the
        /// ground: the geometric dip scaled by Thom's (1973) refraction
        /// coefficient at the standard lapse rate, as the Swiss Ephemeris
        /// reckons it.
        Refracted = "REFRACTED" }
);
knob!(
    /// How a dasha's first period is balanced.
    Balance { /// By the elapsed fraction of the seed span.
        Spatial = "SPATIAL", /// By elapsed time.
        Temporal = "TEMPORAL" }
);
knob!(
    /// The length of a dasha year.
    YearLength { /// 365.25 days.
        Julian36525 = "JULIAN_365_25", /// 360 days.
        Savana360 = "SAVANA_360", /// The sidereal year.
        Sidereal = "SIDEREAL", /// The tropical year.
        Tropical = "TROPICAL", /// Twelve lunar months.
        Lunar = "LUNAR", /// 324 days.
        Nakshatra324 = "NAKSHATRA_324" }
);
impl YearLength {
    /// The days in one dasha year of this length.
    ///
    /// The astronomical lengths are the mean values at J2000 the
    /// *Astronomical Almanac* gives in its glossary: the sidereal year
    /// 365.256 363 days, the tropical year 365.242 190 days, and the synodic
    /// month 29.530 589 days, of which the lunar year is twelve. The others
    /// are the counts their names state: the Julian 365.25, the savana 360,
    /// and the nakshatra year of twelve 27-day months, 324.
    ///
    /// ```
    /// use teistro_core::settings::knobs::YearLength;
    ///
    /// assert_eq!(YearLength::Savana360.days(), 360.0);
    /// // Twelve synodic months.
    /// assert!((YearLength::Lunar.days() - 354.367_068).abs() < 1e-6);
    /// ```
    #[must_use]
    pub const fn days(self) -> f64 {
        match self {
            YearLength::Julian36525 => 365.25,
            YearLength::Savana360 => 360.0,
            YearLength::Sidereal => 365.256_363,
            YearLength::Tropical => 365.242_190,
            YearLength::Lunar => 12.0 * 29.530_589,
            YearLength::Nakshatra324 => 324.0,
        }
    }
}

knob!(
    /// How a dasha's birth period is divided among its sub-periods.
    BirthPeriod { /// Each sub-period its share of the balance the birth period runs for,
        /// which the recording engine does on every recorded answer.
        Compressed = "COMPRESSED", /// Each sub-period its share of the whole period, which began
        /// before birth; those already over are dropped and the one running
        /// is cut at birth.
        Elapsed = "ELAPSED" }
);
knob!(
    /// What a dasha answers past the end of its cycle.
    AfterCycle { /// No period: the cycle has ended, as the recording engine answers.
        End = "END", /// The cycle begins again, from its first lord and in full.
        Repeat = "REPEAT" }
);
knob!(
    /// Which pada table a nakshatra takes in the Kalachakra dasha (crux C54).
    KalachakraMembership { /// The lists the conformance corpus's recording engine carries,
        /// which differ from the triad rule at Ardra, Uttara Phalguni,
        /// Jyeshtha, Shatabhisha and Revati.
        Listed = "LISTED", /// By the nakshatra's place in its triad, as the published lists
        /// read have it: the middle of each triad takes its chakra's second
        /// table and the outer two the first.
        Triad = "TRIAD" }
);
knob!(
    /// How the Kalachakra balance at birth is taken (crux C55).
    KalachakraBalance { /// The unelapsed part of the pada, of the first sign's years, as the
        /// recording engine takes it.
        FirstSign = "FIRST_SIGN", /// The elapsed part of the pada, of the pada's whole span, the signs
        /// it covers skipped.
        WholePada = "WHOLE_PADA" }
);
knob!(
    /// What follows the ninth Kalachakra mahadasha (crux C56).
    KalachakraAfterNinth { /// The same nine signs reversed, as the recording engine runs them.
        Reverse = "REVERSE", /// The same nine in the same order.
        Repeat = "REPEAT" }
);
knob!(
    /// How Ashtottari's eight lords share the nakshatras (crux C5).
    AshtottariGrouping { /// Three each from Ardra over twenty-four, the three before it
        /// outside the cycle, as the recording engine runs it.
        ThreeEach = "THREE_EACH", /// Four and three alternately from Ardra over the twenty-eight with
        /// Abhijit, as BPHS ch. 46 vv. 17 to 20 count them.
        FourAndThree = "FOUR_AND_THREE" }
);
knob!(
    /// A seed outside a conditional dasha's cycle.
    SeedOverflow { /// Wrap to the start, flagged.
        WrapToStart = "WRAP_TO_START", /// Refuse.
        Reject = "REJECT" }
);
knob!(
    /// How many chara karakas (BPHS ch. 32 vv. 1 and 2; crux C2062).
    CharaKarakas { /// Seven, the Sun to Saturn (v. 1, and the Jaimini Sutras 1.1.13 to 18).
        Seven = "SEVEN", /// Eight, Rahu counted by how far he has still to go (v. 1's other
        /// count, v. 5).
        Eight = "EIGHT", /// Seven, and eight when two of the seven stand equally far into
        /// their signs (v. 2: अंशैः समौ ग्रहौ द्वौ चेद्राह्वन्तान् चिन्तयेत् तदा), so that no
        /// karaka is lost to the tie.
        EightOnATie = "EIGHT_ON_A_TIE" }
);
knob!(
    /// Which karaka each rank carries when seven are counted (crux C2061).
    SevenKarakaOrder { /// The Jaimini Sutras 1.1.13 to 18: the Amatya, Bhratri, Matri, Putra,
        /// Gnati and Dara karakas in turn, with no Pitrikaraka; the recording
        /// engine's seven, which every chart of its corpus reproduces.
        Jaimini = "JAIMINI", /// BPHS ch. 32 v. 16 (मातृकारकमेवाऽन्ये वदन्ति सुतकारकम्) and the
        /// Jaimini Sutras 1.1.19's "some": the Matrikaraka is the Putrakaraka
        /// too, so the verses' Pitrikaraka holds the fifth rank (vv. 13 to 15).
        MatriIsPutra = "MATRI_IS_PUTRA" }
);
knob!(
    /// Which karaka each rank carries when eight are counted (crux C101).
    EightKarakaOrder { /// BPHS ch. 32 vv. 13 to 17: the Amatyakaraka, Bhratri, Matri, Pitri,
        /// Putra, Gnati and Dara karakas in turn, the Darakaraka the least.
        Parashara = "PARASHARA", /// The Pitrikaraka after the Darakaraka, the least: the recording
        /// engine's naming, which every chart of its corpus reproduces.
        PitrikarakaLast = "PITRIKARAKA_LAST" }
);
knob!(
    /// Which rule finds the Brahma graha, the planet the Sthira dasa starts
    /// from (BPHS ch. 46 vv. 170 to 173; crux C128).
    BrahmaRule { /// The verses: the lords of the 6th, 8th and 12th from the stronger
        /// of the lagna and the 7th, in an odd sign behind it, the most degrees
        /// among them; none where no lord qualifies.
        Verses = "VERSES", /// The translator's note under them: the 8th lord in the 8th, else a
        /// planet in the 8th, else a planet in an odd sign within six signs of
        /// the lagna or the 7th.
        TranslatorsNote = "TRANSLATORS_NOTE" }
);
knob!(
    /// The nodes' vedha in transit (Phaladeepika ch. 26 v. 2, which makes
    /// them "like the Sun"; crux C136).
    NodeVedha { /// The Sun's vedha pairs, the comparison read whole; not the Sun's
        /// exemption of Saturn, which is father and son.
        LikeTheSun = "LIKE_THE_SUN", /// None: v. 2 compares only the good houses, so nothing obstructs a
        /// node's transit.
        None = "NONE" }
);
knob!(
    /// Whether the nodes obstruct another graha's transit from its vedha
    /// house (Phaladeepika ch. 26 vv. 3 to 8; cruxes C137 and C140).
    NodeObstruction { /// The seven, as any graha: the verses say "planets" and name their
        /// exceptions, which are not the nodes; but not each other, since
        /// they stand opposite and the Sun's vedha pairs, theirs under
        /// `LIKE_THE_SUN`, are opposite houses, so obstructing each other
        /// would leave v. 2's good houses for them never good (C140).
        NotEachOther = "NOT_EACH_OTHER", /// Every graha, each other too: the verses read literally, under
        /// which a node's transit under `LIKE_THE_SUN` is never good.
        EachOtherToo = "EACH_OTHER_TOO", /// Only the seven obstruct.
        None = "NONE" }
);
knob!(
    /// How many bindus in a graha's own Ashtakavarga make its transit good
    /// (Phaladeepika ch. 23 v. 11; crux C141).
    AshtakavargaGoodFrom { /// Five: the verse makes four a fear (भय).
        Five = "FIVE", /// Four: much modern practice reads four as middling or good.
        Four = "FOUR" }
);
knob!(
    /// Where a transit is seen from, beside the chart it is read against
    /// (crux C778): the gochar readings, Sade Sati and the hit list.
    TransitCentre { /// The chart's own `frame.centre`.
        AsChart = "AS_CHART", /// The Earth's centre, whatever the chart's: the recording
        /// engine's transits, cast geocentric under a topocentric birth.
        Geocentric = "GEOCENTRIC", /// The birthplace, whatever the chart's.
        Topocentric = "TOPOCENTRIC" }
);
knob!(
    /// Whether a graha's arudha moves as a bhava's does, when the count
    /// lands on the graha's own sign or the 7th from it (BPHS ch. 29 vv. 6
    /// and 7; crux C132).
    GrahaArudhaException { /// The verses: the count and no move, as the translator's note says.
        None = "NONE", /// The bhava arudhas' move, to the 10th from where the count
        /// landed, taken over for the grahas, which the verses do not state.
        AsBhavas = "AS_BHAVAS" }
);
knob!(
    /// The nodes' co-lordship of Aquarius and Scorpio.
    NodeCoLordship { /// None.
        None = "NONE", /// The stronger lord.
        StrongerLord = "STRONGER_LORD", /// Both.
        Both = "BOTH" }
);
knob!(
    /// The aspects of the nodes.
    NodeAspects { /// None beyond the seventh.
        None = "NONE", /// The fifth, seventh and ninth.
        FiveSevenNine = "FIVE_SEVEN_NINE", /// The third, seventh and eleventh.
        ThreeSevenEleven = "THREE_SEVEN_ELEVEN" }
);
knob!(
    /// How the Ashtakavarga's Ekadhipatya reduction treats a co-ruled sign
    /// beside an occupied one (crux C60).
    Ekadhipatya { /// BPHS ch. 68: an empty sign beside an occupied sign with the smaller
        /// number keeps the difference, and otherwise goes to zero.
        Bphs = "BPHS", /// The conformance corpus's recording engine: the empty sign always
        /// goes to zero.
        EmptyToZero = "EMPTY_TO_ZERO" }
);
knob!(
    /// How the Vimshopaka scores a graha in a varga (crux C63).
    Vimshopaka { /// BPHS ch. 7: 20 in exaltation or the own sign, else 18, 15, 10, 7
        /// or 5 by the compound relationship with the sign's lord in the rasi
        /// chart, times the varga's weight over 20.
        Bphs = "BPHS", /// The conformance corpus's recording engine: the Saptavargaja
        /// virupas over 45 by natural friendship, rounded to hundredths.
        SaptavargajaVirupas = "SAPTAVARGAJA_VIRUPAS" }
);
knob!(
    /// How the Shadbala's Saptavargaja scores a graha in each of its seven
    /// vargas (crux C64).
    Saptavargaja { /// B.V. Raman's reading of BPHS ch. 27: moolatrikona 45 (in the rasi
        /// chart by its degrees), the own sign 30, then 22.5, 15, 7.5, 3.75 or
        /// 1.875 by the compound relationship, its temporary half from the rasi
        /// chart; exaltation is Uchcha's.
        Compound = "COMPOUND", /// The conformance corpus's recording engine: exaltation 45,
        /// moolatrikona or the own sign 30, then 15, 7.5 or 3.75 by natural
        /// friendship alone, debilitation nothing.
        Natural = "NATURAL", /// BPHS ch. 27 vv. 2 to 4 as the Sanskrit reads: the moolatrikona
        /// 45 in each of the seven ("evam", v. 4), the own sign 30, then 20,
        /// 15, 10, 4 or 2 by the compound relationship (bhutabdhayah, khagni,
        /// nakhah, tithyah, dasha, yugah, karah).
        Text = "TEXT" }
);
knob!(
    /// How the Shadbala's Nathonnatha measures the hour (crux C65).
    Nathonnatha { /// BPHS ch. 27 vv. 8 and 9: from midnight at any hour, the Moon, Mars
        /// and Saturn twice the nata in ghatis, the Sun, Jupiter and Venus 60
        /// less that.
        Midnight = "MIDNIGHT", /// The recording engine: the day grahas rise to 60 at the middle of
        /// the daylight and the night grahas at the middle of the night, each
        /// with nothing outside its own arc.
        Arc = "ARC" }
);
knob!(
    /// Which night a birth before sunrise is measured in, for the Shadbala's
    /// Nathonnatha and Tribhaga (crux C65).
    PreDawnNight { /// The night it falls in, from the previous evening's sunset.
        PreviousEvening = "PREVIOUS_EVENING", /// The recording engine's: from the civil date's own sunset, which
        /// comes after the birth, so no night graha gains.
        SameEvening = "SAME_EVENING" }
);
knob!(
    /// Whether the Sun's Ayana bala is counted, doubled, in the Shadbala's
    /// Kaala (crux C66).
    SunAyana { /// Sripati, as B.V. Raman works it, and BPHS ch. 27 v. 17 as
        /// translated: doubled in Kaala.
        Doubled = "DOUBLED", /// The recording engine: not in Kaala at all.
        NotInKaala = "NOT_IN_KAALA", /// BPHS ch. 27 v. 17 as the Sanskrit reads: once, as every graha's;
        /// v. 18 makes it the Sun's Cheshta besides.
        Once = "ONCE" }
);
knob!(
    /// Whether the Moon's Paksha bala is doubled in the Shadbala's Kaala
    /// (crux C66).
    MoonPaksha { /// Sripati, as B.V. Raman works it: doubled.
        Doubled = "DOUBLED", /// BPHS ch. 27 vv. 10 and 11 as the Sanskrit reads: once, as every
        /// graha's; v. 18 makes it the Moon's Cheshta besides.
        Once = "ONCE" }
);
knob!(
    /// Which division's bhavas the Bhava bala measures, and places the
    /// grahas in (crux C73).
    BhavaBalaDivision { /// The chart's chalit, its middles from the angles under Sripati,
        /// the lagna the first's (B.V. Raman, Art. 29, after Sripati).
        Chalit = "CHALIT", /// The placement division's, which the recording engine reads.
        Placement = "PLACEMENT" }
);
knob!(
    /// The Cheshta bala of the Sun and the Moon, which never retrogress
    /// (crux C66).
    LuminaryCheshta { /// BPHS ch. 27 v. 18: the Sun's is its Ayana bala and the Moon's her
        /// Paksha bala.
        AyanaAndPaksha = "AYANA_AND_PAKSHA", /// The recording engine: the Sun's Ayana, and a third of the Moon's
        /// elongation.
        AyanaAndElongation = "AYANA_AND_ELONGATION", /// Sripati, as B.V. Raman works it: neither has any.
        None = "NONE" }
);
knob!(
    /// The declination the Shadbala's Ayana bala reads, and the obliquity
    /// its formula scales by (crux C66).
    Kranti { /// The graha's true declination, from its ecliptic latitude and the
        /// date's obliquity, as BPHS's notes take it from an ephemeris.
        True = "TRUE", /// The recording engine: its tropical longitude at zero latitude, on
        /// an obliquity of 23.4393°.
        Ecliptic = "ECLIPTIC", /// Sripati, as B.V. Raman works it: the Hindu table of 362′, 341′,
        /// 299′, 236′, 150′ and 52′ a 15° step of the sayana bhuja, on 24°.
        HinduTable = "HINDU_TABLE", /// BPHS ch. 27 vv. 15 and 16 as the Sanskrit reads: khandas of 45,
        /// 33 and 12 for each sign of the sayana bhuja, out of 90.
        Khanda = "KHANDA" }
);
knob!(
    /// Whose weekdays the Shadbala's Abda and Masa lords are (crux C67).
    KaalaLords { /// BPHS ch. 27 v. 13: the ahargana's 360-day year and 30-day month.
        Ahargana = "AHARGANA", /// The recording engine: the UT weekday of the last Mesha sankranti
        /// for the year, and the lord of the Sun's sign for the month.
        Sankranti = "SANKRANTI" }
);
knob!(
    /// The kendras the Shadbala's Dig bala measures from (crux C68).
    DigKendras { /// BPHS ch. 27 v. 7: the ascendant, the nadir, the descendant and
        /// the midheaven.
        Angles = "ANGLES", /// The recording engine: all four projected from the lagna's degree,
        /// 30° a house.
        LagnaProjection = "LAGNA_PROJECTION" }
);
knob!(
    /// How the Shadbala's Drik bala weighs the drishtis a graha receives
    /// (crux C69).
    Drik { /// BPHS ch. 27 v. 19: a quarter of each benefic's sphuta drishti added
        /// and each malefic's taken away, and Jupiter's and Mercury's added
        /// again in full.
        QuarterWithJupiterMercury = "QUARTER_WITH_JUPITER_MERCURY", /// Sripati, as B.V. Raman works it: a quarter of the net sphuta
        /// drishti pinda.
        Quarter = "QUARTER", /// The recording engine: each whole-sign graded drishti in full,
        /// Mercury's taken away, the sum bounded at ±60.
        Full = "FULL" }
);
knob!(
    /// The Shadbala's natural strengths (crux C71).
    Naisargika { /// BPHS ch. 27 v. 14: exact sevenths of a rupa.
        Exact = "EXACT", /// The recording engine's, rounded to hundredths.
        Hundredths = "HUNDREDTHS" }
);
knob!(
    /// The rupas a graha's Shadbala must reach to be strong (crux C71).
    RequiredRupas { /// BPHS ch. 27 vv. 32 and 33: 6.5, 6, 5, 7, 6.5, 5.5 and 5, Sun to
        /// Saturn.
        Bphs = "BPHS", /// Sripati, as B.V. Raman gives it and the recording engine takes it:
        /// the Sun's 5.
        Sripati = "SRIPATI" }
);
knob!(
    /// Which decanate gives each gender of graha the Shadbala's Drekkana bala
    /// (crux C72).
    Drekkana { /// BPHS ch. 27 v. 6 as translated, and the recording engine: male
        /// grahas the first, female the second, neuter the third.
        MaleFemaleNeuter = "MALE_FEMALE_NEUTER", /// Sripati, as B.V. Raman works it: male the first, neuter the
        /// second, female the third.
        MaleNeuterFemale = "MALE_NEUTER_FEMALE" }
);
knob!(
    /// Which grahas count as benefics for the Shadbala's Paksha and Drik
    /// balas (crux C69).
    Benefics { /// Jupiter and Venus; the Moon from the eighth day of the bright half
        /// to the eighth of the dark; Mercury unless it shares its sign with
        /// the Sun, Mars, Saturn, a node or a malefic Moon (B.V. Raman after
        /// Sripati).
        Conditional = "CONDITIONAL", /// The recording engine: the Moon, Mercury, Jupiter and Venus, always.
        Fixed = "FIXED" }
);
knob!(
    /// The mean elements the Shadbala's Cheshta bala reads for Mars to Saturn
    /// (crux C70).
    Cheshta { /// Kedarnath Dutt's tables as B.V. Raman gives them, the inferior
        /// planets' mean the mean Sun's.
        Sripati = "SRIPATI", /// The recording engine's J2000 elements, each inferior planet's own
        /// seeghrochcha taken as its mean too.
        RecordingEngine = "RECORDING_ENGINE" }
);
knob!(
    /// Whether the Shadbala counts the Yuddha bala of grahas at war (crux C70).
    Yuddha { /// Sripati, as B.V. Raman works it: two of Mars to Saturn within a
        /// degree, the one of lesser longitude the victor, the difference of
        /// their Sthana, Dig and Kaala over the difference of their discs.
        Sripati = "SRIPATI", /// The recording engine: never.
        None = "NONE" }
);
knob!(
    /// How a graha's Ishta and Kashta phalas are read from its Uchcha and
    /// Cheshta balas (crux C76).
    IshtaKashta { /// BPHS ch. 28 vv. 2 to 6: the Uchcha and Cheshta rays, the Ishta their
        /// mean over the balas and the Kashta 60 less it, the Sun's Cheshta
        /// kendra its sayana longitude and three signs, the Moon's her
        /// elongation.
        Rays = "RAYS", /// Sripati, as B.V. Raman works it: the Ishta the square root of the
        /// two balas' product and the Kashta of their complements', the
        /// luminaries' Cheshta from the same kendras.
        SquareRoots = "SQUARE_ROOTS", /// The recording engine: Raman's square roots of the Shadbala's own
        /// Uchcha and Cheshta balas.
        ShadbalaCheshta = "SHADBALA_CHESHTA" }
);
knob!(
    /// How the Bhava bala's Dig bala reads a bhava's sign class (crux C73).
    BhavaDig { /// BPHS ch. 27 vv. 26 to 28 as translated: the arc, over 3, from the
        /// bhava madhya to the madhya of the house its class makes weakest,
        /// Cancer and Scorpio insects, Sagittarius and Capricorn split at their
        /// halves.
        Bphs = "BPHS", /// Sripati, as B.V. Raman works it: ten virupas a house from that
        /// house, Scorpio the only insect and Cancer watery, the halves split.
        Sripati = "SRIPATI", /// The recording engine: ten virupas a house by the whole sign,
        /// Sagittarius human and Capricorn quadruped throughout, Cancer an insect.
        WholeSign = "WHOLE_SIGN" }
);
knob!(
    /// How the Bhava bala weighs the drishtis a bhava receives (crux C74).
    BhavaDrishti { /// BPHS ch. 27 v. 29 as translated, and the recording engine: a quarter
        /// of the Dig bala added for a benefic's full drishti and taken away for
        /// a malefic's, with Jupiter's and Mercury's Drik bala added when they
        /// aspect it.
        QuarterOfDig = "QUARTER_OF_DIG", /// Sripati, as B.V. Raman works it: the sphuta drishti on the bhava
        /// madhya, Jupiter's and Mercury's in full and a quarter of each other
        /// graha's, Mercury always a benefic.
        Sphuta = "SPHUTA" }
);
knob!(
    /// Whether the Bhava bala adds BPHS ch. 27 vv. 30 and 31's special rules
    /// (crux C75).
    BhavaSpecialRules { /// A rupa for each Jupiter and Mercury in the bhava and less one for
        /// each Sun, Mars and Saturn, and 15 virupas for a sirshodaya sign by
        /// day, a prishtodaya sign by night and an ubhayodaya sign in twilight.
        Bphs = "BPHS", /// Sripati, as B.V. Raman works it, and the recording engine: none.
        None = "NONE" }
);
knob!(
    /// Where the Ashtakavarga's reductions and pindas are made (crux C59).
    Shodhana { /// In each graha's own Ashtakavarga, its pindas from its own reduced
        /// bindus and the grahas standing in each sign (BPHS chs. 67 to 69).
        EachGraha = "EACH_GRAHA", /// On the sum of the seven, as the conformance corpus's recording
        /// engine makes them: the rashi pinda of the reduced sum and a graha
        /// pinda of the raw bindus.
        Sarva = "SARVA" }
);
knob!(
    /// Where Jupiter gives the Moon a bindu in the Ashtakavarga: the one
    /// place the tables of BPHS ch. 66 and Phaladeepika ch. 23 v. 4 part
    /// (crux C144). Either way Jupiter gives seven, so every chart still
    /// holds 49 in the Moon's and 337 in all.
    MoonBinduFromJupiter { /// The 12th: BPHS and Varahamihira, as the conformance corpus's
        /// recording engine reads it.
        Twelfth = "TWELFTH", /// The 2nd: Phaladeepika (कौरवसज्जनस्य, 1, 2, 4, 7, 8, 10, 11), whose
        /// footnote gives Varahamihira's 12th.
        Second = "SECOND" }
);
knob!(
    /// How many ruling planets KP counts (crux C150).
    RulingCount { /// KP Reader VI's five: the day lord, and the lagna's and the Moon's
        /// star and sign lords.
        Five = "FIVE", /// Seven, the lagna's and the Moon's sub lords too: the baseline
        /// engine's.
        WithSubs = "WITH_SUBS" }
);
knob!(
    /// The day a KP ruling day lord belongs to (crux C151).
    DayLordDay { /// Sunrise to the next sunrise, as KP Reader VI says: the chart's
        /// own vara.
        Sunrise = "SUNRISE", /// The weekday of the civil date at the moment: the baseline
        /// engine's.
        Civil = "CIVIL" }
);
knob!(
    /// When a node joins KP's ruling planets as a ruler's agent (crux
    /// C152).
    NodeRulers { /// In a ruler's sign, or in the same sign as a ruler: KP Reader VI's
        /// rule and its worked example together.
        SignOrConjoined = "SIGN_OR_CONJOINED", /// In a ruler's sign alone.
        Sign = "SIGN" }
);
knob!(
    /// Which KP ruling planets a retrograde planet rejects (crux C153).
    RetrogradeRejection { /// A ruler in a retrograde planet's star, the rule as KP Reader VI
        /// states it.
        Star = "STAR", /// A ruler in a retrograde planet's star or sub, the Reader's later
        /// procedure.
        StarOrSub = "STAR_OR_SUB" }
);
knob!(
    /// A named scheme a catalogued divisional chart is computed by
    /// (`vargas.schemes`, `03-design/varga-schemes.md`, cruxes C2063 to
    /// C2066). [`VargaVariant::serves`] says which charts each names.
    VargaVariant { /// BPHS ch. 6, the scheme every chart ships by: the twenty-one rows
        /// the conformance corpus reproduces.
        Parashara = "PARASHARA", /// The cyclic (parivritti) chart, counted on round the zodiac from
        /// Aries: the hora's parivritti-dwaya (P.V.R. Narasimha Rao, *Personal
        /// Finances from Hora Chart*, 2003), the drekkana's parivritti-traya (the
        /// Vriddha Karika, परिवृत्ति त्रयं तेषां मेषादेः क्रमशो भवेत्, as Iranganti
        /// Rangacharya reads it), and the cyclic chaturthamsha and panchamsha
        /// the same handout tabulates. D2, D3, D4 and D5.
        Parivritti = "PARIVRITTI", /// Kashinatha's hora: the Sun's half of a sign goes to the day-strong
        /// sign of its lord, the Moon's half to the night-strong one, Leo and
        /// Cancer a pair (Narasimha Rao 2003, after Kashinath Rath). D2.
        Kashinatha = "KASHINATHA", /// The Uma-Shambhu hora: two cycles from Aries, an even sign's two
        /// halves reversed (Narasimha Rao, *Parasara's Hora Chart Decoded*,
        /// 2012). D2.
        UmaShambhu = "UMA_SHAMBHU", /// Somanatha's drekkana: odd signs counted on from Aries, even signs
        /// back from Pisces (Somanatha's *Kalpalata* on Krishna Mishra's
        /// *Phalaratnamala*, as Iranganti Rangacharya gives it). D3.
        Somanatha = "SOMANATHA", /// Krishna Mishra's navamsha: an even sign's nine navamshas in reverse
        /// (Narasimha Rao 2012). D9.
        KrishnaMishra = "KRISHNA_MISHRA", /// A consumer's own rows, which a written chart names; chosen by
        /// writing the rows (`{"kind": "CUSTOM", ...}`), never by this name.
        Custom = "CUSTOM" }
);

impl Default for VargaVariant {
    /// BPHS ch. 6's, what a chart no setting names is computed by.
    ///
    /// ```
    /// use teistro_core::settings::VargaVariant;
    ///
    /// assert_eq!(VargaVariant::default(), VargaVariant::Parashara);
    /// ```
    fn default() -> VargaVariant {
        VargaVariant::Parashara
    }
}

impl VargaVariant {
    /// Whether it is BPHS ch. 6's, which a written scheme leaves out.
    ///
    /// ```
    /// use teistro_core::settings::VargaVariant;
    ///
    /// assert!(VargaVariant::Parashara.is_parashara());
    /// assert!(!VargaVariant::Kashinatha.is_parashara());
    /// ```
    #[must_use]
    pub fn is_parashara(&self) -> bool {
        *self == VargaVariant::Parashara
    }

    /// Whether the scheme is one of `varga`'s: every chart has
    /// `PARASHARA`, and a named variant the charts its source gives it.
    /// `CUSTOM` is no chart's by name.
    ///
    /// ```
    /// use teistro_core::catalogue::Varga;
    /// use teistro_core::settings::VargaVariant;
    ///
    /// assert!(VargaVariant::Parashara.serves(Varga::D60));
    /// assert!(VargaVariant::Parivritti.serves(Varga::D3));
    /// assert!(!VargaVariant::Somanatha.serves(Varga::D2));
    /// assert!(!VargaVariant::Custom.serves(Varga::D2));
    /// ```
    #[must_use]
    pub fn serves(self, varga: crate::catalogue::Varga) -> bool {
        use crate::catalogue::Varga::{D2, D3, D4, D5, D9};
        match self {
            VargaVariant::Parashara => true,
            VargaVariant::Parivritti => matches!(varga, D2 | D3 | D4 | D5),
            VargaVariant::Kashinatha | VargaVariant::UmaShambhu => varga == D2,
            VargaVariant::Somanatha => varga == D3,
            VargaVariant::KrishnaMishra => varga == D9,
            VargaVariant::Custom => false,
        }
    }
}
knob!(
    /// The convention for a divisional chart no text attests.
    UnattestedDn { /// Cyclic (parivritti).
        Cyclic = "CYCLIC" }
);
knob!(
    /// The lunar month system.
    LunarMonth { /// New moon to new moon.
        Amanta = "AMANTA", /// Full moon to full moon.
        Purnimanta = "PURNIMANTA" }
);
knob!(
    /// How the sixty-year cycle names a lunar year (crux C180,
    /// `03-design/samvatsara-measured.md`).
    SamvatsaraCount { /// By Jupiter's mean sign, the Surya Siddhanta's count from Vijaya
        /// (I.55): the Jovian year that meets Chaitra Shukla Pratipada names
        /// the year, and the next one when that one named the year before,
        /// so no name names two years and one is expunged only when a
        /// Jovian year runs wholly inside a lunar year. Nepal's committee
        /// (VS 2080 Pingala).
        Barhaspatya = "BARHASPATYA", /// As `BARHASPATYA`, but the Jovian year that meets the pratipada
        /// names the year even when it named the one before: the rule as
        /// written, which some north Indian panchangs read (VS 2080 Nala).
        BarhaspatyaRunning = "BARHASPATYA_RUNNING", /// By the lunar years in order, the Shaka year's number modulo
        /// sixty, nothing expunged: the south's.
        Chandramana = "CHANDRAMANA" }
);
knob!(
    /// Where the Kirat Yele Sambat's year 1 stands
    /// (`calendars/bikram-sambat.md` §Kirat Yele Sambat, SR-96). The era
    /// turns on Magh 1 of the Bikram Sambat either way; the sources count
    /// it from two epochs, and neither is fixed by a notice.
    #[derive(Default)]
    KiratYeleEpoch { /// The count Kirat calendars and the press print today: Kirati
        /// Sambat 5086 began on Magh 1, 2082 BS (*Kantipur*, 15 January
        /// 2026), and 5076 on 16 January 2016 (G. Rai, *Indigenous
        /// Voice*, 2021). The Yele year is the Bikram Sambat's plus 3004
        /// from Magh 1.
        #[default]
        Kirati = "KIRATI", /// J. C. Regmi's count from Yalambar's accession, 1964 years
        /// before the Shaka era's 107th (*Kirat Yele Samvat Abhilekh*,
        /// 2010): 3795 from 15 January 2016. The Bikram Sambat's plus 1723
        /// from Magh 1.
        Yalambar = "YALAMBAR" }
);
impl KiratYeleEpoch {
    /// The Yele year less the Bikram Sambat year it opens in, on Magh 1.
    ///
    /// ```
    /// use teistro_core::settings::knobs::KiratYeleEpoch;
    ///
    /// assert_eq!(KiratYeleEpoch::default(), KiratYeleEpoch::Kirati);
    /// assert_eq!(KiratYeleEpoch::Kirati.years_after_vikrama(), 3004);
    /// assert_eq!(KiratYeleEpoch::Yalambar.years_after_vikrama(), 1723);
    /// ```
    #[must_use]
    pub const fn years_after_vikrama(self) -> i32 {
        match self {
            KiratYeleEpoch::Kirati => 3004,
            KiratYeleEpoch::Yalambar => 1723,
        }
    }
}
knob!(
    /// The test a sighted Hijri month's crescent is judged by on an
    /// evening (`03-design/hijri-sighted.md` §2). Both read the sky at
    /// the best time, the sunset plus four ninths of the Moon's lag
    /// (Yallop 1997, eq. 4.1, p. 4).
    #[derive(Default)]
    CrescentCriterion { /// Odeh's: the airless topocentric arc of vision against
        /// the topocentric crescent width, zones A to D (*Experimental
        /// Astronomy* 18, 2004, eq. 2, p. 61), fitted to 737 sightings.
        #[default]
        Odeh2006 = "ODEH_2006", /// Yallop's q-test: the airless geocentric arc of
        /// vision against the topocentric width, zones A to F (NAO
        /// Technical Note 69, eq. 6.1 and Table 5, pp. 11 and 12), fitted
        /// to 295 sightings.
        Yallop1997 = "YALLOP_1997" }
);
knob!(
    /// The weakest zone of [`CrescentCriterion`] in which a crescent
    /// counts as seen (`03-design/hijri-sighted.md` §2): the crescent is
    /// seen on an evening when its zone is this one or a better one.
    /// Odeh's zones run A to C for a crescent seen at all, Yallop's A to
    /// D; a zone past those is refused where the calendar is reckoned.
    #[derive(Default)]
    CrescentZone { /// Odeh's "visible by naked eyes" (V ≥ 5.65); Yallop's
        /// "easily visible" (q > +0.216).
        #[default]
        A = "A", /// Odeh's "visible by optical aid, and it could be seen by
        /// naked eyes" (V ≥ 2); Yallop's "visible under perfect
        /// conditions" (q > −0.014).
        B = "B", /// Odeh's "visible by optical aid only" (V ≥ −0.96); Yallop's
        /// "may need optical aid to find crescent" (q > −0.160).
        C = "C", /// Yallop's "will need optical aid to find crescent"
        /// (q > −0.232); Odeh's D is "not visible even by optical aid".
        D = "D" }
);
knob!(
    /// Whose sunrise a day under the Surya Siddhanta begins at.
    ///
    /// The text's own carries no equation of time (III.34 to 35, C37), so
    /// it stands up to a quarter of an hour from the Sun's rising; Nepal's
    /// daily panchanga prints the text's limbs beside a modern sunrise
    /// (C39, `03-design/nepal-day-measured.md`).
    #[derive(Default)]
    SuryaSunrise { /// The text's: six hours less the ascensional difference,
        /// in local mean time.
        #[default]
        Text = "TEXT", /// A modern ephemeris's, under `day.sunrise`: the next
        /// entry of the chain that opens, else the SDK's built-in one.
        Modern = "MODERN", /// The text's, moved by the bhujantara (II.46):
        /// the Sun's equation of centre turned into time, four minutes a
        /// degree, later when the true Sun is ahead of the mean. Mithila's
        /// almanacs count their day from it (C1223,
        /// `03-design/makaranda.md`).
        Bhujantara = "BHUJANTARA" }
);
knob!(
    /// The trigonometry the Surya Siddhanta's equations are computed with
    /// (C1950, `03-design/committee-trig-measured.md`).
    ///
    /// The text gives twenty-four R-sines on a radius of 3438 and reads
    /// between them by proportion (II.15 to 33); a modern reckoning of the
    /// same text takes the true sine. Both are the same bits on every
    /// platform: the table uses no transcendental function at all, and the
    /// exact sine is the SDK's own (`teistro_core::math`, one pure-Rust
    /// implementation on every target, ADR-0022), never the platform's C
    /// library, whose sines differ by an ulp from one system to the next.
    #[derive(Default)]
    SuryaTrig { /// The text's table, read by proportion (II.31 to 33).
        #[default]
        Table = "TABLE", /// The true sine on the same radius.
        Exact = "EXACT" }
);
knob!(
    /// Whose reading of a festival an answer keeps, where a request
    /// carries two or more (`03-design/festival-traditions.md`, SR-116,
    /// C2140): the tradition a family follows, applied to every festival
    /// that has readings. It chooses between readings and never hides a
    /// festival, nor moves a day: a festival carried in one reading stands
    /// whatever the observer (C2143).
    #[derive(Default)]
    FestivalObserver { /// Every reading the request carries.
        #[default]
        Every = "EVERY", /// The Smarta householder's: *Dharmasindhu*'s Ekadashi
        /// with its vedha at sunrise (pp. 11–12), and its Janmashtami,
        /// Rama Navami and Nrisimha jayanti.
        Smarta = "SMARTA", /// The Smarta renunciant's: *Dharmasindhu*'s
        /// renunciant column of the Ekadashi, and the householder's
        /// reading where none is the renunciant's (C2142).
        SmartaRenunciant = "SMARTA_RENUNCIANT", /// The Vaishnava's:
        /// *Dharmasindhu*'s Ekadashi with its vedha at arunodaya, and
        /// *Hari Bhakti Vilasa*'s rule of a viddha tithi (15.358).
        Vaishnava = "VAISHNAVA", /// The Gaudiya Vaishnava's: *Hari Bhakti
        /// Vilasa*'s Ekadashi with its mahadvadashis, and the Vaishnava's
        /// reading where none is the Gaudiya's (C2142).
        Gaudiya = "GAUDIYA" }
);
impl FestivalObserver {
    /// The tradition whose reading this one keeps where a festival has
    /// none of its own (`festival-traditions.md` §5, C2142): the
    /// renunciant the householder's, the Gaudiya the Vaishnava's.
    ///
    /// ```
    /// use teistro_core::settings::knobs::FestivalObserver;
    ///
    /// assert_eq!(FestivalObserver::Gaudiya.follows(), Some(FestivalObserver::Vaishnava));
    /// assert_eq!(FestivalObserver::SmartaRenunciant.follows(), Some(FestivalObserver::Smarta));
    /// assert_eq!(FestivalObserver::Vaishnava.follows(), None);
    /// ```
    #[must_use]
    pub const fn follows(self) -> Option<FestivalObserver> {
        match self {
            FestivalObserver::SmartaRenunciant => Some(FestivalObserver::Smarta),
            FestivalObserver::Gaudiya => Some(FestivalObserver::Vaishnava),
            FestivalObserver::Every | FestivalObserver::Smarta | FestivalObserver::Vaishnava => {
                None
            }
        }
    }
}
knob!(
    /// The provider override policy (ADR-0013).
    OverridePolicy { /// A declared native implementation is used.
        PreferNative = "PREFER_NATIVE", /// The SDK's own everywhere.
        SdkOnly = "SDK_ONLY", /// Native or refuse.
        NativeOnly = "NATIVE_ONLY" }
);
knob!(
    /// The built-in ephemeris tier.
    Tier { /// About an arcminute.
        Compact = "COMPACT", /// About an arcsecond.
        Standard = "STANDARD", /// The theories' accuracy.
        Full = "FULL", /// The DE refit.
        Reference = "REFERENCE" }
);

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::YearLength;

    /// Every year length is a positive, finite number of days, which each
    /// dasha kernel divides by and so no constructor checks again.
    #[test]
    fn every_year_length_is_some_days() {
        for length in YearLength::ALL {
            let days = length.days();
            assert!(
                days.is_finite() && days > 300.0 && days < 400.0,
                "{length:?}: {days}"
            );
        }
    }
}
