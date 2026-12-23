"""The Teistro SDK for Python: the layer a consumer uses.

HAND-WRITTEN, and thin on purpose. Everything beneath it is generated
from the API description: the `ctypes` declarations and the value classes
(`_ffi.py`), the catalogue's enums (`catalogue.py`) and the result-blob
decoders (`_blob.py`). What this file adds is what a generator cannot
know: where the shared library is, defaults, JSON in and out, and the
small conveniences a decoded result deserves.

```python
from teistro import Body, Ephemeris, Teistro

teistro = Teistro.open()
with teistro.context(ephemeris=Ephemeris.BUILTIN) as sky:
    sun = sky.positions(instants=[2451545.0], bodies=[Body.SUN]).at(0, 0)
    print(sun.longitude)
```
"""

from __future__ import annotations

import ctypes
import ctypes.util
import itertools
import json
import math
import os
import sys
import time
from datetime import date as _date
from dataclasses import dataclass, field, replace
from dataclasses import fields as dataclass_fields
from functools import cached_property
from pathlib import Path
from types import MappingProxyType, TracebackType
from typing import Any, Callable, ClassVar, Dict, Generic, Iterator, List, Literal, Mapping, NamedTuple, Optional, Required, Sequence, Tuple, TypedDict, TypeVar, Union, cast, get_type_hints

from . import messages as intl
from ._blob import (
    BlobError,
    Charts,
    ChartsAntiscionRows,
    ChartsMidpointRows,
    ChartsSynastryAntiscionRows,
    ChartsSynastryMidpointRows,
    IntlRender,
    MatchingKootas,
    Matchings,
    Panchanga,
    PoruthamRows,
    Poruthams,
    Positions,
    decode_charts,
    decode_digest,
    decode_intl_render,
    decode_naam,
    decode_panchanga,
    decode_positions,
)
from ._ffi import (
    NO_MEMBER,
    CHART_ASHTAKAVARGA,
    CHART_ASPECTS,
    CHART_AVAKAHADA,
    CHART_MOMENT,
    CHART_BHAVA_BALA,
    CHART_DASHA_PHALA,
    CHART_HOUSES,
    CHART_JAIMINI,
    CHART_OUTER,
    CHART_POINTS,
    CHART_SHADBALA,
    CHART_STATE,
    CHART_VAISESHIKAMSA,
    CHART_VIMSHOPAKA,
    CONTEXT_TEST_PROVIDER,
    PANCHANGA_ECLIPSES,
    PANCHANGA_GOWRI,
    PANCHANGA_UNCERTAINTY,
    PANCHANGA_VELAS,
    PANCHANGA_HOMA_AHUTI,
    PANCHANGA_LAGNAS,
    PANCHANGA_MARKERS,
    PANCHANGA_NEPAL_SAMBAT,
    PANCHANGA_SKY,
    PANCHANGA_WITHOUT_DAYS,
    PANCHANGA_YEARS,
    GENERATED_ABI_VERSION,
    GENERATED_SDK_VERSION,
    Altitude,
    CalendarDate,
    ChartRequest,
    CivilDateTime,
    CivilTime,
    ContextOptions,
    DateSpan,
    DeltaT,
    Error,
    Frame,
    Hash,
    IntlLoaded,
    Latitude,
    Longitude,
    Observer,
    PanchangaRequest,
    Conventions,
    PositionRequest,
    TeistroContext,
    TeistroProvider,
    TeistroError,
    TeistroLibrary,
    TimeConversion,
    ZoneResolution,
    ZoneSpec,
    abi_version,
    build_info,
    calendar_fixed_of_jd,
    calendar_jd_of_fixed,
    catalogue_version,
    default_profile,
    frame_canonical,
    frame_pack,
    frame_unpack,
    sdk_version,
)
from ._internal import INTERNAL_CODE, InternalReport, on_internal_error
from ._host import (
    EphemerisProvider,
    HostProvider,
    PositionAnswer,
    PositionQuery,
)
from ._install import (
    InstallError,
    host_platform,
    install,
    installed_library,
    library_file_name,
)
from ._prebuilt import PREBUILT_VERSION
from . import _records
from ._records import *  # noqa: F403 - the records' own __all__ names them
from ._records import Provenance, Step, decode_provenance, decode_step
# The request records, generated from the façade's own schemas of them
# (`03-design/generated-requests.md`).
from ._requests import (
    # Wire forms whose generated names the layer's answer classes hold.
    ConsiderationRules as ConsiderationRequest,
    KujaLifts as KujaLiftRules,
    PerfectionRules as PerfectionRuleRequest,
    GocharRequest as GocharRequest,
    AbhijitPada as AbhijitPada,
    BirthTimeAccuracy as BirthTimeAccuracy,
    AddSign as AddSign,
    AfterCycle as AfterCycle,
    AlmanacDaysRequest as AlmanacDaysRequest,
    SettingsDiffQuery as SettingsDiffQuery,
    SettingsQuery as SettingsQuery,
    HolidaySet as HolidaySet,
    HorizonSample as HorizonSample,
    ChangeKind as ChangeKind,
    AnniversariesRequest as AnniversariesRequest,
    OccurrencesRequest as OccurrencesRequest,
    ChangesRequest as ChangesRequest,
    CellsRequest as CellsRequest,
    MahadvadashiKind as MahadvadashiKind,
    MuhurtaRequest as MuhurtaRequest,
    AngleMethod as AngleMethod,
    AnnualPlace as AnnualPlace,
    AstrocartographyRequest as AstrocartographyRequest,
    MundaneEvent as MundaneEvent,
    MundaneRequest as MundaneRequest,
    Projection as Projection,
    RelocationPlace as RelocationPlace,
    RelocationRequest as RelocationRequest,
    AntisciaRequest as AntisciaRequest,
    ArgalaPlace as ArgalaPlace,
    AshauchBand as AshauchBand,
    AshauchEvent as AshauchEvent,
    AshauchEventBirth as AshauchEventBirth,
    AshauchEventDeath as AshauchEventDeath,
    AshauchEventLoss as AshauchEventLoss,
    AshauchKind as AshauchKind,
    AshauchLateRow as AshauchLateRow,
    AshauchLength as AshauchLength,
    AshauchLengthBath as AshauchLengthBath,
    AshauchLengthDays as AshauchLengthDays,
    AshauchLengthFull as AshauchLengthFull,
    AshauchLengthPakshini as AshauchLengthPakshini,
    AshauchLengthSajyotih as AshauchLengthSajyotih,
    AshauchLossRow as AshauchLossRow,
    AshauchMark as AshauchMark,
    AshauchMarkBetrothal as AshauchMarkBetrothal,
    AshauchMarkChudakarana as AshauchMarkChudakarana,
    AshauchMarkDay as AshauchMarkDay,
    AshauchMarkMarriage as AshauchMarkMarriage,
    AshauchMarkMonth as AshauchMarkMonth,
    AshauchMarkUpanayana as AshauchMarkUpanayana,
    AshauchMarkYear as AshauchMarkYear,
    AshauchOverlap as AshauchOverlap,
    AshauchQuery as AshauchQuery,
    AshauchRelation as AshauchRelation,
    AshauchRelationRow as AshauchRelationRow,
    AshauchRequest as AshauchRequest,
    AshauchRunning as AshauchRunning,
    KinQuery as KinQuery,
    RiteQuery as RiteQuery,
    DeathTimeQuery as DeathTimeQuery,
    SkyViewRequest as SkyViewRequest,
    AlmanacSkyPoseRequest as AlmanacSkyPoseRequest,
    LimbAnglesRequest as LimbAnglesRequest,
    BlackoutsRequest as BlackoutsRequest,
    DevicePose as DevicePose,
    HouseholdQuery as HouseholdQuery,
    KinAsked as KinAsked,
    KinTable as KinTable,
    AshauchRiteAsked as AshauchRiteAsked,
    AshauchRiteTable as AshauchRiteTable,
    DeathTimeTable as DeathTimeTable,
    Household as Household,
    KinObserver as KinObserver,
    KinStep as KinStep,
    KinRow as KinRow,
    AshauchRite as AshauchRite,
    AshauchRiteRow as AshauchRiteRow,
    HouseholdEvent as HouseholdEvent,
    HouseholdObserver as HouseholdObserver,
    KinKeeps as KinKeeps,
    RiteBeginning as RiteBeginning,
    RiteVerdict as RiteVerdict,
    BandRequest as BandRequest,
    BandRow as BandRow,
    BhakootStanding as BhakootStanding,
    Clears as Clears,
    GunaBand as GunaBand,
    GunaBands as GunaBands,
    Pitris as Pitris,
    SankalpaFor as SankalpaFor,
    SankalpaWordsRequest as SankalpaWordsRequest,
    HouseholdTie as HouseholdTie,
    AshauchSex as AshauchSex,
    AshauchTable as AshauchTable,
    AshauchTradition as AshauchTradition,
    AshtakaReductions as AshtakaReductions,
    AshtakavargaAyusRules as AshtakavargaAyusRules,
    AshtottariGrouping as AshtottariGrouping,
    AspectOrb as AspectOrb,
    WesternAspectRequest as WesternAspectRequest,
    AttendantFacts as AttendantFacts,
    AyanaReckoning as AyanaReckoning,
    AyurdayaRules as AyurdayaRules,
    BaselineRectificationRequest as BaselineRectificationRequest,
    Basis as Basis,
    BatchAsked as BatchAsked,
    BetweenBy as BetweenBy,
    BhakootLift as BhakootLift,
    PakshiBird as PakshiBird,
    BirthAsked as BirthAsked,
    PakshiBirthRule as PakshiBirthRule,
    BirthDate as BirthDate,
    BirthPeriod as BirthPeriod,
    BirthReduction as BirthReduction,
    BodyOrb as BodyOrb,
    CalendarAsked as CalendarAsked,
    Cancellation as Cancellation,
    CancellationAnd as CancellationAnd,
    CancellationOr as CancellationOr,
    CancellationNot as CancellationNot,
    CancellationPlanetInHouse as CancellationPlanetInHouse,
    CancellationPlanetInSign as CancellationPlanetInSign,
    CancellationPlanetDignity as CancellationPlanetDignity,
    CancellationPlanetInKendra as CancellationPlanetInKendra,
    CancellationPlanetInTrikona as CancellationPlanetInTrikona,
    CancellationPlanetInKendraFrom as CancellationPlanetInKendraFrom,
    CancellationLordOfHouseInKendra as CancellationLordOfHouseInKendra,
    CancellationLordOfHouseInHouse as CancellationLordOfHouseInHouse,
    CancellationPlanetConjunct as CancellationPlanetConjunct,
    CancellationPlanetInHouseFrom as CancellationPlanetInHouseFrom,
    CancellationNoPlanetInHousesFrom as CancellationNoPlanetInHousesFrom,
    CancellationMutualExchange as CancellationMutualExchange,
    CancellationLordConjunctLord as CancellationLordConjunctLord,
    CancellationAllPlanetsBetweenNodes as CancellationAllPlanetsBetweenNodes,
    CancellationOccupiedSignCount as CancellationOccupiedSignCount,
    CancellationAllClassicalGrahasInHouses as CancellationAllClassicalGrahasInHouses,
    CancellationNGrahasConjunctWith as CancellationNGrahasConjunctWith,
    CancellationCharaKarakaInHouse as CancellationCharaKarakaInHouse,
    CancellationPlanetCombust as CancellationPlanetCombust,
    CancellationPlanetRetrograde as CancellationPlanetRetrograde,
    CancellationPlanetAspectsPlanet as CancellationPlanetAspectsPlanet,
    CancellationPlanetAspectsHouse as CancellationPlanetAspectsHouse,
    CancellationPlanetAtTableDegree as CancellationPlanetAtTableDegree,
    CancellationPlanetInTableSign as CancellationPlanetInTableSign,
    CancellationLordOfHouseDebilitated as CancellationLordOfHouseDebilitated,
    CancellationLordOfHouseCombust as CancellationLordOfHouseCombust,
    CancellationLordOfHouseStrong as CancellationLordOfHouseStrong,
    CancellationLordOfHouseIs as CancellationLordOfHouseIs,
    CancellationLordOfHouseConjunctPlanet as CancellationLordOfHouseConjunctPlanet,
    CancellationLagnaInSign as CancellationLagnaInSign,
    CancellationPlanetInHouseAndSign as CancellationPlanetInHouseAndSign,
    CancellationPlanetInDegrees as CancellationPlanetInDegrees,
    CancellationPlanetAtGandanta as CancellationPlanetAtGandanta,
    CancellationPanchangaTithi as CancellationPanchangaTithi,
    CancellationPanchangaPaksha as CancellationPanchangaPaksha,
    CancellationPanchangaVara as CancellationPanchangaVara,
    CancellationPanchangaNakshatra as CancellationPanchangaNakshatra,
    CancellationPanchangaYoga as CancellationPanchangaYoga,
    CancellationPanchangaKarana as CancellationPanchangaKarana,
    CancellationBirthDuringEclipse as CancellationBirthDuringEclipse,
    CancellationForAny as CancellationForAny,
    CancellationCountOf as CancellationCountOf,
    CancellationNOf as CancellationNOf,
    CancellationInVarga as CancellationInVarga,
    CancellationCountAspecting as CancellationCountAspecting,
    CancellationRule as CancellationRule,
    CancellationCountInHouses as CancellationCountInHouses,
    CancellationSameSign as CancellationSameSign,
    CancellationPlanetIs as CancellationPlanetIs,
    CancellationNaturalRelation as CancellationNaturalRelation,
    CancellationSameBody as CancellationSameBody,
    CancellationAtLimbEdge as CancellationAtLimbEdge,
    CancellationLimbPart as CancellationLimbPart,
    CancellationBirthByDay as CancellationBirthByDay,
    CancellationBirthInKshayaTithi as CancellationBirthInKshayaTithi,
    CancellationPlanetInNakshatra as CancellationPlanetInNakshatra,
    CancellationSameNakshatra as CancellationSameNakshatra,
    CancellationPlanetStrong as CancellationPlanetStrong,
    CancellationPlanetWeak as CancellationPlanetWeak,
    CancellationPlanetStrongerThan as CancellationPlanetStrongerThan,
    CancellationRashiAspects as CancellationRashiAspects,
    CancellationArgala as CancellationArgala,
    CancellationVipareetaArgala as CancellationVipareetaArgala,
    CancellationBirthOnSankranti as CancellationBirthOnSankranti,
    CancellationTransitInHouse as CancellationTransitInHouse,
    ChakraPortion as ChakraPortion,
    ChakrayusRules as ChakrayusRules,
    ChaldeanCompound as ChaldeanCompound,
    ChartDisagreementsRequest as ChartDisagreementsRequest,
    ChartFoundRequest as ChartFoundRequest,
    CircumstanceRequest as CircumstanceRequest,
    CircumstanceRules as CircumstanceRules,
    CivilAsked as CivilAsked,
    PakshiClock as PakshiClock,
    Combine as Combine,
    ConceptionCount as ConceptionCount,
    ConceptionMoonRules as ConceptionMoonRules,
    ConceptionRising as ConceptionRising,
    ConceptionRules as ConceptionRules,
    Condition as Condition,
    ConditionAllClassicalGrahasInHouses as ConditionAllClassicalGrahasInHouses,
    ConditionAllPlanetsBetweenNodes as ConditionAllPlanetsBetweenNodes,
    ConditionAnd as ConditionAnd,
    ConditionArgala as ConditionArgala,
    ConditionAtLimbEdge as ConditionAtLimbEdge,
    ConditionBirthByDay as ConditionBirthByDay,
    ConditionBirthDuringEclipse as ConditionBirthDuringEclipse,
    ConditionBirthInKshayaTithi as ConditionBirthInKshayaTithi,
    ConditionBirthOnSankranti as ConditionBirthOnSankranti,
    ConditionCharaKarakaInHouse as ConditionCharaKarakaInHouse,
    ConditionCountAspecting as ConditionCountAspecting,
    ConditionCountInHouses as ConditionCountInHouses,
    ConditionCountOf as ConditionCountOf,
    ConditionForAny as ConditionForAny,
    ConditionInVarga as ConditionInVarga,
    ConditionLagnaInSign as ConditionLagnaInSign,
    ConditionLimbPart as ConditionLimbPart,
    ConditionLordConjunctLord as ConditionLordConjunctLord,
    ConditionLordOfHouseCombust as ConditionLordOfHouseCombust,
    ConditionLordOfHouseConjunctPlanet as ConditionLordOfHouseConjunctPlanet,
    ConditionLordOfHouseDebilitated as ConditionLordOfHouseDebilitated,
    ConditionLordOfHouseInHouse as ConditionLordOfHouseInHouse,
    ConditionLordOfHouseInKendra as ConditionLordOfHouseInKendra,
    ConditionLordOfHouseIs as ConditionLordOfHouseIs,
    ConditionLordOfHouseStrong as ConditionLordOfHouseStrong,
    ConditionMutualExchange as ConditionMutualExchange,
    ConditionNGrahasConjunctWith as ConditionNGrahasConjunctWith,
    ConditionNOf as ConditionNOf,
    ConditionNaturalRelation as ConditionNaturalRelation,
    ConditionNoPlanetInHousesFrom as ConditionNoPlanetInHousesFrom,
    ConditionNot as ConditionNot,
    ConditionOccupiedSignCount as ConditionOccupiedSignCount,
    ConditionOr as ConditionOr,
    ConditionPanchangaKarana as ConditionPanchangaKarana,
    ConditionPanchangaNakshatra as ConditionPanchangaNakshatra,
    ConditionPanchangaPaksha as ConditionPanchangaPaksha,
    ConditionPanchangaTithi as ConditionPanchangaTithi,
    ConditionPanchangaVara as ConditionPanchangaVara,
    ConditionPanchangaYoga as ConditionPanchangaYoga,
    ConditionPlanetAspectsHouse as ConditionPlanetAspectsHouse,
    ConditionPlanetAspectsPlanet as ConditionPlanetAspectsPlanet,
    ConditionPlanetAtGandanta as ConditionPlanetAtGandanta,
    ConditionPlanetAtTableDegree as ConditionPlanetAtTableDegree,
    ConditionPlanetCombust as ConditionPlanetCombust,
    ConditionPlanetConjunct as ConditionPlanetConjunct,
    ConditionPlanetDignity as ConditionPlanetDignity,
    ConditionPlanetInDegrees as ConditionPlanetInDegrees,
    ConditionPlanetInHouse as ConditionPlanetInHouse,
    ConditionPlanetInHouseAndSign as ConditionPlanetInHouseAndSign,
    ConditionPlanetInHouseFrom as ConditionPlanetInHouseFrom,
    ConditionPlanetInKendra as ConditionPlanetInKendra,
    ConditionPlanetInKendraFrom as ConditionPlanetInKendraFrom,
    ConditionPlanetInNakshatra as ConditionPlanetInNakshatra,
    ConditionPlanetInSign as ConditionPlanetInSign,
    ConditionPlanetInTableSign as ConditionPlanetInTableSign,
    ConditionPlanetInTrikona as ConditionPlanetInTrikona,
    ConditionPlanetIs as ConditionPlanetIs,
    ConditionPlanetRetrograde as ConditionPlanetRetrograde,
    ConditionPlanetStrong as ConditionPlanetStrong,
    ConditionPlanetStrongerThan as ConditionPlanetStrongerThan,
    ConditionPlanetWeak as ConditionPlanetWeak,
    ConditionRashiAspects as ConditionRashiAspects,
    ConditionRule as ConditionRule,
    ConditionSameBody as ConditionSameBody,
    ConditionSameNakshatra as ConditionSameNakshatra,
    ConditionSameSign as ConditionSameSign,
    ConditionTransitInHouse as ConditionTransitInHouse,
    ConditionVipareetaArgala as ConditionVipareetaArgala,
    ConfigurationRequest as ConfigurationRequest,
    ProgressionContacts as ProgressionContacts,
    CornerVedha as CornerVedha,
    Criterion as Criterion,
    CriterionArcusVisionis as CriterionArcusVisionis,
    CriterionLongitude as CriterionLongitude,
    CriterionTimeDegrees as CriterionTimeDegrees,
    LalKitabCycle as LalKitabCycle,
    BaselineDashaRules as BaselineDashaRules,
    DatePrecision as DatePrecision,
    DayAsked as DayAsked,
    DayFifth as DayFifth,
    Deceased as Deceased,
    DeerghaBeyond as DeerghaBeyond,
    ResearchDesign as ResearchDesign,
    DevaBride as DevaBride,
    DevataRules as DevataRules,
    DignityRequest as DignityRequest,
    DignityRules as DignityRules,
    DirectionAsked as DirectionAsked,
    DisagreementRequest as DisagreementRequest,
    Divisor as Divisor,
    DossierRequest as DossierRequest,
    DossierPreset as DossierPreset,
    DrawingAsked as DrawingAsked,
    DrekkanaReading as DrekkanaReading,
    EclipseKind as EclipseKind,
    Edge as Edge,
    EnemyExempt as EnemyExempt,
    EnemySign as EnemySign,
    Enmity as Enmity,
    EqualVarna as EqualVarna,
    EraNumber as EraNumber,
    LifeEventKind as LifeEventKind,
    ResearchEventShuffle as ResearchEventShuffle,
    EventConfidence as EventConfidence,
    BirthFacts as BirthFacts,
    FestivalCalendarRequest as FestivalCalendarRequest,
    FeedForm as FeedForm,
    DigestRequest as DigestRequest,
    SentencesRequest as SentencesRequest,
    SkyStateRequest as SkyStateRequest,
    SunCrossingsRequest as SunCrossingsRequest,
    LimbDetailsRequest as LimbDetailsRequest,
    DaySeriesRequest as DaySeriesRequest,
    RangeSpansRequest as RangeSpansRequest,
    RangeSpanKind as RangeSpanKind,
    FeedAlarm as FeedAlarm,
    FeedHint as FeedHint,
    FeedSelector as FeedSelector,
    SuppliedEvent as SuppliedEvent,
    AddAsked as AddAsked,
    BetweenAsked as BetweenAsked,
    InEraAsked as InEraAsked,
    NextKind as NextKind,
    NextRequest as NextRequest,
    FirstAbdika as FirstAbdika,
    FirstYearAdhika as FirstYearAdhika,
    FirstYearQuery as FirstYearQuery,
    FirstYearRequest as FirstYearRequest,
    FortitudeRequest as FortitudeRequest,
    FrontVedha as FrontVedha,
    FunctionalRules as FunctionalRules,
    FunctionalScheme as FunctionalScheme,
    GanaPoints as GanaPoints,
    GeoPlace as GeoPlace,
    AdminUnit as AdminUnit,
    PlaceRequest as PlaceRequest,
    GeoSource as GeoSource,
    GroundHeight as GroundHeight,
    ResolvedPlace as ResolvedPlace,
    PlaceSearch as PlaceSearch,
    PlaceReverse as PlaceReverse,
    PlaceNamesRequest as PlaceNamesRequest,
    PlaceLookup as PlaceLookup,
    PlaceListing as PlaceListing,
    GradedRule as GradedRule,
    GrahaClass as GrahaClass,
    GulikaAt as GulikaAt,
    GulikaExtension as GulikaExtension,
    HarmonicRequest as HarmonicRequest,
    HarshaRules as HarshaRules,
    HitRequest as HitRequest,
    ClockTime as ClockTime,
    DateStyle as DateStyle,
    DateTextRequest as DateTextRequest,
    TimeStyle as TimeStyle,
    InWordsRequest as InWordsRequest,
    TimeTextRequest as TimeTextRequest,
    LexiconRequest as LexiconRequest,
    LookupRequest as LookupRequest,
    DatesRequest as DatesRequest,
    ClaimsRequest as ClaimsRequest,
    IssueRequest as IssueRequest,
    Receipt as Receipt,
    RecordCalls as RecordCalls,
    RecordName as RecordName,
    ReceiptProvider as ReceiptProvider,
    SettingsSnapshot as SettingsSnapshot,
    ElectRequest as ElectRequest,
    ObservanceRequest as ObservanceRequest,
    PeopleRequest as PeopleRequest,
    ObservanceTradition as ObservanceTradition,
    ObservanceReckoning as ObservanceReckoning,
    PeoplePerson as PeoplePerson,
    DossierNames as DossierNames,
    WordsAmount as WordsAmount,
    WordsAmountValue as WordsAmountValue,
    WordsDigits as WordsDigits,
    WordsGrouping as WordsGrouping,
    WordsRounding as WordsRounding,
    WordsStyle as WordsStyle,
    ResearchHolds as ResearchHolds,
    HouseCount as HouseCount,
    HousePoints as HousePoints,
    HouseRequest as HouseRequest,
    HuddaTable as HuddaTable,
    InvisibleHalf as InvisibleHalf,
    Karaka as Karaka,
    KootaRules as KootaRules,
    KpRequest as KpRequest,
    KshinaRule as KshinaRule,
    KujaFrom as KujaFrom,
    KujaHouses as KujaHouses,
    KujaRules as KujaRules,
    LalKitabRequest as LalKitabRequest,
    LampLevel as LampLevel,
    LatinName as LatinName,
    LifeClass as LifeClass,
    LifeEvent as LifeEvent,
    Limb as Limb,
    LordsFriendship as LordsFriendship,
    LotRequest as LotRequest,
    MasaDashaRules as MasaDashaRules,
    MasaDashaSign as MasaDashaSign,
    MaseshaReading as MaseshaReading,
    MaseshaRules as MaseshaRules,
    Masters as Masters,
    MidpointRequest as MidpointRequest,
    MonthClock as MonthClock,
    MookRule as MookRule,
    MoonBenefic as MoonBenefic,
    MoonMayRule as MoonMayRule,
    MoonPartner as MoonPartner,
    MoonRules as MoonRules,
    MoonScope as MoonScope,
    MoonSees as MoonSees,
    MotherRites as MotherRites,
    MotionThresholds as MotionThresholds,
    MuddaBalance as MuddaBalance,
    MuhurtaNative as MuhurtaNative,
    MuhurtaRequestAsta as MuhurtaRequestAsta,
    MunthaDegree as MunthaDegree,
    NaamRequest as NaamRequest,
    NaamRules as NaamRules,
    Birth as Birth,
    Book as Book,
    BookName as BookName,
    NameClause as NameClause,
    FinalA as FinalA,
    GrhyaSutra as GrhyaSutra,
    NamingCheckRequest as NamingCheckRequest,
    NamingOfRequest as NamingOfRequest,
    NamingReadRequest as NamingReadRequest,
    NamingRules as NamingRules,
    NamingSuggestRequest as NamingSuggestRequest,
    NamingSyllablesRequest as NamingSyllablesRequest,
    NavataraRequest as NavataraRequest,
    AayadiRequest as AayadiRequest,
    NasalInitial as NasalInitial,
    SuggestFilter as SuggestFilter,
    SyllablesOf as SyllablesOf,
    SyllablesOfNakshatra as SyllablesOfNakshatra,
    SyllablesOfPada as SyllablesOfPada,
    SyllablesOfRashi as SyllablesOfRashi,
    NadiDosha as NadiDosha,
    NameReduction as NameReduction,
    NameRules as NameRules,
    NameSounds as NameSounds,
    NatalPointGraha as NatalPointGraha,
    NatalPointLagna as NatalPointLagna,
    NatalPointMidheaven as NatalPointMidheaven,
    NativeAsked as NativeAsked,
    Nearness as Nearness,
    NightRule as NightRule,
    NinthBhava as NinthBhava,
    Nisarga as Nisarga,
    NishekaMandi as NishekaMandi,
    NishekaMonth as NishekaMonth,
    NishekaRules as NishekaRules,
    NodeSide as NodeSide,
    NonLatin as NonLatin,
    NoneAspects as NoneAspects,
    NumerologyRequest as NumerologyRequest,
    NumerologyRequestRules as NumerologyRequestRules,
    NumerologyRules as NumerologyRules,
    OccupiedBindus as OccupiedBindus,
    OfficeOrder as OfficeOrder,
    OfficeRules as OfficeRules,
    OrbModel as OrbModel,
    OrbModelByAspect as OrbModelByAspect,
    OrbModelLeo as OrbModelLeo,
    OrbModelMoieties as OrbModelMoieties,
    OutsideHalf as OutsideHalf,
    PakshiRequest as PakshiRequest,
    PakshiRules as PakshiRules,
    PakshiniNight as PakshiniNight,
    ParallelRequest as ParallelRequest,
    PartileWithin as PartileWithin,
    Partner as Partner,
    PartnerSynastry as PartnerSynastry,
    PerfectionRequest as PerfectionRequest,
    BaselinePeriod as BaselinePeriod,
    PeriodAsked as PeriodAsked,
    ConceptionPisces as ConceptionPisces,
    PiscesRising as PiscesRising,
    PlanRequest as PlanRequest,
    PointAsked as PointAsked,
    PoruthamRules as PoruthamRules,
    PranapadaHouseRules as PranapadaHouseRules,
    PranapadaRule as PranapadaRule,
    PrashnaRequest as PrashnaRequest,
    PrashnaRequestRules as PrashnaRequestRules,
    PrashnaRules as PrashnaRules,
    PrashnaTense as PrashnaTense,
    BirthPresentation as BirthPresentation,
    PresentationBy as PresentationBy,
    ProgressionRate as ProgressionRate,
    ProgressionsRequest as ProgressionsRequest,
    CalendarDay as CalendarDay,
    PublishedEntry as PublishedEntry,
    PublishedEntryAdd as PublishedEntryAdd,
    PublishedEntrySet as PublishedEntrySet,
    PublishedEntryWithdraw as PublishedEntryWithdraw,
    PublishedReasonsRequest as PublishedReasonsRequest,
    PublishedSet as PublishedSet,
    PurifyRequest as PurifyRequest,
    SensitivityRequest as SensitivityRequest,
    SensitivityDasha as SensitivityDasha,
    PurifyAs as PurifyAs,
    PrashnaQuestion as PrashnaQuestion,
    MuhurtaRanking as MuhurtaRanking,
    RasmiRules as RasmiRules,
    RateSpan as RateSpan,
    RayPlace as RayPlace,
    RectificationRequest as RectificationRequest,
    PurifierRules as PurifierRules,
    RectificationSpecies as RectificationSpecies,
    ResearchReferents as ResearchReferents,
    Relation as Relation,
    PakshiRelations as PakshiRelations,
    RemedyRequest as RemedyRequest,
    RemedyRules as RemedyRules,
    ResearchRequest as ResearchRequest,
    Residence as Residence,
    ResolveAsked as ResolveAsked,
    ReturnLongitude as ReturnLongitude,
    RikSource as RikSource,
    RisingTakes as RisingTakes,
    RisingVarga as RisingVarga,
    RogaReading as RogaReading,
    RuleDefinition as RuleDefinition,
    RuleGroup as RuleGroup,
    RuleOutcome as RuleOutcome,
    RuleOutcomeEffect as RuleOutcomeEffect,
    RuleOutcomeLifeClass as RuleOutcomeLifeClass,
    RuleOutcomeLifeSpan as RuleOutcomeLifeSpan,
    RuleReadings as RuleReadings,
    RuleRequest as RuleRequest,
    RuleSource as RuleSource,
    SadeSatiRequest as SadeSatiRequest,
    SahamFriendship as SahamFriendship,
    SahamNatures as SahamNatures,
    SankalpaRequest as SankalpaRequest,
    SapindanaAt as SapindanaAt,
    SarvatobhadraMotion as SarvatobhadraMotion,
    SarvatobhadraRequest as SarvatobhadraRequest,
    SarvatobhadraRules as SarvatobhadraRules,
    SaturnAmongThem as SaturnAmongThem,
    SaturnTerm as SaturnTerm,
    ScaleRequest as ScaleRequest,
    Scope as Scope,
    ScoreRule as ScoreRule,
    SeedOverflow as SeedOverflow,
    SettingPart as SettingPart,
    Severity as Severity,
    SeverityCountBased as SeverityCountBased,
    SeverityFixed as SeverityFixed,
    SeverityHouseWeighted as SeverityHouseWeighted,
    SeverityKootShortfall as SeverityKootShortfall,
    SeverityPlanetStrengthInverse as SeverityPlanetStrengthInverse,
    ShantiRules as ShantiRules,
    ShippedRules as ShippedRules,
    SiegeWithin as SiegeWithin,
    VedhaSight as VedhaSight,
    SignMeasures as SignMeasures,
    Snapshot as Snapshot,
    SnapshotClock as SnapshotClock,
    SnapshotSunrise as SnapshotSunrise,
    StudyKind as StudyKind,
    SubDegree as SubDegree,
    PakshiSubLengths as PakshiSubLengths,
    SunFallen as SunFallen,
    SunWithKetu as SunWithKetu,
    SvarodayaAsked as SvarodayaAsked,
    SynastryZodiac as SynastryZodiac,
    TambiraMover as TambiraMover,
    TermEntry as TermEntry,
    ThemePatch as ThemePatch,
    ThreePairsRules as ThreePairsRules,
    Thresholds as Thresholds,
    ThresholdsCustom as ThresholdsCustom,
    ThresholdsPtolemy as ThresholdsPtolemy,
    ThresholdsSuryaSiddhanta as ThresholdsSuryaSiddhanta,
    VarsheshaTied as VarsheshaTied,
    Timing as Timing,
    TimingRule as TimingRule,
    TithiPraveshaRequest as TithiPraveshaRequest,
    TithiRule as TithiRule,
    TwoSignStar as TwoSignStar,
    UnaDay as UnaDay,
    Unit as Unit,
    Upanayana as Upanayana,
    VarshaRequestDashas as VarshaRequestDashas,
    VarshaRequestMatters as VarshaRequestMatters,
    VarshaRequestSahams as VarshaRequestSahams,
    VarshphalRows as VarshphalRows,
    VashyaPoints as VashyaPoints,
    VedhaMotion as VedhaMotion,
    VenusPlace as VenusPlace,
    ChakraVowel as ChakraVowel,
    WeaknessRules as WeaknessRules,
    Window as Window,
    WindowDayMuhurta as WindowDayMuhurta,
    WindowMoonrise as WindowMoonrise,
    WindowNightMuhurta as WindowNightMuhurta,
    WindowNishitha as WindowNishitha,
    WindowPart as WindowPart,
    WindowPradosha as WindowPradosha,
    WindowSunrise as WindowSunrise,
    WindowSunset as WindowSunset,
    YearClock as YearClock,
    YearLength as YearLength,
    YearMeasure as YearMeasure,
    YearsRectification as YearsRectification,
    ZoneSpecFixed as ZoneSpecFixed,
    ZoneSpecIana as ZoneSpecIana,
    ZoneSpecLocalMean as ZoneSpecLocalMean,
    FestivalMeta as FestivalMeta,
    FestivalRequest as FestivalRequest,
    FestivalGroup as FestivalGroup,
    MetaFilter as MetaFilter,
    MetaPatch as MetaPatch,
    DayOrder as DayOrder,
    Significance as Significance,
    SignificanceMark as SignificanceMark,
    VrataFast as VrataFast,
    FastEnd as FastEnd,
    FastStart as FastStart,
    PackRequest as PackRequest,
    SubjectTo as SubjectTo,
    FestivalRules as FestivalRules,
    FestivalRuleItem as FestivalRuleItem,
    SaitRule as SaitRule,
    EkadashiRule as EkadashiRule,
    EkadashiDecision as EkadashiDecision,
    Anniversary as Anniversary,
    FollowingRule as FollowingRule,
    DatedRule as DatedRule,
    FestivalRule as FestivalRule,
    SaitChoice as SaitChoice,
    SaitRising as SaitRising,
    SaitWindowRule as SaitWindowRule,
    MahadvadashiRule as MahadvadashiRule,
    ParanaRule as ParanaRule,
    EkadashiTable as EkadashiTable,
    EkadashiVedha as EkadashiVedha,
    InSamsarpa as InSamsarpa,
    JanmaOptions as JanmaOptions,
    AnniversaryKind as AnniversaryKind,
    Origin as Origin,
    OriginInstant as OriginInstant,
    OriginDate as OriginDate,
    OriginLunar as OriginLunar,
    DatedRuleCivilDate as DatedRuleCivilDate,
    DatedRuleCivilWeekday as DatedRuleCivilWeekday,
    DatedRuleEaster as DatedRuleEaster,
    DatedRuleNakshatraInMonth as DatedRuleNakshatraInMonth,
    DatedRuleSunEnters as DatedRuleSunEnters,
    DatedRuleTithiInMonth as DatedRuleTithiInMonth,
    Guard as Guard,
    InAdhika as InAdhika,
    InMonth as InMonth,
    Barred as Barred,
    BarredFrom as BarredFrom,
    BarredWith as BarredWith,
    FestivalChoice as FestivalChoice,
    VrataParana as VrataParana,
    VrataParanaTithiEnd as VrataParanaTithiEnd,
    VrataParanaWithin as VrataParanaWithin,
    VrataParanaSunrise as VrataParanaSunrise,
    VrataParanaAfterWindow as VrataParanaAfterWindow,
    VrataParanaNextTithi as VrataParanaNextTithi,
    VrataParanaAfterRite as VrataParanaAfterRite,
    RisingOf as RisingOf,
    SaitAvoid as SaitAvoid,
    SaitAvoidTithiStart as SaitAvoidTithiStart,
    SaitAvoidNakshatra as SaitAvoidNakshatra,
    SaitAvoidYoga as SaitAvoidYoga,
    SaitAvoidKaala as SaitAvoidKaala,
    SaitAvoidVishti as SaitAvoidVishti,
    SaitWindow as SaitWindow,
    SaitWindowGhatis as SaitWindowGhatis,
    SaitWindowDayMuhurta as SaitWindowDayMuhurta,
    SaitWindowPart as SaitWindowPart,
    SaitWindowPradosha as SaitWindowPradosha,
    SaitWindowNightMuhurta as SaitWindowNightMuhurta,
    NakshatraJoining as NakshatraJoining,
    TrisprishaAt as TrisprishaAt,
    VyanjuliPast as VyanjuliPast,
    EkadashiKinds as EkadashiKinds,
    TithiHalf as TithiHalf,
    SkippedDay as SkippedDay,
    Computus as Computus,
    Predicate as Predicate,
    PredicateCase as PredicateCase,
    PredicateJoined as PredicateJoined,
    PredicateStands as PredicateStands,
    PredicateLasts as PredicateLasts,
    PredicateWholly as PredicateWholly,
    PredicateGreater as PredicateGreater,
    PredicateOnVara as PredicateOnVara,
    Portion as Portion,
    FestivalWhich as FestivalWhich,
    FestivalCase as FestivalCase,
    DayEdge as DayEdge,
    DayReckoning as DayReckoning,
    MuhurtaRequestRules as MuhurtaRequestRules,
    ActivityRules as ActivityRules,
    Bar as Bar,
    MuhurtaBaselineEvent as MuhurtaBaselineEvent,
    DayRules as DayRules,
    Hours as Hours,
    GradedRashi as GradedRashi,
    MonthRule as MonthRule,
    MonthRuleAny as MonthRuleAny,
    MonthRuleLunar as MonthRuleLunar,
    MonthRuleSolar as MonthRuleSolar,
    NakshatraPada as NakshatraPada,
    Shool as Shool,
    MuhurtaUnwanted as MuhurtaUnwanted,
    MuhurtaClauseKindTithi as MuhurtaClauseKindTithi,
    MuhurtaClauseKindNakshatra as MuhurtaClauseKindNakshatra,
    MuhurtaClauseKindYoga as MuhurtaClauseKindYoga,
    MuhurtaClauseKindKarana as MuhurtaClauseKindKarana,
    MuhurtaClauseKindVara as MuhurtaClauseKindVara,
    MuhurtaClauseKindMonth as MuhurtaClauseKindMonth,
    MuhurtaClauseKindSolarMonth as MuhurtaClauseKindSolarMonth,
    MuhurtaClauseKindLagna as MuhurtaClauseKindLagna,
    MuhurtaClauseKindPada as MuhurtaClauseKindPada,
    MuhurtaClauseKindKaala as MuhurtaClauseKindKaala,
    MuhurtaClauseKindChoghadiya as MuhurtaClauseKindChoghadiya,
    MuhurtaClauseKindAbhijit as MuhurtaClauseKindAbhijit,
    MuhurtaClauseKindMuhurtaYoga as MuhurtaClauseKindMuhurtaYoga,
    MuhurtaClauseKindTarabala as MuhurtaClauseKindTarabala,
    MuhurtaClauseKindGhata as MuhurtaClauseKindGhata,
    MuhurtaClauseKindAshubhaYoga as MuhurtaClauseKindAshubhaYoga,
    MuhurtaClauseKindChandrabala as MuhurtaClauseKindChandrabala,
    MuhurtaClauseKindKartari as MuhurtaClauseKindKartari,
    MuhurtaClauseKindMoonInDusthana as MuhurtaClauseKindMoonInDusthana,
    MuhurtaClauseKindMoonJoined as MuhurtaClauseKindMoonJoined,
    MuhurtaClauseKindVenusInSixth as MuhurtaClauseKindVenusInSixth,
    MuhurtaClauseKindMarsInEighth as MuhurtaClauseKindMarsInEighth,
    MuhurtaClauseKindAshtamaLagna as MuhurtaClauseKindAshtamaLagna,
    MuhurtaClauseKindKunavamsa as MuhurtaClauseKindKunavamsa,
    MuhurtaClauseKindPanchakaRemainder as MuhurtaClauseKindPanchakaRemainder,
    MuhurtaClauseKindLagnaTyajya as MuhurtaClauseKindLagnaTyajya,
    MuhurtaClauseKindSeventhOccupied as MuhurtaClauseKindSeventhOccupied,
    MuhurtaClauseKindMaleficInLagna as MuhurtaClauseKindMaleficInLagna,
    MuhurtaClauseKindBeneficInLagna as MuhurtaClauseKindBeneficInLagna,
    MuhurtaClauseKindExaltedInLagna as MuhurtaClauseKindExaltedInLagna,
    MuhurtaClauseKindLuminaryInEleventh as MuhurtaClauseKindLuminaryInEleventh,
    MuhurtaClauseKindKendraBenefics as MuhurtaClauseKindKendraBenefics,
    MuhurtaClauseKindUnwantedPlacement as MuhurtaClauseKindUnwantedPlacement,
    MuhurtaClauseKindVarjyam as MuhurtaClauseKindVarjyam,
    MuhurtaClauseKindVrishaVastu as MuhurtaClauseKindVrishaVastu,
    MuhurtaClauseKindPradosha as MuhurtaClauseKindPradosha,
    ChandraBala as ChandraBala,
    GradedKarana as GradedKarana,
    GradedNakshatra as GradedNakshatra,
    GradedTithi as GradedTithi,
    GradedVara as GradedVara,
    GradedYoga as GradedYoga,
    MuhurtaGrade as MuhurtaGrade,
    GradedMasa as GradedMasa,
    MonthWithSun as MonthWithSun,
    GhataRow as GhataRow,
    Tara as Tara,
    AayadiSystem as AayadiSystem,
    ManasaraMeasure as ManasaraMeasure,
    PlaceKind as PlaceKind,
    SearchFocus as SearchFocus,
    FestivalNames as FestivalNames,
    FestivalObserver as FestivalObserver,
    Variant as Variant,
    RenderRequest as RenderRequest,
    PlanItem as PlanItem,
    FramePositionsRequest as FramePositionsRequest,
    FrameAsked as FrameAsked,
    Corrections as Corrections,
    Zodiac as Zodiac,
    ZodiacTropical as ZodiacTropical,
    ZodiacSidereal as ZodiacSidereal,
)
from .catalogue import (
    Colour,
    LifeArea,
    ScoreBand,
    VastuYoni,
    VyayaKind,
    FestivalKind,
    FastKind,
    HolidayScope,
    Tradition,
    DigestSpan,
    Catalogued,
    AgniVasa,
    AshubhaYoga,
    AvasthaCheshta,
    BhadraVasa,
    DayMarker,
    ShivaVasa,
    Member,
    AvasthaSayanadi,
    Ayana,
    Ayanamsha,
    Balance,
    Ekadhipatya,
    Shodhana,
    TajikaDrishti,
    TajikaYoga,
    YearYoga,
    Saham,
    SahamStrong,
    SahamWeak,
    HarshaGrade,
    TajikaRelation,
    VashyaRelation,
    YoniRelation,
    MaitriRelation,
    BhakootDosha,
    DhinamRule,
    Rajju,
    DoshaSystem,
    MatchRole,
    NameVarga,
    VargaRelation,
    Affliction,
    Vaiseshikamsa,
    TibetanAnimal,
    TibetanElement,
    DashaPhase,
    Nature,
    BrahmaRule,
    BrahmaOutcome,
    ChainEnd,
    ChosenBy,
    Signification,
    GocharFrom,
    NodeVedha,
    NodeObstruction,
    GocharVerdict,
    Fruition,
    AshtakavargaGoodFrom,
    KakshyaLord,
    SarvaStanding,
    HitKind,
    Motion,
    WesternAspect,
    AspectPhase,
    MoonPhase,
    Reckoning,
    Sect,
    SectRule,
    Terms,
    Triplicities,
    Accident,
    Partile,
    Siege,
    PlaceReading,
    FortuneRule,
    Lot,
    PtolemaicAspect,
    RadicalGround,
    ApplicationKind,
    ImpedimentKind,
    BirthEclipse,
    Way,
    VarsheshaChosen,
    VimshopakaScoring,
    Body,
    Calendar,
    Centre,
    ChartKind,
    ChartLayout,
    ChartFrame,
    Choghadiya,
    Gowri,
    Vela,
    DashaSystem,
    DayPart,
    Direction,
    Ephemeris,
    Graha,
    HouseSystem,
    Kaala,
    Karana,
    Leap,
    Lilith,
    LunarMonth,
    Masa,
    MonthKind,
    MuhurtaYoga,
    Sunrises,
    Nakshatra,
    Paksha,
    Panchaka,
    Rashi,
    Tithi,
    MuhurtaRite,
    PanchangaTerm,
    PeriodNature,
    SaturnSpell,
    NakshatraSymbol,
    RuleBasis,
    AvasthaBaladi,
    AvasthaDeeptadi,
    AvasthaJagradadi,
    AvasthaLajjitadi,
    Burning,
    Dignity,
    Point,
    Quadrant,
    Relationship,
    Vara,
    Varga,
    Strength,
    Yoga,
    Coordinates,
    Era,
    Overflow,
    Resolution,
    Scale,
    Status,
    TimeScale,
    ZoneKind,
    Astronomy,
    Chosen,
    DayState,
    DeltaTBand,
    DeltaTSource,
    Detail,
    DistanceUnit,
    Dst,
    Equinox,
    GhatiReckoning,
    HoraReckoning,
    Kind,
    PolarDayPolicy,
    PolarKind,
    ProviderCode,
    Reading,
    SpeedModel,
    Sunrise,
    YogaCause,
    ZoneEra,
    ZoneSource,
    ZoneWarning,
    Auspiciousness,
    AyanamshaCategory,
    BalaScheme,
    BodyClass,
    CharaKaraka,
    DashaFamily,
    Degeneracy,
    Deity,
    Gana,
    Gender,
    Guna,
    Koota,
    Modality,
    MuhurtaName,
    MuhurtaNature,
    Nadi,
    Parity,
    Paya,
    PointFamily,
    Rising,
    Ritu,
    RulerDayRule,
    RulerText,
    Samvatsara,
    Sex,
    BlackoutKind,
    LunarEclipseKind,
    MundaneKind,
    SolarEclipseKind,
    Star,
    StarClass,
    State,
    Tatwa,
    Tridosha,
    TithiClass,
    Varna,
    YearOffice,
    Yoni,
)


# The standard conventions, zeroed as they cross. A consumer's positions
# request carries them only to fill the port's struct: the context states
# its own settings' conventions over them.
_STANDARD_CONVENTIONS = Conventions(delta_t_model=0, models=0, delta_t_seconds=0.0)

__all__ = [
    "tithi_month_number",
    "INTERNAL_CODE",
    "InternalReport",
    "DigestSpan",
    "FeedForm",
    "decode_digest",
    "DigestRequest",
    "SentencesRequest",
    "SkyStateRequest",
    "SunCrossingsRequest",
    "LimbDetailsRequest",
    "DaySeriesRequest",
    "RangeSpansRequest",
    "RangeSpanKind",
    "FeedAlarm",
    "FeedHint",
    "FeedSelector",
    "SuppliedEvent",
    "NEPAL_OFFICIAL_PROFILE",
    "on_internal_error",
    "NepalOfficial",
    "SettingsQuery",
    "SettingsDiffQuery",
    "KnobSource",
    "EffectSize",
    "KnobChoice",
    "KnobExplained",
    "KnobValues",
    "SettingsExplained",
    "ConsumerProfile",
    "ProfileChecked",
    "KnobDifference",
    "SettingsDiff",
    "Coverage",
    "CoverageDate",
    "EphemerisSpan",
    "BikramSambatSpan",
    "HolidayYears",
    "Plugin",
    "nepal_official",
    "Air",
    "ChartTiming",
    "LocalDay",
    "PolarDay",
    "Altitude",
    "Engine",
    "Ayanamsha",
    "BlobError",
    "Abhijit",
    "Almanac",
    "AlmanacDay",
    "Bhava",
    "Body",
    "BuildInfo",
    "Calendar",
    "CalendarDate",
    "Centre",
    "Chart",
    "ChartBatch",
    "ChartKind",
    "Charts",
    "CivilDateTime",
    "CivilTime",
    "Context",
    "Coordinates",
    "DeltaT",
    "EphemerisProvider",
    "Ephemeris",
    "Era",
    "Error",
    "Frame",
    "FramePositionsRequest",
    "FrameAsked",
    "Corrections",
    "Zodiac",
    "ZodiacTropical",
    "ZodiacSidereal",
    "Hash",
    "InstallError",
    "IntlLoaded",
    "IntlRender",
    "MessagePart",
    "Latitude",
    "Longitude",
    "ChoghadiyaPeriod",
    "GowriPeriod",
    "VelaPeriod",
    "TimesUncertainty",
    "HeldYoga",
    "Hora",
    "Interval",
    "KaalaPeriod",
    "MoonEvent",
    "Month",
    "MonthMargin",
    "NewMoonMargin",
    "Muhurta",
    "Observer",
    "PlacedGraha",
    "LilithPosition",
    "Placement",
    "PositionAnswer",
    "PositionQuery",
    "Positions",
    "Span",
    "Sunrises",
    "Resolution",
    "Scale",
    "Detail",
    "RecordName",
    "Overflow",
    "DateSpan",
    "ChangePoint",
    "ChangePoints",
    "TithiEnd",
    "DayCell",
    "DayCells",
    "NextOccurrence",
    "OccurrenceDay",
    "OccurrenceYear",
    "Occurrences",
    "DaySentence",
    "DaySentences",
    "ChangePackInfo",
    "SunrisePackInfo",
    "ZoneDatabase",
    "Status",
    "Teistro",
    "TeistroError",
    "TimeConversion",
    "TimeScale",
    "ZoneKind",
    "ZoneResolution",
    "ZoneSpec",
    "Cell",
    "PREBUILT_VERSION",
    "at",
    "date",
    "fixed_zone",
    "host_platform",
    "iana_zone",
    "install",
    "installed_library",
    "intl",
    "library_file_name",
    "local_mean_zone",
    "message_parts",
    "message_warnings",
    "refuse_build",
    "when_unknown",
    # The divisional charts: the catalogue member a caller names and the
    # three shapes a chart's `vargas` answers with.
    "Varga",
    # Chart geometry: the layouts a chart is drawn in, what a drawing counts
    # its houses from, and what a drawing is.
    "ChartLayout",
    "ChartFrame",
    "Drawing",
    "DrawingAsk",
    "LayoutRow",
    "PlanItem",
    "PlanRequest",
    "Plans",
    "RuleRequest",
    "AyurdayaRules",
    "RasmiRules",
    "ChakrayusRules",
    "AshtakavargaAyusRules",
    "ThreePairsRules",
    "RulesReading",
    "ShippedRules",
    "ShippedTheme",
    "Theme",
    "ThemeContent",
    "ThemeRecord",
    "ThemeStyle",
    "DrawnCell",
    "DrawnMark",
    "LayoutHub",
    "Outline",
    "UnitPoint",
    "LineSegment",
    "QuadSegment",
    "ArcSegment",
    "DerivedPoint",
    "Drishti",
    "SphutaDrishti",
    "RashiDrishti",
    # The dashas: the system a caller names and what a chart answers with.
    "Balance",
    "Dasha",
    "DashaBalance",
    "DashaPeriod",
    "DashaSystem",
    "Nakshatra",
    "Rashi",
    "WrittenBalance",
    # The Ashtakavarga: what a chart answers with, and the two readings.
    "Ashtakavarga",
    "GrahaAshtakavarga",
    "Ekadhipatya",
    "Shodhana",
    # The Bhava bala: what a chart answers with.
    "BhavaBala",
    "BhavaStrength",
    # The Shadbala: what a chart answers with.
    "GrahaShadbala",
    "KaalaBala",
    "Shadbala",
    "SthanaBala",
    # The dasha phala: what a chart answers with, and where a dasha's effects come.
    "DashaPhalaReading",
    "DashaPhase",
    "GrahaDashaPhala",
    "Karakamsha",
    "Brahma",
    "BrahmaRule",
    "BrahmaOutcome",
    "JaiminiReading",
    "SthiraKaraka",
    "KarakaBhava",
    "ChosenBy",
    "Signification",
    # A number or an amount in words.
    "ClockTime",
    "DateStyle",
    "DateTextRequest",
    "TimeStyle",
    "InWordsRequest",
    "TimeTextRequest",
    "LexiconRequest",
    "LookupRequest",
    "DatesRequest",
    "ClaimsRequest",
    "IssueRequest",
    "Receipt",
    "ReceiptProvider",
    "SettingsSnapshot",
    "WordsAmount",
    "WordsAmountValue",
    "WordsDigits",
    "WordsGrouping",
    "WordsRounding",
    "WordsStyle",
    "CivilPart",
    "CivilText",
    # A locale's names, and the members a text may name.
    "LexiconForm",
    "LexiconEntry",
    "Lexicon",
    "LookupCandidate",
    "LookupMatch",
    "Lookup",
    # The dates a text names.
    "DateReading",
    "FoundDate",
    "FoundDates",
    # What a text claims of the time, checked.
    "VerifyArea",
    "Claim",
    "Claims",
    "ClaimsAnswer",
    "Issued",
    "ReceiptSide",
    "ReceiptMove",
    "NotRerunReason",
    "ReceiptCheck",
    # The finders.
    "ElectRequest",
    "ObservanceRequest",
    "PeopleRequest",
    "ObservanceTradition",
    "ObservanceReckoning",
    "PeoplePerson",
    "DossierNames",
    "FinderAnswer",
    "InWords",
    "AmountInWords",
    # The transit hit list, and its names.
    "HitRequest",
    "returns_request",
    "Hit",
    "NatalPoint",
    "SignIngress",
    "NakshatraIngress",
    "Station",
    "AspectHit",
    "VargaIngress",
    "LunarPhase",
    "PhaseReturn",
    "SolarEclipseHit",
    "LunarEclipseHit",
    "HitEvent",
    "HitKind",
    "MoonPhase",
    "Motion",
    "WesternAspect",
    "AspectPhase",
    # Sade Sati: Saturn's spells from the natal Moon, and its names.
    "SadeSatiRequest",
    "SadeSatiReport",
    "SadeSati",
    "SadeSatiSpell",
    "SadeSatiVisit",
    "Reckoning",
    # KP: a chart read as the KP Readers read it.
    "KpRequest",
    "KpReading",
    # The essential dignities, and the sect they are read in.
    "DignityRequest",
    "DignityRules",
    "DignityScores",
    "Dignities",
    "Dispositions",
    "DispositorChain",
    "DispositorEnd",
    "ChainEnd",
    "AppliedDignityRules",
    "EssentialDignity",
    "PlanetDignity",
    "DignityKind",
    "Reception",
    # Lilly's accidental fortitudes beside them.
    "FortitudeRequest",
    "AccidentalRules",
    "AccidentalScores",
    "AccidentalSky",
    "AccidentLine",
    "PlanetAccidents",
    "Fortitudes",
    "AlmutenRules",
    "AlmutenTotal",
    "Almuten",
    "Almutens",
    "Sect",
    "SectRule",
    "Terms",
    "Triplicities",
    "Accident",
    "Partile",
    "Siege",
    "PlaceReading",
    "FortuneRule",
    # Valens's lots.
    "LotRequest",
    "LotRules",
    "LotPlace",
    "PlacedLot",
    "Lots",
    "Lot",
    # Lilly's considerations before judgement.
    "ConsiderationRequest",
    "ConsiderationRules",
    "Perfection",
    "MoonCourse",
    "Radicality",
    "AscendantClause",
    "MoonClause",
    "SeventhClause",
    "Considerations",
    "PtolemaicAspect",
    "RadicalGround",
    # Lilly's perfection between two significators.
    "PerfectionRequest",
    "PerfectionRuleRequest",
    "PerfectionRules",
    "Application",
    "Separation",
    "Impediment",
    "Translation",
    "ContactAhead",
    "Collection",
    "SignificatorPlace",
    "Ways",
    "Matter",
    "ApplicationKind",
    "ImpedimentKind",
    "Way",
    # Leo's progressions and directions.
    "ProgressionsRequest",
    "ProgressionContacts",
    "Progressions",
    "Progressed",
    "ProgressedAngles",
    "ProgressedPlanet",
    "Directed",
    "DirectedPlanet",
    "ProgressedContact",
    "ProgressedParallel",
    "MutualContact",
    # The Western aspects.
    "WesternAspectRequest",
    "WesternConfigurationRequest",
    "WesternConfigurationKind",
    "WesternConfiguration",
    "WesternAspectRow",
    "Declinations",
    "Declined",
    "ParallelRequest",
    "ParallelRow",
    "Antiscia",
    "AntisciaRequest",
    "Antiscion",
    "AntiscionRow",
    "Composite",
    "CompositePlanet",
    "CuspAntiscion",
    "DavisonBirth",
    "MidpointRequest",
    "WesternHousePlacement",
    "HarmonicChart",
    "HarmonicPlaced",
    "HarmonicPoint",
    "HarmonicRequest",
    "HarmonicRow",
    "WesternHouseRequest",
    "WesternHouses",
    "MatchingRequest",
    "KootaRules",
    "BhakootExceptions",
    "VarnaKoota",
    "VashyaKoota",
    "TaraKoota",
    "YoniKoota",
    "MaitriKoota",
    "GanaKoota",
    "BhakootKoota",
    "NadiKoota",
    "KootaReading",
    "KootaRow",
    "AshtaKoota",
    "PoruthamRules",
    "DhinamPorutham",
    "GanamPorutham",
    "MahendraPorutham",
    "DeerghaPorutham",
    "YoniPorutham",
    "RasiPorutham",
    "RasyadhipathiPorutham",
    "VasyamPorutham",
    "RajjuPorutham",
    "VedhaiPorutham",
    "PoruthamReading",
    "PoruthamRow",
    "PoruthamException",
    "Porutham",
    "NameRules",
    "NaamRules",
    "NameSyllable",
    "Avakahada",
    "BirthSyllable",
    "Moment",
    "MoonStay",
    "RisingSign",
    "MomentEclipse",
    "BirthEclipse",
    "VargaKoota",
    "NaamMilan",
    "NumerologyRules",
    "NumerologyRequestRules",
    "Reduction",
    "NumerologyLetter",
    "WordNumber",
    "NameNumber",
    "BirthNumber",
    "ChaldeanDate",
    "BaselineNumerology",
    "NumerologyProfile",
    "NavataraRow",
    "SpecialStar",
    "Aayadi",
    "AayadiReckoned",
    "AayadiClause",
    "AayadiQuantity",
    "AayadiMeasure",
    "AayadiClauseKey",
    "AayadiUnjudged",
    "NamingArea",
    "Birth",
    "Book",
    "BookName",
    "NameClause",
    "FinalA",
    "GrhyaSutra",
    "NamingRules",
    "NasalInitial",
    "SuggestFilter",
    "SyllablesOf",
    "SyllablesOfNakshatra",
    "SyllablesOfPada",
    "SyllablesOfRashi",
    "InitialBy",
    "ClauseSource",
    "NameInitial",
    "PadaSyllable",
    "NameClauseRow",
    "NameClauses",
    "SpelledName",
    "NameReading",
    "NameRefusal",
    "NameRead",
    "NameCheck",
    "NameChecked",
    "Names",
    "RefusedName",
    "LoadedBook",
    "Suggested",
    "Suggestions",
    "KujaRules",
    "KujaReading",
    "KujaSide",
    "KujaLifts",
    "KujaLiftRules",
    "Kuja",
    "MarriageDosha",
    "MidpointRow",
    "SynastryMidpointRow",
    "SynastryPartner",
    "SynastryParallelRow",
    "SynastryRequest",
    "SynastryRow",
    "MuhurtaRequest",
    "MuhurtaNative",
    "MuhurtaAnswer",
    "MuhurtaReason",
    "MuhurtaReasonLine",
    "MuhurtaReasons",
    "MuhurtaWindow",
    "MuhurtaClause",
    "MuhurtaClauseKind",
    "MUHURTA_CLAUSES",
    "MuhurtaScore",
    "MuhurtaFactor",
    "MuhurtaUnjudged",
    "MuhurtaPada",
    "FestivalPack",
    "FestivalKind",
    "FestivalMeta",
    "FestivalRequest",
    "FestivalGroup",
    "MetaFilter",
    "MetaPatch",
    "DayOrder",
    "Significance",
    "SignificanceMark",
    "VrataFast",
    "FastEnd",
    "FastStart",
    "FastKind",
    "Holiday",
    "HolidayChange",
    "HolidayDocument",
    "HolidayNotice",
    "HolidayRun",
    "HolidayScope",
    "KeptHoliday",
    "PackRequest",
    "SubjectTo",
    "Tradition",
    "DatedObservance",
    "AnniversaryDay",
    "AnniversaryDayRule",
    "AnniversaryOrigin",
    "FestivalAnswer",
    "GroupSpan",
    "GroupMember",
    "GroupDay",
    "FestivalSait",
    "FestivalMoonrise",
    "Malamasa",
    "MalamasaClause",
    "FestivalSaitCandidate",
    "Published",
    "PublishedAdded",
    "PublishedApplied",
    "PublishedCause",
    "PublishedChangeTried",
    "PublishedReason",
    "PublishedReasons",
    "ReckonedPlace",
    "PublishedUnplaced",
    "ChartDisagreements",
    "ComparedBirth",
    "DashaDisagreement",
    "DayDisagreement",
    "DayDisagreements",
    "GrahaDisagreement",
    "LagnaDisagreement",
    "MoonStar",
    "NakshatraDisagreement",
    "RunningLord",
    "SignPlacement",
    "YogaDisagreement",
    "Disagreements",
    "EkadashiDisagreement",
    "FestivalDisagreement",
    "FestivalDisagreements",
    "DisagreementReason",
    "LimbChange",
    "LimbDisagreement",
    "MonthDisagreement",
    "ReckonedLimb",
    "ReckonedMonth",
    "FestivalObservance",
    "FestivalExtent",
    "FestivalDecided",
    "FestivalUnjudged",
    "EkadashiFast",
    "JoinedNakshatra",
    "Mahadvadashi",
    "MahadvadashiKind",
    "NakshatraBar",
    "Parana",
    "ParanaBarred",
    "ParanaKept",
    "ParanaWindow",
    "FestivalWindow",
    "VrataReading",
    "VrataParanaTime",
    "LunarYears",
    "Sankalpa",
    "SankalpaAnswer",
    "SankalpaWords",
    "SankalpaWordsAnswer",
    "SankalpaWordsRequest",
    "SankalpaFor",
    "Pitris",
    "BandWords",
    "BandRequest",
    "BandRow",
    "BhakootStanding",
    "Clears",
    "GunaBand",
    "GunaBands",
    "AshauchSex",
    "AshauchKind",
    "AshauchRelation",
    "Nearness",
    "NightRule",
    "AshauchLength",
    "Deceased",
    "AshauchEvent",
    "AshauchRunning",
    "AshauchRequest",
    "KinQuery",
    "RiteQuery",
    "DeathTimeQuery",
    "SkyViewRequest",
    "AlmanacSkyPoseRequest",
    "LimbAnglesRequest",
    "BlackoutsRequest",
    "DevicePose",
    "HorizonSample",
    "HouseholdQuery",
    "KinAsked",
    "KinTable",
    "AshauchRiteAsked",
    "AshauchRiteTable",
    "DeathTimeTable",
    "Household",
    "KinObserver",
    "KinStep",
    "KinRow",
    "AshauchRite",
    "AshauchRiteRow",
    "HouseholdEvent",
    "HouseholdObserver",
    "KinKeeps",
    "RiteBeginning",
    "RiteVerdict",
    "HouseholdTie",
    "AshauchRelationRow",
    "AshauchMark",
    "AshauchBand",
    "AshauchLossRow",
    "AshauchLateRow",
    "AshauchOverlap",
    "AshauchTable",
    "AshauchTradition",
    "AshauchDayOneBy",
    "AshauchClause",
    "AshauchOverlapped",
    "Ashauch",
    "AshauchAnswer",
    "HouseholdPeriods",
    "HouseholdAshauch",
    "HouseholdAnswer",
    "KinDegree",
    "Kin",
    "AshauchRiteAnswer",
    "DeathInstant",
    "DeathRite",
    "DeathTime",
    "DeathTimeAnswer",
    "EclipticPoint",
    "GrahaSky",
    "HorizonPoint",
    "SkyView",
    "SkyViewAnswer",
    "StarSky",
    "ScreenPlacement",
    "SkyScreen",
    "SkyPose",
    "SkyPoseAnswer",
    "LimbAngles",
    "LimbAnglesAnswer",
    "Blackout",
    "BlackoutsAnswer",
    "FirstAbdika",
    "FirstYearAdhika",
    "SapindanaAt",
    "UnaDay",
    "FirstYearRequest",
    "Rite",
    "RiteForm",
    "UnaBar",
    "FirstYearRite",
    "FirstYearSchedule",
    "FirstYearAnswer",
    "Eclipses",
    "EclipsesFound",
    "LunarEclipseHere",
    "SolarEclipseHere",
    "LunarEclipse",
    "LunarContacts",
    "SolarEclipse",
    "EclipsePoint",
    "EclipseMoment",
    "EclipseSeen",
    "SeenAt",
    "SolarSeenMaximum",
    "LunarSeenMaximum",
    "LunarEclipseView",
    "SolarEclipseView",
    "LunarYear",
    "JovianYear",
    "YearRuler",
    "RulerReading",
    "NepalSambatDates",
    "DaySkies",
    "DaySky",
    "BodySky",
    "SkyPoint",
    "MoonShape",
    "NepalSambatDate",
    "TaraReading",
    "ClosedDay",
    "TithiClause",
    "NakshatraClause",
    "YogaClause",
    "KaranaClause",
    "VaraClause",
    "MonthClause",
    "SolarMonthClause",
    "LagnaClause",
    "PadaClause",
    "KaalaClause",
    "ChoghadiyaClause",
    "AbhijitClause",
    "MuhurtaYogaClause",
    "TarabalaClause",
    "ChandrabalaClause",
    "KartariClause",
    "MoonInDusthanaClause",
    "MoonJoinedClause",
    "VenusInSixthClause",
    "MarsInEighthClause",
    "AshtamaLagnaClause",
    "KunavamsaClause",
    "PanchakaRemainderClause",
    "LagnaTyajyaClause",
    "SeventhOccupiedClause",
    "MaleficInLagnaClause",
    "BeneficInLagnaClause",
    "ExaltedInLagnaClause",
    "LuminaryInEleventhClause",
    "KendraBeneficsClause",
    "UnwantedPlacementClause",
    "VarjyamClause",
    "GhataClause",
    "AshubhaYogaClause",
    "VrishaVastuClause",
    "PradoshaClause",
    "Ghata",
    "MuhurtaActivity",
    "KpChart",
    "KpCusp",
    "KpPlanet",
    "KpLords",
    "KpLevel",
    "KpSpan",
    "KpSignificators",
    "KpHouseSignificators",
    "KpNodeAgency",
    "KpRuling",
    "KpRuler",
    "KpReason",
    "KpRejection",
    "KpRulingRules",
    # Prashna: the chart of a question's moment, read as the texts print it.
    "PrashnaRequest",
    "PrashnaQuestion",
    "PrashnaRules",
    "PrashnaRequestRules",
    "PrashnaTense",
    "PrashnaLink",
    "TriKala",
    "GrahaWeakness",
    "WeaknessRules",
    "SettingPart",
    "MoonScope",
    "GradedRule",
    "PrashnaGraded",
    "KamboolaGrade",
    "TajikaOffices",
    "OfficeRules",
    "OfficeOrder",
    "DrekkanaReading",
    "EnemySign",
    "HuddaTable",
    "PiscesRising",
    "RisingVarga",
    "TimingRule",
    "MookRule",
    "ScoreRule",
    "PrashnaMoonRules",
    "KshinaRule",
    "Prashna",
    "PrashnaVerdict",
    "PrashnaClause",
    "PrashnaTiming",
    "PrashnaMook",
    "PrashnaLinks",
    "AnnualStatesRead",
    "MoonWeakness",
    "PrashnaScore",
    "PrashnaFactor",
    # Remedies: whom to propitiate, why and how, and the chosen deity.
    "RemedyRequest",
    "RemedyRules",
    "FunctionalRules",
    "FunctionalScheme",
    "ShantiRules",
    "RikSource",
    "DevataRules",
    "SunWithKetu",
    "Remedies",
    "Functional",
    "FunctionalRow",
    "FunctionalClause",
    "Badhaka",
    "RemedySubjects",
    "RemedySubject",
    "AntardashaShanti",
    "DashaShanti",
    "Shanti",
    "IshtaDevatas",
    "AmatyaDevata",
    "AmatyaDevatas",
    "IshtaDevata",
    "Devotion",
    # The Sarvatobhadra chakra, gochar's second layer.
    "SarvatobhadraRequest",
    "SarvatobhadraRules",
    "NameSounds",
    "ChakraVowel",
    "VedhaMotion",
    "VedhaLine",
    "VedhaPoint",
    "Sarvatobhadra",
    "SarvatobhadraNative",
    "GrahaVedha",
    "ChakraPlace",
    "ChakraStar",
    "ChakraCell",
    "VedhaReach",
    "PointStrike",
    "PointVedha",
    # The tithi pravesha: each year's lunar-day birthday.
    "TithiPraveshaRequest",
    "TithiRule",
    "TithiPravesha",
    # The month's and the day's chart: the Sun a sign, or a degree, further.
    "MasaPraveshaRequest",
    "MasaPravesha",
    "MaseshaRules",
    "MonthBearers",
    "Masesha",
    "DayBearers",
    "Dinesha",
    "MoonState",
    "DayHouseClause",
    "DayLord",
    "DayClause",
    "DayHouse",
    "DayLordPlace",
    "DinaPhala",
    "MasaPhalaRules",
    "MonthHouseClause",
    "MonthLord",
    "MonthLordClause",
    "MonthHouse",
    "MonthLordPlace",
    "MasaPhala",
    "MasaDashaRules",
    "MasaDashaPeriod",
    "MasaDasha",
    # The dossier: a chart as text for a language model.
    "DossierRequest",
    "DossierSection",
    # Lal Kitab: the 1952 edition's teva, its reading and the 35-year cycle.
    "LalKitabRequest",
    "LalKitabCycle",
    "VarshphalRows",
    "LalKitab",
    "LalKitabReading",
    "LalKitabPlanet",
    "LalKitabOwner",
    "LalKitabCast",
    "LalKitabHouse",
    "LalKitabLook",
    "LalKitabMasnui",
    "LalKitabDebt",
    "LalKitabSeat",
    "PitriState",
    "LalKitabFlags",
    "LalKitabStart",
    "LalKitabPeriod",
    "LalKitabYear",
    # Pancha Pakshi: a native's bird over days at a place.
    "PakshiActivity",
    "PakshiBird",
    "PakshiBirdNative",
    "PakshiDay",
    "PakshiDays",
    "PakshiDayBounds",
    "PakshiReading",
    "PakshiRelation",
    "PakshiRules",
    "PakshiSpan",
    "PakshiStarNative",
    "PakshiSub",
    "PakshiYama",
    # Research: counts and permutation tests over a batch of births.
    "ResearchAdjusted",
    "ResearchBirth",
    "ResearchControl",
    "ResearchCountRow",
    "ResearchCounts",
    "ResearchDesign",
    "ResearchEffect",
    "ResearchEventTest",
    "ResearchReferents",
    "ResearchExpectation",
    "ResearchGroupCount",
    "ResearchGroupTest",
    "ResearchInterval",
    "ResearchPValue",
    "ResearchPooled",
    "ResearchReplicateTest",
    "ResearchRow",
    "ResearchSubject",
    "ResearchTested",
    "ResearchUnderAlpha",
    # Rectification: a chart read as a birth time to rectify.
    "RectificationRequest",
    "PurifyRequest",
    "SensitivityRequest",
    "SensitivityDasha",
    "PurifierRules",
    "RectificationSpecies",
    "GulikaExtension",
    "PurifyAs",
    "PranapadaRule",
    "GulikaAt",
    "ConceptionRules",
    "PranapadaHouseRules",
    "HouseCount",
    "NishekaRules",
    "NishekaMonth",
    "NishekaMandi",
    "NinthBhava",
    "SaturnTerm",
    "InvisibleHalf",
    "ConceptionMoonRules",
    "ConceptionCount",
    "ConceptionRising",
    "ConceptionPisces",
    "CircumstanceRequest",
    "BirthFacts",
    "BirthPresentation",
    "LampLevel",
    "AttendantFacts",
    "CircumstanceRules",
    "MoonSees",
    "SunFallen",
    "PresentationBy",
    "BetweenBy",
    "OutsideHalf",
    "BaselineRectificationRequest",
    "BirthTimeAccuracy",
    "NativeSex",
    "BaselineDashaRules",
    "DashaYearLength",
    "AfterCycle",
    "SeedOverflow",
    "AshtottariGrouping",
    "LifeEventKind",
    "DatePrecision",
    "EventConfidence",
    "Rectification",
    "Purified",
    "PurifierRun",
    "PurifierVerdict",
    "PurifierClause",
    "PurifierGrid",
    "Conception",
    "PranapadaHouse",
    "Nisheka",
    "NishekaCount",
    "NishekaPoints",
    "NishekaSpan",
    "MonthsBefore",
    "ConceptionMoon",
    "MoonCount",
    "Circumstance",
    "BirthSky",
    "FatherReading",
    "PresentationReading",
    "Lamp",
    "Attending",
    "CircumstanceWeight",
    "BaselineAnswer",
    "RankedCandidate",
    "StageOutcome",
    "StageNote",
    "TattvaSexNote",
    "ReportedTimeNote",
    "EventFitNote",
    "HeldOutEvent",
    "SvarodayaRequest",
    "SvarodayaAround",
    "Svarodaya",
    "SvarodayaRun",
    "Sensitivity",
    "SensitivityPada",
    "SignChange",
    "SignFact",
    "PadaChange",
    "PadaFact",
    "LordsChange",
    "LordsFact",
    "VargaLagna",
    "CuspSign",
    "RunningDasha",
    # Gochar: the transits read against a chart, and their names.
    "GocharRequest",
    "GocharReading",
    "RashifalRequest",
    "SaturnStanding",
    "RashifalEvent",
    "PeriodEvent",
    "RashiReading",
    "RashifalPanchanga",
    "RashifalPeriod",
    "KeyInfluence",
    "LuckyElements",
    "BaselineScore",
    "ReadingFact",
    "ReadingItem",
    "ReadingPart",
    "AreaReading",
    "ReadingPlan",
    "RashifalAnswer",
    "RashifalAnswers",
    "MundaneIngress",
    "MundaneChart",
    "RelocatedChart",
    "Relocation",
    "AstroLine",
    "Astrocartography",
    "RashifalSealed",
    "GocharReference",
    "GocharRules",
    "GrahaGochar",
    "Transit",
    "GocharFrom",
    "NodeVedha",
    "NodeObstruction",
    "GocharVerdict",
    "LifeArea",
    "Colour",
    "ScoreBand",
    "Fruition",
    "AshtakavargaTransit",
    "Kakshya",
    "AshtakavargaGoodFrom",
    "KakshyaLord",
    "SarvaStanding",
    "Nature",
    # The Vaiseshikamsa: what a chart answers with, and its names.
    "GrahaVaiseshikamsa",
    "Vaiseshikamsa",
    "VaiseshikamsaReading",
    "VaiseshikamsaStanding",
    # The Vimshopaka: what a chart answers with, and the two scorings.
    "GrahaVimshopaka",
    "Vimshopaka",
    "VimshopakaScoring",
    "AvasthaBaladi",
    "AvasthaCheshta",
    "AvasthaDeeptadi",
    "AvasthaSayanadi",
    "AvasthaJagradadi",
    "AvasthaLajjitadi",
    "Burning",
    "Combustion",
    "Dignity",
    "Friendship",
    "GrahaState",
    "DashaDefinition",
    "AnnualChart",
    "Bala",
    "Muntha",
    "OfficeBearers",
    "Pravesha",
    "VarshaPlace",
    "TajikaDrishti",
    "TajikaPair",
    "TajikaYoga",
    "VarsheshaChosen",
    "VarsheshaRules",
    "YearClaim",
    "YearLord",
    "VarshaRequest",
    "YearYoga",
    "Affliction",
    "Afflictions",
    "DrishtiRules",
    "HeldYearYoga",
    "TajikaBetween",
    "TajikaMatter",
    "YogaRules",
    "Saham",
    "SahamRules",
    "TajikaSaham",
    "SahamStrong",
    "SahamWeak",
    "SahamSeven",
    "SahamStrengthReadings",
    "HarshaGrade",
    "VashyaRelation",
    "YoniRelation",
    "MaitriRelation",
    "BhakootDosha",
    "DhinamRule",
    "Rajju",
    "DoshaSystem",
    "MatchRole",
    "NameVarga",
    "VargaRelation",
    "HarshaRules",
    "HarshaBala",
    "TajikaRelation",
    "AnnualDasha",
    "AnnualDashaRules",
    "BalanceMeasure",
    "BirthPeriod",
    "AnnualDashaShare",
    "DashaRing",
    "YearOfDays",
    "RashiDashaDefinition",
    "UduDashaDefinition",
    "UduCount",
    "DashaLord",
    "Sayanadi",
    "Lajjitadi",
    "Quadrant",
    "Relationship",
    "ServiceBhava",
    "War",
    "EdgeDistance",
    "Strength",
    "VargaChart",
    "VargaPlacement",
    "PlacedInVarga",
    "Astronomy",
    "Chosen",
    "DayState",
    "DeltaTBand",
    "DeltaTSource",
    "DistanceUnit",
    "Dst",
    "Equinox",
    "GhatiReckoning",
    "HoraReckoning",
    "Kind",
    "PolarDayPolicy",
    "PolarKind",
    "ProviderCode",
    "Reading",
    "SpeedModel",
    "Sunrise",
    "YogaCause",
    "ZoneEra",
    "ZoneSource",
    "ZoneWarning",
    "Auspiciousness",
    "Ayana",
    "AyanamshaCategory",
    "BalaScheme",
    "BodyClass",
    "CharaKaraka",
    "Choghadiya",
    "Gowri",
    "Vela",
    "DashaFamily",
    "DayPart",
    "Degeneracy",
    "Deity",
    "AgniVasa",
    "AshubhaYoga",
    "BhadraVasa",
    "DayMarker",
    "ShivaVasa",
    "Direction",
    "Gana",
    "Gender",
    "Graha",
    "Guna",
    "HouseSystem",
    "Kaala",
    "Karana",
    "Koota",
    "Leap",
    "Lilith",
    "LunarMonth",
    "Masa",
    "Modality",
    "MonthKind",
    "GhatiPala",
    "MuhurtaName",
    "MuhurtaNature",
    "MuhurtaYoga",
    "Nadi",
    "Paya",
    "Paksha",
    "Panchaka",
    "Parity",
    "Point",
    "PointFamily",
    "Rising",
    "Ritu",
    "Samvatsara",
    "Sex",
    "TibetanAnimal",
    "TibetanElement",
    "TibetanYear",
    "BlackoutKind",
    "LunarEclipseKind",
    "MundaneKind",
    "SolarEclipseKind",
    "Star",
    "StarClass",
    "State",
    "Tatwa",
    "Tridosha",
    "VastuYoni",
    "VyayaKind",
    "Tithi",
    "TithiClass",
    "MuhurtaRite",
    "PanchangaTerm",
    "PeriodNature",
    "SaturnSpell",
    "NakshatraSymbol",
    "RuleBasis",
    "Vara",
    "Varna",
    "YearOffice",
    "RulerText",
    "RulerDayRule",
    "Yoga",
    "Yoni",
    "PlaceKind",
    "SearchFocus",
    "FestivalNames",
    "FestivalObserver",
    "Variant",
    "RenderRequest",
]
__all__ += _records.__all__

#: The environment variable that names the shared library, which wins over
#: every other place it is looked for.
PATH_VARIABLE = "TEISTRO_LIBRARY"

#: The member a span carries, which differs per limb.
T = TypeVar("T")


class MatchingRequest(TypedDict, total=False):
    """A match with a partner's birth (`03-design/matching.md`): the
    partner, founded once for the whole batch under the context's sidereal
    profile; `partnerRole`, the side the partner stands on, every chart
    standing on the other, since Varna and Gana read differently when the
    two swap; the Ashta Koota's `rules`; the ten considerations'
    `porutham` rules; and the Kuja dosha's `kuja` rules.

    >>> asked: MatchingRequest = {"partner": {"instant": 2447892.5, "observer": Observer(
    ...     latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))},
    ...     "partnerRole": "BRIDE"}
    """

    partner: Required[SynastryPartner]
    partnerRole: Required[Literal["BRIDE", "GROOM"]]
    rules: KootaRules
    porutham: PoruthamRules
    kuja: KujaRules


@dataclass(frozen=True)
class BuildInfo:
    """What an open library says about its own build.

    Written when the library is compiled, so it costs nothing to ask and
    cannot disagree with the library it describes.
    """

    sdk: str
    abi: int
    catalogue: int
    commit: str
    dirty: bool
    profile: str
    target: str
    optimised: bool
    debug_assertions: bool
    sanitizer: str
    compiler: str

    @classmethod
    def of(cls, document: str) -> BuildInfo:
        """The build as `ts_build_info` writes it."""
        try:
            found = json.loads(document)
        except ValueError as error:
            raise TeistroError(
                Status.INTERNAL,
                f"the library did not describe its build: {error}",
            ) from error

        def text(key: str) -> str:
            value = found.get(key)
            return "" if value is None else str(value)

        def number(key: str) -> int:
            value = found.get(key)
            return int(value) if isinstance(value, (int, float)) else 0

        return cls(
            sdk=text("sdk"),
            abi=number("abi"),
            catalogue=number("catalogue"),
            commit=text("commit"),
            dirty=found.get("dirty") is True,
            profile=text("profile"),
            target=text("target"),
            optimised=found.get("optimised") is True,
            debug_assertions=found.get("debug_assertions") is True,
            sanitizer=text("sanitizer"),
            compiler=text("compiler"),
        )


def refuse_build(
    info: BuildInfo, *, named: bool, sanitizer: str = ""
) -> Optional[str]:
    """Why this library may not be loaded, or `None` when it may.

    The language half and the native half must be from the same build
    (`02-architecture/07-binding-architecture.md`, "Loading and
    identity"): another ABI or version is a different API, a sanitizer
    build is not what a consumer meant to run, and an unoptimised build is
    refused only when it was searched out rather than named outright.

    A sanitizer build is loaded only when `sanitizer` names the same
    sanitizer: the caller passes `$TEISTRO_SANITIZER` only for a library
    it named, outright or by `$TEISTRO_LIBRARY`, so the two together are
    how a sanitizer gate says it means one.
    """
    if info.abi != GENERATED_ABI_VERSION:
        return (
            f"the library implements ABI {info.abi} and this package was "
            f"generated for ABI {GENERATED_ABI_VERSION}"
        )
    if info.sdk != GENERATED_SDK_VERSION:
        return (
            f"the library is SDK {info.sdk} and this package was generated "
            f"for {GENERATED_SDK_VERSION}"
        )
    if info.sanitizer and sanitizer != info.sanitizer:
        article = "an" if info.sanitizer[0] in "aeiou" else "a"
        return (
            f"the library is {article} {info.sanitizer} sanitizer build, "
            "which is not for use; a sanitizer gate names it with "
            f"${PATH_VARIABLE} and $TEISTRO_SANITIZER={info.sanitizer}"
        )
    if not named and not info.optimised:
        return (
            "the library found is an unoptimised build; name it outright with "
            f"${PATH_VARIABLE} or Teistro.open(path=...) to use it anyway"
        )
    return None


@dataclass(frozen=True, slots=True)
class Plugin:
    """An adapter's descriptor: the platform binary its package ships,
    and that adapter's own configuration.

    What the configuration means is the adapter's to say and its
    package's to type; the SDK hands it over as JSON and reads none of
    it (ADR-0029).
    """

    plugin: str
    """The adapter's platform binary."""
    config: Optional[Mapping[str, object]] = None
    """That adapter's own options."""


EphemerisChoice = Ephemeris | Plugin | EphemerisProvider
"""One entry of an ephemeris chain: one of the SDK's own by name, or an
adapter's descriptor."""


NEPAL_OFFICIAL_PROFILE = "nepali-committee"
"""The profile `nepal_official` opens: the Nepali committee's."""


class KnobSource(TypedDict):
    """A source cited for a knob's value."""

    text: str
    reference: str


class KnobChoice(TypedDict):
    """One value of a closed knob."""

    key: str
    """The key, as the settings document writes it."""
    label: str
    """Its name on a settings screen, in the context's locale."""


class KnobValues(TypedDict, total=False):
    """What values a knob takes: ``kind`` says which other field is present."""

    kind: Required[Literal["CLOSED", "CATALOGUE", "SET", "MAP", "STRUCTURED", "NUMBER", "TEXT"]]
    """Which shape, and so which other field is present."""
    choices: List[KnobChoice]
    """A ``CLOSED`` knob's values, in declaration order."""
    catalogue: str
    """A ``CATALOGUE`` or ``SET`` knob's catalogue kind (``house_system``)."""


class EffectSize(TypedDict):
    """A knob's effect measured, one value against the root's."""

    against: str
    """The value measured against, the root's."""
    value: str
    """The value measured."""
    unit: Literal["ARCSEC", "ARCMIN", "DEG", "SECONDS", "MINUTES", "DAYS"]
    """The unit of ``typical`` and ``largest``."""
    typical: float
    """The median difference over the span."""
    largest: float
    """The largest difference over the span."""
    measured: str
    """How it was measured."""


class KnobExplained(TypedDict):
    """One knob explained (`Context.explain_settings`)."""

    knob: str
    """``group.knob``."""
    value: Any
    """Its value, as the canonical settings document writes it."""
    layer: str
    """``ROOT``, ``PROFILE``, ``CONSUMER`` (a consumer profile of the
    context's ``profiles``), ``CONTEXT``, ``REQUEST`` or ``DOCUMENT``."""
    profile: Optional[str]
    """The profile that set it, where a profile did."""
    citation: Optional[KnobSource]
    """The root's or a profile's citation; None where a patch set it."""
    moves: str
    """``SKY``, ``SUNRISE``, ``RULE``, ``TIME`` or ``FORM``."""
    effect: str
    """What it changes, in one line, in the context's locale."""
    label: str
    """Its name on a settings screen, in the context's locale."""
    tier: Literal["BASIC", "ADVANCED", "EXPERT"]
    """Where a settings screen shows it."""
    values: KnobValues
    """What values it takes."""
    incompatible: List[str]
    """The ids of the coherence rules it takes part in."""
    size: Optional[EffectSize]
    """Its effect measured, where it is one number with a unit; None where the note alone says it."""


class ConsumerProfile(TypedDict, total=False):
    """A consumer's own profile, as its document writes it
    (``03-design/settings-and-profiles.md`` §3.2): an id no shipped
    profile has, the profile it extends (shipped, or another of a
    context's ``profiles``, at most three deep), and what it sets."""

    schema: Required[int]
    """The document's schema, 1."""
    id: Required[str]
    """Lower-case letters, digits, ``.`` and ``-``, at most 64 bytes."""
    version: Required[int]
    """Bumped by the consumer when a value changes."""
    extends: Required[str]
    """A shipped profile, by id or alias, or another consumer profile."""
    mark: Required[str]
    """``VERIFIED``, ``TRADITIONAL`` or ``SHAPE``."""
    patch: Mapping[str, object]
    """What it sets over what it extends: a settings patch."""
    citations: Mapping[str, KnobSource]
    """Why each value, by knob (``frame.ayanamsha``)."""
    locks: List[str]
    """The groups (``frame``) or knobs (``day.sunrise``) no later layer
    may change."""


class ProfileChecked(TypedDict):
    """A consumer profile's document checked (`Context.check_profile`)."""

    id: str
    version: int
    hash: str
    """The SHA-256 of its canonical JSON, which every answer under it is
    stamped with (the ``profile.document`` convention)."""
    canonical: str
    """Its canonical JSON."""
    settingsHash: str
    """The hash of the settings it resolves to."""
    warnings: List[str]
    """The coherence rules' warnings on those settings."""


class SettingsExplained(TypedDict):
    """Every knob asked, each with the layer that set it, why and what it changes."""

    profile: str
    settingsHash: str
    knobs: List[KnobExplained]


class KnobDifference(TypedDict):
    """One knob on which two contexts' settings differ."""

    knob: str
    value: Any
    otherValue: Any
    moves: str
    effect: str


class SettingsDiff(TypedDict):
    """The knobs on which two contexts' settings differ (`Context.diff_settings`)."""

    profile: str
    otherProfile: str
    settingsHash: str
    otherSettingsHash: str
    knobs: List[KnobDifference]


class CoverageDate(TypedDict):
    """A Gregorian date, on UT, as `Context.coverage` writes it."""

    calendar: str
    year: int
    month: int
    day: int


class EphemerisSpan(TypedDict):
    """The instants and the civil days an ephemeris covers."""

    fromJd: float
    """The first instant answered, a Julian day on UT1."""
    toJd: float
    """The last instant answered."""
    first: CoverageDate
    """The first Gregorian date, on UT, the span holds at least half of."""
    last: CoverageDate
    """The last such date."""


class BikramSambatSpan(TypedDict):
    """The Bikram Sambat years the shipped table holds."""

    firstYear: int
    lastYear: int
    officialFirstYear: int
    """The first year the government's calendar committee published."""
    officialLastYear: int


class HolidayYears(TypedDict):
    """A shipped holiday set and the Bikram Sambat years it lists."""

    set: str
    years: List[int]


class Coverage(TypedDict, total=False):
    """What a context answers over (`Context.coverage`)."""

    ephemeris: EphemerisSpan
    """Left out for a context with no ephemeris."""
    bikramSambat: BikramSambatSpan
    holidays: List[HolidayYears]


def _settings_query(knobs: Optional[Sequence[str]], method: str) -> str:
    """A settings query as its JSON; the library names an unknown knob."""
    if knobs is None:
        return "{}"
    if isinstance(knobs, str) or not all(isinstance(knob, str) for knob in knobs):
        raise TypeError(f"{method}: knobs is a list of groups or knobs, e.g. ['frame.ayanamsha']")
    return json.dumps({"knobs": list(knobs)}, separators=(",", ":"))


class NepalOfficial(TypedDict):
    """What `nepal_official` sets: a profile and a chain."""

    profile: str
    ephemeris: list[EphemerisChoice]


def nepal_official(
    modern: Plugin | EphemerisProvider | Sequence[Plugin | EphemerisProvider] = (),
) -> NepalOfficial:
    """**Nepal's official days**: the options that open a context on the
    Nepali committee's reckoning, the setup the committee's own panchanga
    is computed by. The tithi, nakshatra and yoga come from the Surya
    Siddhanta with the committee's bija; the day's sunrise and the outer
    planets come from `modern`, the engine named after the text.

    Unpack it into a context's arguments, beside anything else::

        engine = Plugin("/path/to/your-engine-adapter.so")  # your engine's adapter
        official = sdk.context(**nepal_official(engine), locale="ne-Deva-NP")

    `modern` is an adapter's descriptor or an ephemeris written in
    Python, or a sequence of them tried in order; with none, the sunrise
    is the built-in ephemeris's.
    """
    engines = [modern] if isinstance(modern, (Plugin, EphemerisProvider)) else list(modern)
    chain: list[EphemerisChoice] = [Ephemeris.SURYA_SIDDHANTA, *engines]
    return {"profile": NEPAL_OFFICIAL_PROFILE, "ephemeris": chain}


class Teistro:
    """The SDK's shared library, opened once and shared by every context.

    `open` finds it; `context` builds a context on it; the static calls of
    the C ABI are its properties and methods, so nothing needs the
    generated layer unless you want it, and `library` hands that over when
    you do.
    """

    def __init__(self, library: TeistroLibrary, build: BuildInfo) -> None:
        self.library = library
        """The generated declarations, for a call this layer does not wrap."""
        self.build = build
        """What the open library says about its own build."""

    @classmethod
    def open(cls, path: Optional[str | Path] = None) -> Teistro:
        """Opens the shared library and checks that it is the build these
        declarations were generated from.

        `path` names the library outright. Without one, the SDK looks at
        `$TEISTRO_LIBRARY`, then in this package's own `_lib` directory,
        then at what `teistro-install` wrote, then in the workspace's
        `target/release` and `target/debug`, and finally asks the
        platform's loader for the bare name. A library the variable names
        is named outright, as `path` is.

        Raises `TeistroError` with `Status.UNSUPPORTED` when the library is
        not that build, and `FileNotFoundError` naming every place it
        looked when there is nothing to open.
        """
        # A library named by the variable is named outright too: the
        # refusal of a searched-out debug build tells the reader to name
        # it that way.
        named = path is not None or bool(os.environ.get(PATH_VARIABLE))
        opened = ctypes.CDLL(str(path)) if path is not None else _search()
        library = TeistroLibrary(opened)
        build = BuildInfo.of(build_info(library))
        # A sanitizer build is acknowledged only for a library named.
        refusal = refuse_build(
            build,
            named=named,
            sanitizer=os.environ.get("TEISTRO_SANITIZER", "") if named else "",
        )
        if refusal is not None:
            raise TeistroError(Status.UNSUPPORTED, refusal)
        return cls(library, build)

    @property
    def abi(self) -> int:
        """The ABI version the open library implements."""
        return abi_version(self.library)

    @property
    def version(self) -> str:
        """The SDK version the open library is."""
        return sdk_version(self.library)

    @property
    def catalogue(self) -> int:
        """The catalogue schema version every result's provenance stamps."""
        return catalogue_version(self.library)

    @property
    def default_profile_id(self) -> str:
        """The profile a context uses when its options name none."""
        return default_profile(self.library)

    @property
    def canonical_frame(self) -> Frame:
        """The frame the SDK computes in unless another is asked for."""
        return frame_canonical(self.library)

    def pack_frame(self, frame: Frame) -> int:
        """A frame as the bits the port carries it as."""
        return frame_pack(self.library, frame)

    def unpack_frame(self, bits: int) -> Frame:
        """The frame those bits stand for."""
        return frame_unpack(self.library, bits)

    def julian_day_of_fixed(self, fixed: int) -> float:
        """The Julian day at the UTC midnight that begins a fixed day."""
        return calendar_jd_of_fixed(self.library, fixed)

    def fixed_of_julian_day(self, jd: float) -> tuple[int, float]:
        """The fixed day a Julian day falls in, and the fraction into it."""
        found = calendar_fixed_of_jd(self.library, jd)
        return found.value, found.fraction

    def context(
        self,
        *,
        profile: Optional[str] = None,
        settings: Optional[Mapping[str, object]] = None,
        settings_json: Optional[str] = None,
        locale: Optional[str] = None,
        provider: Optional[EphemerisProvider] = None,
        ephemeris: Optional[EphemerisChoice | Sequence[EphemerisChoice]] = None,
        test_provider: bool = False,
        layouts: Sequence[LayoutRow] = (),
        dasha_systems: Sequence[DashaDefinition] = (),
        profiles: Sequence[ConsumerProfile] = (),
    ) -> Context:
        """A context: settings, a locale and an ephemeris.

        `profiles` are profiles of your own, as documents (`ConsumerProfile`):
        each extends a shipped profile or another of them, sets a patch with
        its citations, and may lock groups or knobs no later layer may
        change. `profile` then names one by its id, every answer under it
        carries the document's hash, and a patch moving a locked knob raises
        `TeistroError` naming it (``settings.frame.node``)
        (``03-design/settings-and-profiles.md`` §3.2).

        `layouts` are chart layouts of your own, to draw in beside the
        shipped ones: each a row as `sdk.chart.layout(key)` answers it, with
        a key of its own, checked by the rules a shipped row passes
        (`03-design/chart-geometry.md` §7f).

        `dasha_systems` are dasha systems of your own, of either kernel, each
        a `DashaDefinition` naming its `kernel`, asked for in a request's
        `dashas` by `"dasha_system.<KEY>"` and checked by the rules a shipped
        row passes (`03-design/dasha-kernels.md`).

        `settings` is a patch over the profile, as a mapping — the shape
        the Node and Dart bindings take, so one example reads in all
        three. `settings_json` takes the same patch already serialised,
        for a caller who has the document rather than the mapping; giving
        both is refused rather than one silently winning.

        `provider` binds an ephemeris written in Python. `ephemeris`
        names one of the SDK's own instead: `Ephemeris.BUILTIN` is the
        analytic ephemeris the SDK carries, which needs no files, no
        network and no licence beyond the SDK's own, and is what lets a
        chart compute with nothing else installed; `Ephemeris.TEST` is the
        test provider, whose positions are **not astronomy**.

        `ephemeris` is one entry or an **ordered chain**, tried in order
        (ADR-0029). An entry is an adapter's own descriptor -- `Plugin`,
        what your engine's adapter package exports, carrying the
        platform binary it ships and that adapter's own configuration --, an ephemeris written in Python, as `provider`
        takes one (so one can stand behind `Ephemeris.SURYA_SIDDHANTA`),
        or one of the SDK's own by name.

        A chain is a caller **saying** they will accept the fallback. One
        entry is one entry: a context asked for an engine and given the
        built-in without being told is the silence this refuses.

        `test_provider=True` is the older spelling of `Ephemeris.TEST` and
        still works; `ephemeris` wins when both are given (ADR-0028).
        Naming none of them leaves the context without an ephemeris, so a
        request for positions is refused with `Status.CAPABILITY`.
        """
        if settings is not None and settings_json is not None:
            raise ValueError(
                "settings and settings_json are the same patch twice; "
                "give one of them"
            )
        # Two ways to answer one question, so both together is a refusal
        # rather than one silently winning -- the same rule the settings
        # patch has just above.
        if provider is not None and ephemeris is not None:
            raise ValueError(
                "provider and ephemeris each name the ephemeris to compute "
                "with; give one of them"
            )
        if settings is not None:
            settings_json = json.dumps(settings, separators=(",", ":"))
        if isinstance(layouts, (str, bytes)) or not isinstance(layouts, Sequence):
            raise TeistroError(
                Status.INVALID_ARG, "layouts is a sequence of layout rows", field="layouts"
            )
        layouts_json = json.dumps(list(layouts), separators=(",", ":")) if layouts else None
        if isinstance(dasha_systems, (str, bytes)) or not isinstance(dasha_systems, Sequence):
            raise TeistroError(
                Status.INVALID_ARG,
                "dasha_systems is a sequence of dasha system definitions",
                field="dasha_systems",
            )
        if isinstance(profiles, (str, bytes)) or not isinstance(profiles, Sequence):
            raise TeistroError(
                Status.INVALID_ARG,
                "profiles is a sequence of consumer profile documents",
                field="profiles",
            )
        rows_json = _RowsJson(
            layouts=layouts_json,
            dashas=json.dumps(list(dasha_systems), separators=(",", ":")) if dasha_systems else None,
            profiles=json.dumps(list(profiles), separators=(",", ":")) if profiles else None,
        )
        # One rule, written once: `provider` is a chain of one, a named
        # ephemeris wins, and the older flag decides only when none was
        # named (ADR-0028).
        named: list[EphemerisChoice]
        if provider is not None:
            named = [provider]
        elif ephemeris is None:
            named = [Ephemeris.TEST if test_provider else Ephemeris.NONE]
        elif isinstance(ephemeris, (Ephemeris, Plugin, EphemerisProvider)):
            named = [ephemeris]
        else:
            named = list(ephemeris)
        if not named:
            raise ValueError(
                "an ephemeris chain of none names nothing; give an entry or "
                "omit it"
            )
        # A provider is bound when the chain is read, so one without a name
        # is refused there rather than passed over for the next entry.
        chain: list[_Entry] = [
            HostProvider(self.library, entry) if isinstance(entry, EphemerisProvider) else entry
            for entry in named
        ]
        # A chain of one is not a chain, so nothing is caught for it: a
        # bad *profile* is not an ephemeris failure, and catching it to
        # try the next entry would replace a refusal carrying its status,
        # its field and its hint with a bare "nothing could be opened".
        if len(chain) == 1:
            return Context(
                self,
                *self._open(chain[0], profile, settings_json, locale, rows_json),
                layouts,
                dasha_systems,
            )
        # With more than one, every refusal is kept and reported
        # together, because a chain that said only why its last entry
        # failed would hide the one the caller actually wanted.
        refusals: list[str] = []
        for index, entry in enumerate(chain):
            if entry is Ephemeris.SURYA_SIDDHANTA:
                # The text takes every entry after it, so it is the last
                # one tried, and with nothing tried before it its refusal
                # is the refusal -- the façade's chain, entry for entry.
                try:
                    return Context(
                        self,
                        *self._text(chain[index + 1 :], profile, settings_json, locale, rows_json),
                        layouts,
                        dasha_systems,
                    )
                except TeistroError as refusal:
                    if not refusals:
                        raise
                    refusals.append(f"{entry.key}: {refusal}")
                    break
            try:
                return Context(
                    self,
                    *self._open(entry, profile, settings_json, locale, rows_json),
                    layouts,
                    dasha_systems,
                )
            except TeistroError as refusal:
                refusals.append(f"{_entry_name(entry)}: {refusal}")
        joined = "\n  ".join(refusals)
        raise ValueError(f"no ephemeris in the chain could be opened:\n  {joined}")

    def _text(
        self,
        rest: Sequence[_Entry],
        profile: Optional[str],
        settings_json: Optional[str],
        locale: Optional[str],
        rows_json: _RowsJson,
    ) -> tuple[TeistroContext, Optional[HostProvider]]:
        """The Surya Siddhanta in front of the entries after it, as the
        façade opens it: the text reckons the limbs, and an adapter after
        it gives the day's modern sunrise and the outer planets -- the
        Nepali committee's setup over a real engine. The adapters are
        tried in order and one that does not open is passed over, as the
        façade passes over it; with none, the text stands alone, its
        modern sunrise the built-in's."""
        for entry in rest:
            if isinstance(entry, Ephemeris):
                continue
            try:
                return self._open(
                    entry,
                    profile,
                    settings_json,
                    locale,
                    rows_json,
                    before=Ephemeris.SURYA_SIDDHANTA,
                )
            except TeistroError:
                continue
        return self._open(Ephemeris.SURYA_SIDDHANTA, profile, settings_json, locale, rows_json)

    def _open(
        self,
        entry: _Entry,
        profile: Optional[str],
        settings_json: Optional[str],
        locale: Optional[str],
        rows_json: _RowsJson,
        before: Ephemeris = Ephemeris.NONE,
    ) -> tuple[TeistroContext, Optional[HostProvider]]:
        """Opens the context on one entry of the chain, with the provider
        written in Python it drives, if it is one; an adapter or a
        provider behind `before`, if named."""
        named = entry if isinstance(entry, Ephemeris) else before
        options = ContextOptions(
            flags=0,
            profile=profile,
            settings_json=settings_json,
            locale=locale,
            layouts_json=rows_json.layouts,
            dashas_json=rows_json.dashas,
            profiles_json=rows_json.profiles,
            ephemeris=named,
        )
        if isinstance(entry, Ephemeris):
            return TeistroContext._new(self.library, options, None), None
        if isinstance(entry, HostProvider):
            # The library puts a provider of the caller's own behind the
            # Surya Siddhanta when the selector names the text, and alone
            # otherwise.
            return TeistroContext._new(self.library, options, entry.vtable), entry
        # The context takes its own reference to the adapter, so the
        # handle this loads is closed at once: what keeps the library
        # loaded is the context, and a consumer holds neither.
        loaded = TeistroProvider._new(
            self.library, entry.plugin, json.dumps(dict(entry.config or {}))
        )
        try:
            return TeistroContext._new_with_provider(self.library, options, loaded), None
        finally:
            loaded.close()


#: A chain entry as the chain is opened: a provider written in Python is
#: already bound into its vtable.
_Entry = Ephemeris | Plugin | HostProvider


def _entry_name(entry: _Entry) -> str:
    """What a chain entry is called in a refusal."""
    if isinstance(entry, Plugin):
        return entry.plugin
    if isinstance(entry, HostProvider):
        return entry.provider.name
    return entry.key


def _candidates() -> list[str]:
    """Every place the library is looked for, in order."""
    here = Path(__file__).resolve().parent
    workspace = here.parents[2] if len(here.parents) > 2 else here
    name = library_file_name()
    found = [
        os.environ.get(PATH_VARIABLE, ""),
        # Where a per-platform wheel would put it, so that shipping one
        # later is a packaging change and not a change here.
        str(here / "_lib" / name),
        str(installed_library()),
        str(workspace / "target" / "release" / name),
        str(workspace / "target" / "debug" / name),
    ]
    return [candidate for candidate in found if candidate]


def _search() -> ctypes.CDLL:
    """Opens the first library that is where it might be."""
    looked = _candidates()
    for candidate in looked:
        if Path(candidate).is_file():
            return ctypes.CDLL(candidate)
    # The platform's own loader, which finds one installed system-wide.
    bare = ctypes.util.find_library("teistro_ffi")
    if bare is not None:
        return ctypes.CDLL(bare)
    raise FileNotFoundError(
        "no Teistro library found. Looked at:\n  "
        + "\n  ".join(looked)
        + "\nRun `teistro-install`, or build it with "
        "`cargo build --release -p teistro-ffi`, or set "
        f"${PATH_VARIABLE}."
    )


@dataclass(frozen=True)
class Cell:
    """One body at one instant, as the positions grid holds it."""

    longitude: float
    latitude: float
    distance: float
    longitude_speed: float
    latitude_speed: float
    distance_speed: float
    status: int
    source: int


class Engine:
    """The engine's own operations, reached by the names it gives them.

    The SDK names eight operations. An engine names far more, and what it
    names beyond them is reached through here rather than around the SDK.
    **Nothing in this class is a list of an engine's operations**: it asks
    the engine what it offers and calls what the answer names, so a
    function the engine gains after this package ships is callable
    without a new release of it.

    The engine's own spelling is the name to use, because that is what
    its manifest says and what its documentation calls it. In Python that
    reads naturally, since an engine's C names are already snake case::

        engine = context.ephemeris
        answer = engine.tp_echo(value=6.0)

    `dir()` lists what the engine offers, so a REPL completes the names
    without this class ever holding one.
    """

    def __init__(self, inner: TeistroContext) -> None:
        self._inner = inner
        self._manifest: Optional[Any] = None

    @property
    def manifest_json(self) -> str:
        """The manifest as the engine wrote it."""
        return self._inner.ephemeris_manifest()

    @property
    def manifest(self) -> Any:
        """The manifest, parsed and remembered.

        Read once per engine: it changes when the engine does, and an
        engine does not change under a live context.
        """
        if self._manifest is None:
            self._manifest = json.loads(self.manifest_json)
        return self._manifest

    @property
    def names(self) -> Tuple[str, ...]:
        """Every operation the engine offers, in its own order."""
        return tuple(
            str(function.get("name", ""))
            for function in self.manifest.get("functions", [])
        )

    def signature(self, function: str) -> Any:
        """What the manifest says about one operation, or `None`.

        The parameters carry the role of each, which says which of them a
        caller supplies and which the engine fills.
        """
        for candidate in self.manifest.get("functions", []):
            if candidate.get("name") == function:
                return candidate
        return None

    def call(self, function: str, **arguments: Any) -> Any:
        """Calls an operation by name, with its parameters as keywords.

        The keywords are the parameter names the manifest gives. What
        comes back is the engine's own answer, parsed.
        """
        return json.loads(self.call_json(function, json.dumps(arguments, separators=(",", ":"))))

    def call_json(self, function: str, arguments_json: str) -> str:
        """Calls an operation with arguments already written as JSON, and
        answers with the engine's own JSON: the form to use when the
        answer is being handed on rather than read.
        """
        return self._inner.ephemeris_call(function, arguments_json)

    def __getattr__(self, name: str) -> Any:
        if name.startswith("_"):
            raise AttributeError(name)
        if name not in self.names:
            raise AttributeError(
                f"this engine names no operation `{name}`; "
                f"it offers {len(self.names)}, and `dir()` lists them"
            )

        def operation(**arguments: Any) -> Any:
            return self.call(name, **arguments)

        operation.__name__ = name
        signature = self.signature(name) or {}
        operation.__doc__ = signature.get("doc") or f"The engine's `{name}`."
        return operation

    def __dir__(self) -> List[str]:
        return sorted(set(list(super().__dir__()) + list(self.names)))

    def __contains__(self, name: str) -> bool:
        return name in self.names

    def __len__(self) -> int:
        return len(self.names)

    def __repr__(self) -> str:
        manifest = self.manifest
        return (
            f"Engine({manifest.get('engine', '?')!r} "
            f"{manifest.get('version', '?')!r}, {len(self)} operations)"
        )


class _Area:
    """What every area is.

    A **value**: one object per context, built on first read of the
    `cached_property` that holds it and kept, so a consumer may hold it
    and pass it (`calendar = sdk.calendar`). That is what makes the areas
    worth having rather than merely tidy
    (`03-design/surface-areas.md`).

    Each holds the context and nothing else, and reaches the boundary
    through it, so the guard that re-raises what a provider written in
    Python raised stays in one place.
    """

    __slots__ = ("_context",)

    def __init__(self, context: Context) -> None:
        self._context = context


class CalendarArea(_Area):
    """`sdk.calendar` — the calendars, and the fixed day they share."""

    def date_of(self, calendar: Calendar, fixed: int) -> CalendarDate:
        """The date a fixed day number is, in a calendar."""
        return self._context.inner.calendar_from_fixed(calendar, fixed)

    def fixed_of(self, date: CalendarDate) -> int:
        """The fixed day number a date is."""
        return self._context.inner.calendar_to_fixed(date)

    def convert(self, date: CalendarDate, into: Calendar) -> CalendarDate:
        """The same day in another calendar."""
        return self._context.inner.calendar_convert(date, into)

    def in_era(self, date: CalendarDate, era: Era) -> CalendarDate:
        """The date viewed in a named era: its calendar's own reading, with
        the year that era gives it in `era_year`.

        `Era.KIRAT_YELE` views a Bikram Sambat date in the Kirat Yele
        Sambat, its year counted from the epoch the settings'
        `calendars.kirat_yele` names (`KIRATI`, the default, or
        `YALAMBAR`) and turning on Magh 1; an era the calendar cannot give
        is refused, naming `era`.

        >>> # magh = ctx.calendar.convert(date(Calendar.GREGORIAN, 2026, 1, 15), Calendar.BIKRAM_SAMBAT)
        >>> # ctx.calendar.in_era(magh, Era.KIRAT_YELE).era_year  # 5086
        """
        return self._context.inner.calendar_in_era(date, era)

    def weekday_of(self, date: CalendarDate) -> int:
        """The weekday of a date as its ISO number: Monday `1`, Sunday `7`.

        Not the catalogue's `Vara`, which counts from Sunday: a vara is
        `weekday_of(day) % 7`, and the panchanga example does exactly
        that.
        """
        return self._context.inner.calendar_weekday(date)

    def month_length(self, calendar: Calendar, year: int, month: int) -> int:
        """How many days a month has."""
        return self._context.inner.calendar_month_length(calendar, year, month)

    def is_leap(self, calendar: Calendar, year: int) -> bool:
        """Whether a year is a leap year in a calendar."""
        return self._context.inner.calendar_is_leap(calendar, year) != 0

    def add(
        self,
        date: CalendarDate,
        *,
        years: int = 0,
        months: int = 0,
        days: int = 0,
        overflow: Overflow = Overflow.CONSTRAIN,
    ) -> CalendarDate:
        """The date `years`, `months` and `days` after `date`, in its own
        calendar (`03-design/calendar-bikram-sambat.md` §11): the years and
        months first, a day number the month lacks resolved by `overflow`,
        then the days. A Bikram Sambat month runs 29 to 32 days, so the
        32nd of Jestha plus a month is the 31st of a 31-day Ashadh under
        `CONSTRAIN`, the 1st of Shrawan under `CARRY`, and refused under
        `REJECT`.

        >>> # ctx.calendar.add(bs(2081, 2, 32), months=1)  # Ashadh 31, 2081
        """
        return self._context.inner.calendar_add(date, years, months, days, overflow)

    def between(
        self, from_date: CalendarDate, to_date: CalendarDate, overflow: Overflow = Overflow.CONSTRAIN
    ) -> DateSpan:
        """The years, months and days from `from_date` to `to_date`, both in
        one calendar, counted as an age is: the most whole months whose
        anniversary of `from_date` is not past `to_date`, then the days from
        it, so `add` of the span gives `to_date`. One born on the 32nd of
        Jestha completes a year on the 31st of a 31-day Jestha under
        `CONSTRAIN` (C806). Earlier than `from_date`, each part is negative
        or zero.

        >>> # ctx.calendar.between(bs(2050, 2, 32), bs(2082, 2, 31)).years  # 32
        """
        return self._context.inner.calendar_between(from_date, to_date, overflow)

    def tibetan_year(self, year: int) -> "TibetanYear":
        """A Tibetan year's names (`calendars/tibetan.md`): its rabjung
        cycle and place in it, 1 to 60, with the Indian cycle's name for
        that place, and the element, gender and animal it is called by.
        `year` is the one a `TIBETAN_PHUGPA` date carries.

        >>> # ctx.calendar.tibetan_year(2026).animal  # TibetanAnimal.HORSE
        """
        raw = json.loads(self._context.inner.calendar_tibetan_year(year))
        return TibetanYear(
            year=raw["year"],
            rabjung=raw["rabjung"],
            year_in_rabjung=raw["yearInRabjung"],
            samvatsara=_member(Samvatsara, raw["samvatsara"]),
            element=_member(TibetanElement, raw["element"]),
            gender=_member(Gender, raw["gender"]),
            animal=_member(TibetanAnimal, raw["animal"]),
        )


class TimeArea(_Area):
    """`sdk.time` — the scales, the zones and what separates them."""

    def resolve(self, civil: CivilDateTime, zone: ZoneSpec) -> ZoneResolution:
        """The instant a civil date and time in a zone stands for."""
        return self._context.inner.time_resolve(civil, zone)

    def civil_of(
        self, jd_utc: float, zone: ZoneSpec, calendar: Calendar
    ) -> tuple[CivilDateTime, ZoneResolution]:
        """The civil date and time an instant is, in a zone."""
        found = self._context.inner.time_civil(jd_utc, zone, calendar)
        return found.civil, found.resolution

    def convert(self, jd: float, scale: Scale, into: Scale) -> TimeConversion:
        """The same instant on another time scale.

        `Scale` and not `TimeScale`: the time layer knows UTC as well as
        the two the port carries, and the two enums agree on the ids they
        share, so passing the wrong one would convert from the wrong
        scale without any complaint.
        """
        return self._context.inner.time_convert(jd, scale, into)

    def delta_t(self, jd_ut1: float) -> DeltaT:
        """TT less UT1 at an instant, and where the value came from."""
        return self._context.inner.time_delta_t(jd_ut1)

    def zone_database(self) -> "ZoneDatabase":
        """The zone database this context reads (`03-design/zone-packs.md`
        §4): the release every answer's provenance names, and whether it
        came from a signed pack or the build."""
        return _zone_database(self._context.inner.time_zone_database())

    def load_zones(self, pack: bytes, signature: bytes, key: bytes, at_least: str = "") -> "ZoneDatabase":
        """Replaces this context's zone database with a signed pack, for
        every answer after this one. `signature` is the publisher's detached
        Ed25519 signature over `pack` (64 bytes), `key` the publisher's
        public key (32 bytes), which the app fixes at its own build. A
        release under `at_least`, the newest the app has applied, is
        refused, so a replayed pack cannot roll the rules back.

        Raises :class:`TeistroError` `INVALID_ARG` naming `key`, `signature`,
        `version`, `at_least` or `pack`, and leaves the database as it was."""
        return _zone_database(self._context.inner.time_load_zones(pack, signature, key, at_least))


@dataclass(frozen=True)
class ZoneDatabase:
    """The zone database a context reads (`03-design/zone-packs.md` §4)."""

    source: str
    """`EMBEDDED`, `PACK` or `PROVIDER` (a zone database the application
    handed a Rust context)."""

    version: str
    """Its release (`2026f`), as every answer's provenance names it."""

    zones: int
    """How many names it holds, links included."""

    bundled: str
    """The release compiled into this build: the fallback."""


def _zone_database(text: str) -> ZoneDatabase:
    raw = json.loads(text)
    return ZoneDatabase(
        source=raw["source"], version=raw["version"], zones=int(raw["zones"]), bundled=raw["bundled"]
    )


@dataclass(frozen=True)
class ChangePackInfo:
    """The change pack a context's almanac reads
    (`03-design/change-packs.md` §4)."""

    run: "Interval"
    """The run it holds; a day outside it is computed."""

    sky: str
    """The hash of the sky it was written over, which is this context's."""

    hash: str
    """The SHA-256 of its bytes: which pack it is."""


def _change_pack_info(raw: Any) -> ChangePackInfo:
    return ChangePackInfo(run=_run_of(raw), sky=raw["sky"], hash=raw["hash"])


@dataclass(frozen=True)
class SunrisePackInfo:
    """The sunrise pack a context's days read
    (`03-design/sunrise-packs.md` §4)."""

    run: "Interval"
    """Its days, at the prime meridian; a day outside them is computed."""

    places: int
    """How many places it holds; another place's sunrises are computed."""

    sky: str
    """The hash of the sky and horizon it was written over."""

    hash: str
    """The SHA-256 of its bytes: which pack it is."""


def _sunrise_pack_info(raw: Any) -> SunrisePackInfo:
    return SunrisePackInfo(run=_run_of(raw), places=int(raw["places"]), sky=raw["sky"], hash=raw["hash"])


def _run_of(raw: Any) -> "Interval":
    return Interval(from_jd=raw["run"]["from"], to_jd=raw["run"]["to"])


def _chart_clock(utc_offset_seconds: Optional[int], zone: Optional[ZoneSpec]) -> Tuple[int, Optional[str]]:
    """A chart request's clock as the boundary reads it: the offset, or a
    zone each birth is read on, never both."""
    if zone is None:
        if utc_offset_seconds is None:
            raise TypeError("utc_offset_seconds: a chart names its clock, an offset or a zone")
        return utc_offset_seconds, None
    if utc_offset_seconds is not None:
        raise TypeError("zone: a chart is on utc_offset_seconds or a zone, not both")
    return 0, _zone_json(zone)


def _clock_fields(utc_offset_seconds: Optional[int], zone: Optional[ZoneSpec]) -> Dict[str, Any]:
    """A request's clock as the SDK reads it: `utcOffsetSeconds`, or `zone`
    read at each instant's offset then. Both cross when both are given, and
    the SDK refuses them naming `zone`; neither is refused naming
    `utcOffsetSeconds`."""
    clock: Dict[str, Any] = {}
    if utc_offset_seconds is not None:
        clock["utcOffsetSeconds"] = utc_offset_seconds
    if zone is not None:
        clock["zone"] = json.loads(_zone_json(zone))
    return clock


def _zone_json(zone: ZoneSpec) -> str:
    """A zone as the record the boundary reads beside a range."""
    if zone.kind == ZoneKind.IANA:
        return json.dumps({"kind": "IANA", "zone": zone.zone})
    if zone.kind == ZoneKind.FIXED:
        return json.dumps({"kind": "FIXED", "offset": zone.offset_seconds})
    return json.dumps({"kind": "LOCAL_MEAN", "longitude": float(zone.longitude_deg)})


@dataclass(frozen=True)
class MessagePart:
    """One part of a rendered message: its text, or a markup tag standing
    in the text.

    MF2 markup (`{#b}...{/b}`) is how a message says that part of it is a
    link, a name or emphasis, **without saying what that looks like** —
    the message stays free of markup languages and the renderer decides.
    A renderer walks the parts, writes the text ones and opens or closes
    whatever a tag means in its own world.
    """

    is_text: bool
    """Whether this is text rather than a tag."""

    value: str = ""
    """The text, already formatted and localised; empty for a tag."""

    kind: str = ""
    """`open`, `close` or `standalone`; empty for text."""

    name: str = ""
    """The tag's name, as the message wrote it: `b`, `link`, ..."""

    options: Mapping[str, str] = MappingProxyType({})
    """Its options, each already resolved to a string."""

    def __str__(self) -> str:
        return self.value if self.is_text else f"<{self.kind} {self.name}>"


def message_warnings(rendered: IntlRender) -> List[str]:
    """Every problem a render met, in order; rendering continued past each.
    The list Node's `warnings` and Dart's `warningList` read.

    ```python
    rendered = ctx.intl.render("sdk.calendar.datetime.inZone", {"at": {"$instant": 2460000.0}, "zone": "Asia/Kathmandoo"})
    assert any("Asia/Kathmandu" in w for w in message_warnings(rendered))
    ```
    """
    written: List[str] = json.loads(rendered.warnings or "[]")
    return written


def message_parts(rendered: IntlRender) -> List[MessagePart]:
    """A rendered message in parts, its markup kept: what a rich renderer
    walks.

    Joining the text parts gives exactly `rendered.text`, so a renderer
    that does not know a tag can ignore it and lose nothing. The boundary
    sends nothing when the message has no markup, because the parts would
    then be the text written twice; the one part is made here rather than
    carried.

    ```python
    for part in message_parts(ctx.intl.render("sdk.reason.lordship", ...)):
        print(part.value if part.is_text else part.name)
    ```
    """
    written = json.loads(rendered.parts or "[]")
    if not written:
        return [MessagePart(is_text=True, value=rendered.text)]
    return [
        MessagePart(is_text=True, value=part["value"])
        if part["type"] == "text"
        else MessagePart(
            is_text=False,
            kind=part["kind"],
            name=part["name"],
            options=MappingProxyType(dict(part["options"])),
        )
        for part in written
    ]


class IntlArea(_Area):
    """`sdk.intl` — the locale, its messages and the scripts they are in."""

    # `cached_property` writes to the instance, so this area cannot use
    # `__slots__` the way the others do.
    __slots__ = ("__dict__",)

    @property
    def locale(self) -> str:
        """The locale tag messages are rendered in. Set a short tag and the
        loaded locale it means is chosen, by RFC 4647 lookup: read this to
        see which."""
        return self._context.inner.intl_locale()

    @locale.setter
    def locale(self, tag: str) -> None:
        self._context.inner.intl_set_locale(tag)

    def lookup_locale(self, tag: str) -> str:
        """The loaded locale a tag means, by RFC 4647 lookup, changing nothing:
        `ne` is `ne-Deva-NP`. A tag nothing loaded answers is refused."""
        return self._context.inner.intl_lookup_locale(tag)

    def render(self, key: str, params: Optional[Mapping[str, object]] = None) -> IntlRender:
        """A message rendered in the context's locale."""
        return decode_intl_render(
            self._context.inner.intl_render(key, json.dumps({} if params is None else params))
        )

    def has(self, key: str) -> bool:
        """Whether the current locale carries a message."""
        return self._context.inner.intl_has(key) != 0

    def entity(self, key: str) -> intl.EntityForms:
        """A catalogued entity's forms in the current locale."""
        return intl.EntityForms.of(self._context.inner.intl_entity(key))

    def in_words(self, request: InWordsRequest) -> "InWords":
        """A number or an amount of money in words and in figures, by
        CLDR's rule-based number formats (`03-design/amounts-in-words.md`):
        Nepali, Hindi and English with the Indian grouping, English with
        the international one too. An amount's value is `{"minor": units}`
        or `{"decimal": "1234.56"}`, never a float.

        >>> sdk.intl.in_words({"amount": {"currency": "NPR", "value": {"minor": 123456}, "only": True}, "locale": "ne-Deva-NP"}).text  # doctest: +SKIP
        'एक हजार दुई सय चौँतिस रुपैयाँ र छपन्न पैसा मात्र'
        """
        return InWords._of(json.loads(self._context.inner.intl_in_words(json.dumps(request))))

    def time(self, request: TimeTextRequest) -> "CivilText":
        """A time of day as text and parts, through the locale's pattern
        and parts of the day (`03-design/intl-engine-and-packs.md`).

        >>> sdk.intl.time({"at": {"hour": 6, "minute": 5}, "hour12": True, "locale": "ne-Deva-NP"}).text
        'बिहान ६:०५'
        """
        return CivilText._of(json.loads(self._context.inner.intl_time(json.dumps(request))))

    def date(self, request: DateTextRequest) -> "CivilText":
        """A date as text and parts, in its own calendar, through the
        locale's pattern.

        >>> sdk.intl.date({"at": {"calendar": "calendar.GREGORIAN", "year": 2026, "month": 10, "day": 31}, "style": "LONG"}).text
        '31 October 2026'
        """
        return CivilText._of(json.loads(self._context.inner.intl_date(json.dumps(request))))

    def lexicon(self, request: LexiconRequest) -> "Lexicon":
        """Every catalogue member's names in a locale, romanised forms too
        (`03-design/lexicon.md`): built once per context and locale.

        >>> sdk.intl.lexicon({"locale": "ne", "kinds": ["masa"]}).locale
        'ne-Deva-NP'
        """
        return Lexicon._of(json.loads(self._context.inner.intl_lexicon(json.dumps(request))))

    def lookup(self, request: LookupRequest) -> "Lookup":
        """The catalogue members a text may name: each span with every
        member it may name, never a guess. `start` and `end` count code
        points.

        >>> [c.key for c in sdk.intl.lookup({"text": "आज एकादशी", "kinds": ["tithi"]}).matches[0].candidates]
        ['tithi.KRISHNA_EKADASHI', 'tithi.SHUKLA_EKADASHI']
        """
        return Lookup._of(json.loads(self._context.inner.intl_lookup(json.dumps(request))))

    def dates(self, request: DatesRequest) -> "FoundDates":
        """The Bikram Sambat and Gregorian dates a text names, in
        Devanagari or Latin digits and any spelling of a month: each span
        with every reading of it, never a guess. `start` and `end` count
        code points.

        >>> sdk.intl.dates({"text": "२०८२ कात्तिक १५ गते"}).dates[0].readings[0].gregorian["day"]
        1
        """
        return FoundDates._of(json.loads(self._context.inner.intl_dates(json.dumps(request))))

    def transliterate(self, text: str, source: str = "Deva", into: str = "Latn") -> str:
        """Text from one script into another."""
        return self._context.inner.intl_transliterate(text, source, into)

    def load_pack(self, data: bytes) -> IntlLoaded:
        """Loads a locale pack's bytes into the engine."""
        return self._context.inner.intl_load_pack(data)

    @cached_property
    def messages(self) -> intl.Messages:
        """The typed accessors: every message of the SDK, by its key.

        ```python
        sdk.intl.messages.sdk.reason.graha_in_bhava(graha="graha.JUPITER", bhava=7)
        ```
        """
        return intl.Messages(_Renderer(self._context))


class KeysArea(_Area):
    """`sdk.keys` — the catalogue's keys and their packed ids."""

    def id(self, key: str) -> int:
        """The catalogue id a key stands for."""
        return self._context.inner.key_parse(key)

    def name(self, identifier: int) -> str:
        """The key an id stands for."""
        return self._context.inner.key_name(identifier)


class GeoArea(_Area):
    """`sdk.geo` — a place's IANA zone, ground height and ISO 3166 admin
    codes, from the context's geo provider (`03-design/geo-port.md`). The
    SDK never consults it on its own: a context has one only once `load`
    gives it a table."""

    def load(self, table: Union[Mapping[str, Any], str]) -> GeoSource:
        """Installs a geo table as this context's provider, in place of any
        it had: `{source, areas}`, each area a box `{south, west, north,
        east}` with any of `zone`, `height` and `admin`, written coarse to
        fine. Answers the table's source; a refused table, `INVALID_ARG`
        named under `geo`, leaves the provider as it was."""
        text = table if isinstance(table, str) else json.dumps(table)
        return cast(GeoSource, json.loads(self._context.inner.geo_load(text)))

    def resolve(self, request: PlaceRequest) -> ResolvedPlace:
        """A place resolved: the IANA zone, the ground height with its
        source, resolution and datum, the admin units coarse to fine with
        their ISO 3166 codes, and the provider's name and data version. A
        chart request's `place` takes it as it is, so a receipt replays
        without the provider. `CAPABILITY` on `geo` with no provider.

        >>> # place = sdk.geo.resolve({"latitudeDeg": 27.7172, "longitudeDeg": 85.324})
        >>> # place["zone"]  # 'Asia/Kathmandu'
        """
        return cast(ResolvedPlace, json.loads(self._context.inner.geo_resolve(json.dumps(request))))

    def search(self, request: PlaceSearch) -> List[Dict[str, Any]]:
        """The places matching a name in any script the provider's data
        holds, best first, as the provider ranks them
        (`03-design/geo-port.md` §12): `"Name, Parent"` puts the named
        parent's places first, and a `focus` prefers places near it. Each
        is `{place, score}`, the place `{id, name, nameLang, label, kind,
        level, code, latitudeDeg, longitudeDeg, population, parents}`.
        `CAPABILITY` on `geo` with no provider.

        >>> # sdk.geo.search({"query": "काठमाडौं", "lang": "en"})[0]["place"]["name"]
        >>> # 'Kathmandu'
        """
        return cast(List[Dict[str, Any]], json.loads(self._context.inner.geo_search(json.dumps(request))))

    def reverse(self, request: PlaceReverse) -> Dict[str, Any]:
        """The named places nearest a point, nearest first, and the admin
        units holding it, coarse to fine: `{near, admin}`. A level the data
        holds no outline for is absent, never a refusal."""
        return cast(Dict[str, Any], json.loads(self._context.inner.geo_reverse(json.dumps(request))))

    def names(self, request: PlaceNamesRequest) -> Dict[str, Any]:
        """A place's names, each with its language, script, type and origin,
        and the one chosen for each language asked: `{id, best, all}`."""
        return cast(Dict[str, Any], json.loads(self._context.inner.geo_names(json.dumps(request))))

    def place(self, request: PlaceLookup) -> Dict[str, Any]:
        """A place by its id, named in `lang`, with its id line, zone,
        population and landmark class: `{asked, place, moved}`, `moved` when
        the id asked was retired and `place` is the one that replaced it,
        whose id a caller stores instead; `place` None for an id the
        provider does not know."""
        return cast(Dict[str, Any], json.loads(self._context.inner.geo_place(json.dumps(request))))

    def list(self, request: PlaceListing) -> List[Dict[str, Any]]:
        """The places of a unit (its id or ISO 3166 code), by admin level
        and kind, ranked by population, each with `{people, kind}`, `kind`
        `COUNTED` or `MODELLED`."""
        return cast(List[Dict[str, Any]], json.loads(self._context.inner.geo_list(json.dumps(request))))


class FrameArea(_Area):
    """`sdk.frame` — the coordinate conventions a request is expressed in."""

    @property
    def canonical(self) -> Frame:
        """The SDK's canonical frame: apparent geocentric ecliptic of
        date, tropical."""
        return self._context.teistro.canonical_frame

    def pack(self, frame: Frame) -> int:
        """A frame's fields as the bits a position request carries."""
        return self._context.teistro.pack_frame(frame)

    def unpack(self, bits: int) -> Frame:
        """The frame a packed set of bits describes."""
        return self._context.teistro.unpack_frame(bits)


class ChartArea(_Area):
    """`sdk.chart` — a chart founded at an instant and a place."""

    def layout(self, key: Union[ChartLayout, str]) -> LayoutRow:
        """A layout this context can draw in, shipped or registered, as its
        row: a fresh mapping to copy, give a key of its own and register
        (`03-design/chart-geometry.md` §7f).

        `key` is a `ChartLayout`, or a layout's key, bare (`NORTH_INDIAN`)
        or full (`chart_layout.ACME_KERALA`).
        """
        named = key.full_key if isinstance(key, ChartLayout) else key
        row: LayoutRow = json.loads(
            self._context._through_provider(lambda: self._context.inner.chart_layout_row(named))
        )
        return row

    def disagreements(
        self,
        other: "Context",
        *,
        first: "ComparedBirth",
        second: Optional["ComparedBirth"] = None,
        at: Optional[float] = None,
    ) -> "ChartDisagreements":
        """**Where two charts disagree** (`03-design/chart-disagreements.md`):
        `first` founded under this context, `second` (the first's birth
        again when left out) under `other`, and only the facts that differ,
        each with both sides: the lagna's sign, each graha's sign, the
        Moon's nakshatra and pada, each dasha level's running lord at `at`
        (each birth's own when left out) and each rule one side holds and
        the other does not. Pass this context again as `other` to compare
        two births under one setting. A side naming no dasha system is
        read under Vimshottari; the rules are compared when either side
        names `rules`.

        >>> # engine = Plugin("/path/to/your-engine-adapter.so")  # your engine's adapter
        >>> # kp = Context(profile="kp-default", ephemeris=engine)
        >>> # birth = ComparedBirth(instant=2447000.25, place=kathmandu, utc_offset_seconds=20700)
        >>> # found = classical.chart.disagreements(kp, first=birth)
        >>> # found.lagna  # None when both lagnas fall in one sign
        """
        if not isinstance(other, Context):
            raise TeistroError(
                Status.INVALID_ARG, "disagreements compares this context with another Context", field="other"
            )
        asked: Dict[str, Any] = {"first": first._asked()}
        if second is not None:
            asked["second"] = second._asked()
        if at is not None:
            asked["at"] = at
        theirs = other.inner
        answered = self._context._through_provider(
            lambda: other._through_provider(lambda: self._context.inner.chart_disagreements(theirs, json.dumps(asked)))
        )
        return _chart_disagreements_answer(answered)

    def found(
        self,
        *,
        instant: float,
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        kind: ChartKind = ChartKind.NATAL,
        vargas: Sequence[Varga] = (),
        dashas: Sequence[Union[DashaSystem, str]] = (),
        drawings: Sequence[DrawingAsk] = (),
        theme: Optional[Theme] = None,
        rules: Optional[RuleRequest] = None,
        interpret: Optional[PlanRequest] = None,
        varsha: Optional[VarshaRequest] = None,
        gochar: Optional[GocharRequest] = None,
        hits: Optional[HitRequest] = None,
        sade_sati: Optional[SadeSatiRequest] = None,
        kp: Optional[KpRequest] = None,
        dignities: Optional[DignityRequest] = None,
        fortitudes: Optional[FortitudeRequest] = None,
        lots: Optional[Union[LotRequest, LotRules]] = None,
        considerations: Optional[Union[ConsiderationRequest, ConsiderationRules]] = None,
        perfection: Optional[PerfectionRequest] = None,
        progressions: Optional[ProgressionsRequest] = None,
        western_aspects: Optional[WesternAspectRequest] = None,
        western_configurations: Optional[WesternConfigurationRequest] = None,
        synastry: Optional[SynastryRequest] = None,
        parallels: Optional[ParallelRequest] = None,
        antiscia: Optional[AntisciaRequest] = None,
        midpoints: Optional[MidpointRequest] = None,
        western_houses: Optional[WesternHouseRequest] = None,
        harmonic: Optional[HarmonicRequest] = None,
        matching: Optional[MatchingRequest] = None,
        prashna: Optional[PrashnaRequest] = None,
        remedies: Optional[RemedyRequest] = None,
        lalkitab: Optional[LalKitabRequest] = None,
        sarvatobhadra: Optional[SarvatobhadraRequest] = None,
        tithi_pravesha: Optional[TithiPraveshaRequest] = None,
        masa_pravesha: Optional[MasaPraveshaRequest] = None,
        dossier: Optional[DossierRequest] = None,
        rectification: Optional[RectificationRequest] = None,
        aspects: bool = False,
        points: bool = False,
        houses: bool = False,
        ashtakavarga: bool = False,
        vimshopaka: bool = False,
        vaiseshikamsa: bool = False,
        dasha_phala: bool = False,
        jaimini: bool = False,
        avakahada: bool = False,
        moment: bool = False,
        outer_planets: bool = False,
        lilith: Optional[Lilith] = None,
        shadbala: bool = False,
        bhava_bala: bool = False,
        state: bool = False,
    ) -> Chart:
        """Founds a chart at an instant and a place.

        Everything but this is the context's settings, so two charts
        founded under one context are comparable and the settings hash
        says why. The clock is here because nothing else knows it: a
        chart's day runs from a local sunrise and its date is a civil
        date, and a longitude gives local *mean* time rather than a civil
        offset.

        A profile whose frame is topocentric needs a provider that
        answers topocentric natively; the completion's centre step is
        Phase 3's (`03-design/chart-at-the-boundary.md` §8).

        The clock is `utc_offset_seconds` or a `zone`, never both: a zone
        is read at the birth, so a Kathmandu birth of 1985 is on +05:30
        and one today on +05:45, which `Chart.utc_offset_seconds` says.
        """
        return self.found_many(
            instants=[instant],
            place=place,
            utc_offset_seconds=utc_offset_seconds,
            zone=zone,
            kind=kind,
            vargas=vargas,
            dashas=dashas,
            drawings=drawings,
            theme=theme,
            rules=rules,
            interpret=interpret,
            varsha=varsha,
            gochar=gochar,
            hits=hits,
            sade_sati=sade_sati,
            kp=kp,
            dignities=dignities,
            fortitudes=fortitudes,
            lots=lots,
            considerations=considerations,
            perfection=perfection,
            progressions=progressions,
            western_aspects=western_aspects,
            western_configurations=western_configurations,
            synastry=synastry,
            parallels=parallels,
            antiscia=antiscia,
            midpoints=midpoints,
            western_houses=western_houses,
            harmonic=harmonic,
            matching=matching,
            prashna=prashna,
            remedies=remedies,
            lalkitab=lalkitab,
            sarvatobhadra=sarvatobhadra,
            tithi_pravesha=tithi_pravesha,
            masa_pravesha=masa_pravesha,
            dossier=dossier,
            rectification=rectification,
            aspects=aspects,
            points=points,
            houses=houses,
            ashtakavarga=ashtakavarga,
            vimshopaka=vimshopaka,
            vaiseshikamsa=vaiseshikamsa,
            dasha_phala=dasha_phala,
            jaimini=jaimini,
            avakahada=avakahada,
            moment=moment,
            outer_planets=outer_planets,
            lilith=lilith,
            shadbala=shadbala,
            bhava_bala=bhava_bala,
            state=state,
        ).at(0)

    def found_many(
        self,
        *,
        instants: Sequence[float],
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        kind: ChartKind = ChartKind.NATAL,
        vargas: Sequence[Varga] = (),
        dashas: Sequence[Union[DashaSystem, str]] = (),
        drawings: Sequence[DrawingAsk] = (),
        theme: Optional[Theme] = None,
        rules: Optional[RuleRequest] = None,
        interpret: Optional[PlanRequest] = None,
        varsha: Optional[VarshaRequest] = None,
        gochar: Optional[GocharRequest] = None,
        hits: Optional[HitRequest] = None,
        sade_sati: Optional[SadeSatiRequest] = None,
        kp: Optional[KpRequest] = None,
        dignities: Optional[DignityRequest] = None,
        fortitudes: Optional[FortitudeRequest] = None,
        lots: Optional[Union[LotRequest, LotRules]] = None,
        considerations: Optional[Union[ConsiderationRequest, ConsiderationRules]] = None,
        perfection: Optional[PerfectionRequest] = None,
        progressions: Optional[ProgressionsRequest] = None,
        western_aspects: Optional[WesternAspectRequest] = None,
        western_configurations: Optional[WesternConfigurationRequest] = None,
        synastry: Optional[SynastryRequest] = None,
        parallels: Optional[ParallelRequest] = None,
        antiscia: Optional[AntisciaRequest] = None,
        midpoints: Optional[MidpointRequest] = None,
        western_houses: Optional[WesternHouseRequest] = None,
        harmonic: Optional[HarmonicRequest] = None,
        matching: Optional[MatchingRequest] = None,
        prashna: Optional[PrashnaRequest] = None,
        remedies: Optional[RemedyRequest] = None,
        lalkitab: Optional[LalKitabRequest] = None,
        sarvatobhadra: Optional[SarvatobhadraRequest] = None,
        tithi_pravesha: Optional[TithiPraveshaRequest] = None,
        masa_pravesha: Optional[MasaPraveshaRequest] = None,
        dossier: Optional[DossierRequest] = None,
        rectification: Optional[RectificationRequest] = None,
        aspects: bool = False,
        points: bool = False,
        houses: bool = False,
        ashtakavarga: bool = False,
        vimshopaka: bool = False,
        vaiseshikamsa: bool = False,
        dasha_phala: bool = False,
        jaimini: bool = False,
        avakahada: bool = False,
        moment: bool = False,
        outer_planets: bool = False,
        lilith: Optional[Lilith] = None,
        shadbala: bool = False,
        bhava_bala: bool = False,
        state: bool = False,
    ) -> ChartBatch:
        """Founds a chart at each of many instants, at one place, in one
        crossing.

        The founder shares the settings and the solar model across the
        batch, so a hundred instants cost one setup rather than a hundred
        — which is what a rectification pass wants. A batch of none is an
        empty result rather than an error.

        `vargas` names the divisional charts to compute, in the order to
        answer them; none by default, because a caller who wants a birth
        chart should not pay for twenty-one of them
        (`03-design/chart-reading.md` §4). `drawings` names charts to draw,
        each a `(ChartLayout, Varga)` pair with `Varga.D1` the founded chart,
        or that pair and the `ChartFrame` its houses count from, in the order
        to answer them. `dashas` names the dasha systems to
        compute, their periods to the settings' `dasha.depth`
        (`03-design/dasha-kernels.md`). `aspects` asks for the drishti.
        `lilith` names the lunar apogee to place beside the nine,
        `Lilith.MEAN` or `Lilith.OSCULATING`, each chart's read back as
        `Chart.lilith` (`03-design/lilith.md`). The clock is
        `utc_offset_seconds` or a `zone`, never both; a zone is read at each
        birth, so a batch across a clock change gives each chart its own
        offset, `Chart.utc_offset_seconds` (`03-design/time-and-timezone.md`
        §3.4).
        """
        offset, zone_json = _chart_clock(utc_offset_seconds, zone)
        request = ChartRequest(
            kind=kind,
            lilith=_lilith_of(lilith),
            instants=list(instants),
            latitude_deg=place.latitude_deg,
            longitude_deg=place.longitude_deg,
            altitude_m=place.altitude_m,
            utc_offset_seconds=offset,
            zone_json=zone_json,
            # The sections beside the foundation, which the SDK takes as
            # a bit set and nothing here writes as one
            # (`03-design/chart-reading.md` §5): a named argument each,
            # and one more as each crosses.
            sections=(CHART_ASPECTS if aspects else 0)
            | (CHART_POINTS if points else 0)
            | (CHART_HOUSES if houses else 0)
            | (CHART_ASHTAKAVARGA if ashtakavarga else 0)
            | (CHART_VIMSHOPAKA if vimshopaka else 0)
            | (CHART_VAISESHIKAMSA if vaiseshikamsa else 0)
            | (CHART_DASHA_PHALA if dasha_phala else 0)
            | (CHART_JAIMINI if jaimini else 0)
            | (CHART_AVAKAHADA if avakahada else 0)
            | (CHART_MOMENT if moment else 0)
            | (CHART_OUTER if outer_planets else 0)
            | (CHART_SHADBALA if shadbala else 0)
            | (CHART_BHAVA_BALA if bhava_bala else 0)
            | (CHART_STATE if state else 0),
            vargas=list(vargas),
            dashas=_dasha_ids(dashas, self._context._registered_dashas),
            drawings=_drawing_bits(drawings, self._context._registered_layouts),
            theme_json=_theme_json(theme),
            rules_json=_rules_json(rules),
            interpret_json=_interpret_json(interpret),
            varsha_json=_varsha_json(varsha),
            gochar_json=_gochar_json(gochar),
            hits_json=_hits_json(hits),
            sade_sati_json=_sade_sati_json(sade_sati),
            kp_json=_kp_json(kp),
            dignities_json=_dignities_json(dignities),
            fortitudes_json=_fortitudes_json(fortitudes),
            lots_json=_lots_json(lots),
            considerations_json=_considerations_json(considerations),
            perfection_json=_perfection_json(perfection),
            progressions_json=_progressions_json(progressions),
            western_aspects_json=_western_aspects_json(western_aspects),
            western_configurations_json=_western_configurations_json(western_configurations),
            synastry_json=_synastry_json(synastry),
            parallels_json=_record_json(parallels, "parallels", "{'orbDeg': 1}"),
            antiscia_json=_antiscia_json(antiscia),
            midpoints_json=_record_json(midpoints, "midpoints", "{'orbDeg': 1}"),
            western_houses_json=_record_json(
                _written(western_houses) if isinstance(western_houses, Mapping) else western_houses,
                "western_houses",
                "{'system': HouseSystem.KOCH}",
            ),
            harmonic_json=_record_json(harmonic, "harmonic", "{'number': 9}"),
            matching_json=_matching_json(matching),
            prashna_json=_record_json(prashna, "prashna", "{'question': {'house': 7}}"),
            remedies_json=_record_json(remedies, "remedies", "{'at': 2460676.5}"),
            lalkitab_json=_lalkitab_json(lalkitab),
            sarvatobhadra_json=_record_json(sarvatobhadra, "sarvatobhadra", "{'instants': [2460676.5]}"),
            tithi_pravesha_json=_record_json(tithi_pravesha, "tithiPravesha", "{'through': 40}"),
            masa_pravesha_json=_masa_pravesha_json(masa_pravesha),
            dossier_json=_record_json(dossier, "dossier", "{'sections': ['GRAHAS', 'DASHAS'], 'at': 2460676.5}"),
            rectification_json=_record_json(rectification, "rectification", "{'purify': {'minutes': 30}}"),
        )
        return ChartBatch(
            decode_charts(self._context._through_provider(lambda: self._context.inner.chart_found(request))),
            self._context._dasha_names,
        )


    def rashifal(
        self,
        request: "RashifalRequest",
        baseline: Optional[str] = None,
        plans: bool = False,
        readings: bool = False,
    ) -> "RashifalSealed":
        """One period of civil days at a place read for each of the twelve
        signs (`03-design/rashifal.md`): the sky at sunrise on the middle
        day, or at `snapshot`'s clock time; each sign's gochar from
        Phaladeepika ch. 26, Saturn's standing from it, and every ingress
        and station of the period counted from it. With `baseline`
        (`"DAILY"`, `"WEEKLY"`, `"MONTHLY"` or `"YEARLY"`), each sign's score
        as the baseline engine reckons it, `BASELINE` and unsourced (C361).
        With `plans`, each sign's reading in words: twelve plans, Aries to
        Pisces, each a list of `PlanItem` that `sdk.intl.render(item["key"],
        item["params"])` says. With `readings` (and a `baseline` period),
        each sign in the reading voice (`03-design/rashifal-reading.md`):
        twelve `ReadingPlan`s whose items name the facts they rest on.

        >>> # week = ctx.chart.rashifal({"first": first, "last": last, "place": place, "utcOffsetSeconds": 20700}, "WEEKLY")
        >>> # leo = next(r for r in week.period.readings if r.rashi is Rashi.LEO)
        >>> # sealed = week.provenance.input_hash
        """
        many = self.rashifal_many([request], baseline, plans, readings)
        one = many.value[0]
        return RashifalSealed(
            period=one.period,
            baseline=one.baseline,
            plans=one.plans,
            readings=one.readings,
            provenance=many.provenance,
        )

    def rashifal_many(
        self,
        requests: Sequence["RashifalRequest"],
        baseline: Optional[str] = None,
        plans: bool = False,
        readings: bool = False,
    ) -> "RashifalAnswers":
        """Many periods, each read as `rashifal` reads it alone, under one
        founder, as the envelope: the answers in the requests' order and the
        batch's provenance."""
        if isinstance(requests, Mapping) or not isinstance(requests, Sequence):
            raise TeistroError(
                Status.INVALID_ARG,
                "requests is a list of rashifal periods, such as [{'first': date, 'place': place, 'utcOffsetSeconds': 20700}]",
                field="requests",
            )
        asked: Dict[str, Any] = {"periods": [_rashifal_period_asked(one) for one in requests]}
        if baseline is not None:
            asked["baseline"] = baseline
        if plans:
            asked["plans"] = True
        if readings:
            asked["readings"] = True
        answered = self._context._through_provider(lambda: self._context.inner.rashifal(json.dumps(asked)))
        envelope = json.loads(answered)
        return RashifalAnswers(
            value=tuple(_rashifal_answer(one) for one in envelope["value"]),
            provenance=decode_provenance(envelope["provenance"]),
        )

    def mundane(
        self,
        *,
        kind: Union[MundaneKind, str],
        place: Observer,
        year: Optional[int] = None,
        from_instant: Optional[float] = None,
        ingress: Optional[Union[MundaneKind, str]] = None,
        event: Optional["MundaneEvent"] = None,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
    ) -> "MundaneChart":
        """A mundane chart (`03-design/mundane-charts.md`): the moment its
        kind names (an ingress, the lunation before one, an eclipse, a great
        conjunction, or an event on record), found by the SDK's own
        searches, and the chart cast for it at `place`, `ChartKind.MUNDANE`
        (`ChartKind.EVENT` for an event). The moment is sealed by the
        chart cast there, with the request as its input. The clock is
        `utc_offset_seconds`, 0 by default, or a `zone` read at the moment."""
        asked: Dict[str, Any] = {
            "kind": _member_key(kind),
            "latitudeDeg": float(place.latitude_deg),
            "longitudeDeg": float(place.longitude_deg),
            "altitudeM": float(place.altitude_m),
            **_clock_fields(0 if zone is None and utc_offset_seconds is None else utc_offset_seconds, zone),
        }
        if year is not None:
            asked["year"] = year
        if from_instant is not None:
            asked["from"] = from_instant
        if ingress is not None:
            asked["ingress"] = _member_key(ingress)
        if event is not None:
            asked["event"] = dict(event)
        answered = self._context._through_provider(lambda: self._context.inner.chart_mundane(json.dumps(asked)))
        envelope = json.loads(answered)
        value = envelope["value"]
        found = _member(MundaneKind, value["kind"])
        chart = self.found(
            instant=value["instant"],
            place=Observer(
                latitude_deg=Latitude(value["latitudeDeg"]),
                longitude_deg=Longitude(value["longitudeDeg"]),
                altitude_m=Altitude(value["altitudeM"]),
            ),
            utc_offset_seconds=value["utcOffsetSeconds"],
            kind=ChartKind.EVENT if found is MundaneKind.EVENT else ChartKind.MUNDANE,
        )
        before = value.get("ingress")
        solar = value.get("solarEclipse")
        lunar = value.get("lunarEclipse")
        return MundaneChart(
            kind=found,
            instant=value["instant"],
            ingress=None
            if before is None
            else MundaneIngress(kind=_member(MundaneKind, before["kind"]), instant=before["instant"]),
            solar_eclipse=None if solar is None else _member(SolarEclipseKind, solar),
            lunar_eclipse=None if lunar is None else _member(LunarEclipseKind, lunar),
            name=value.get("name"),
            source=value.get("source"),
            chart=chart,
            provenance=decode_provenance(envelope["provenance"]),
        )

    def relocated(
        self,
        *,
        instant: float,
        places: Sequence[Observer],
        house_system: Optional[Union[HouseSystem, str]] = None,
    ) -> "Relocation":
        """A chart's instant recast at other places
        (`03-design/astrocartography.md`): each place's ascendant,
        midheaven and twelve cusps, in this context's zodiac. The grahas
        stand where they stood; only the angles and the houses move."""
        asked: Dict[str, Any] = {
            "instant": instant,
            "places": [
                {
                    "latitudeDeg": float(one.latitude_deg),
                    "longitudeDeg": float(one.longitude_deg),
                    "altitudeM": float(one.altitude_m),
                }
                for one in places
            ],
        }
        if house_system is not None:
            asked["houseSystem"] = _member_key(house_system)
        answered = self._context._through_provider(lambda: self._context.inner.chart_relocated(json.dumps(asked)))
        envelope = json.loads(answered)
        value = envelope["value"]
        return Relocation(
            instant=value["instant"],
            obliquity_deg=value["obliquityDeg"],
            places=tuple(
                RelocatedChart(
                    latitude_deg=one["latitudeDeg"],
                    longitude_deg=one["longitudeDeg"],
                    altitude_m=one["altitudeM"],
                    ascendant_deg=one["ascendantDeg"],
                    midheaven_deg=one["midheavenDeg"],
                    cusps_deg=tuple(one["cuspsDeg"]),
                    house_system=_member(HouseSystem, one["houseSystem"]),
                )
                for one in value["places"]
            ),
            provenance=decode_provenance(envelope["provenance"]),
        )

    def astrocartography(
        self,
        *,
        instant: float,
        bodies: Optional[Sequence[Union[Graha, str]]] = None,
        projection: Optional[Projection] = None,
        step_deg: Optional[float] = None,
        latitude_limit_deg: Optional[float] = None,
    ) -> "Astrocartography":
        """The astrocartography lines at an instant
        (`03-design/astrocartography.md`): each body's MC, IC, ASC and DSC
        lines as `(longitude_deg, latitude_deg)` points from south to north.
        A rising or setting line stops at its `polar_limit_deg`. Every point
        is on its angle, read back through a chart cast there, to
        `tolerance_deg`. `projection` is `IN_MUNDO` (the default) or
        `ZODIACAL`."""
        asked: Dict[str, Any] = {"instant": instant}
        if bodies is not None:
            asked["bodies"] = [_member_key(one) for one in bodies]
        if projection is not None:
            asked["projection"] = projection
        if step_deg is not None:
            asked["stepDeg"] = step_deg
        if latitude_limit_deg is not None:
            asked["latitudeLimitDeg"] = latitude_limit_deg
        answered = self._context._through_provider(
            lambda: self._context.inner.chart_astrocartography(json.dumps(asked))
        )
        envelope = json.loads(answered)
        value = envelope["value"]
        return Astrocartography(
            instant=value["instant"],
            projection=value["projection"],
            step_deg=value["stepDeg"],
            latitude_limit_deg=value["latitudeLimitDeg"],
            tolerance_deg=value["toleranceDeg"],
            greenwich_ramc_deg=value["greenwichRamcDeg"],
            obliquity_deg=value["obliquityDeg"],
            lines=tuple(
                AstroLine(
                    body=_member(Graha, line["body"]),
                    angle=line["angle"],
                    points=tuple((point[0], point[1]) for point in line["points"]),
                    polar_limit_deg=line.get("polarLimitDeg"),
                )
                for line in value["lines"]
            ),
            provenance=decode_provenance(envelope["provenance"]),
        )

class AlmanacArea(_Area):
    """`sdk.almanac` — a day, or a run of days, with its limbs.

    The boundary calls this `panchanga`; the area takes the consumer's
    word, because an almanac is what the operation answers and a
    panchanga is one tradition's name for five of its limbs
    (`03-design/surface-areas.md`).
    """

    def of(
        self,
        *,
        from_date: CalendarDate,
        to_date: CalendarDate,
        place: Observer,
        utc_offset_seconds: int,
        muhurta: Optional[MuhurtaRequest] = None,
        festivals: Optional[FestivalRequest] = None,
        years: bool = False,
        eclipses: bool = False,
        nepal_sambat: bool = False,
        lagnas: bool = False,
        homa_ahuti: bool = False,
        markers: bool = False,
        gowri: bool = False,
        velas: bool = False,
        uncertainty: bool = False,
        sky: bool = False,
        sky_step_minutes: int = 0,
        days: bool = True,
    ) -> Almanac:
        """The almanac of every day in a range, at one place.

        A **range** rather than a list of dates, because consecutive days
        share a boundary — day *n*'s next sunrise is day *n+1*'s sunrise
        — so a month of days costs much less than thirty days computed
        separately. A range holding more than a year and a day is refused
        by name. `muhurta` runs a search over the same days, answered as
        `Almanac.muhurta`, and `festivals` the rules whose days fall in
        them, answered as `Almanac.festivals`; the days are founded once
        for both. `years=True` answers the lunar years the days fall in, as
        `Almanac.years`, and `eclipses=True` the eclipses whose greatest
        moment falls in them with how the place sees each, as
        `Almanac.eclipses`, and `nepal_sambat=True` each day's Nepal Sambat
        date, as `Almanac.nepal_sambat`. `lagnas=True` gives each day its
        lagna table, as `AlmanacDay.lagnas`: every sign rising from sunrise
        to the next sunrise, from the ascendant `panchanga.lagna_table`
        names, some four hundred ascendants a day, so only on asking.
        `sky=True` answers each day's sky, as `Almanac.sky`, at
        `sky_step_minutes`, 1 to 240, ten when left at zero.
        `homa_ahuti=True` gives each day its homa ahuti, as
        `AlmanacDay.homa_ahuti`: the Sun's stars cost a search a day does
        not otherwise make, so only on asking. `markers=True` gives each
        day its ganda mula, gandanta and vinchudo, as `AlmanacDay.markers`,
        and `gowri=True` its Gowri panchangam, as `AlmanacDay.gowri`.
        `velas=True` gives each day its vara vela, kaala vela and kaala
        ratri, as `AlmanacDay.velas` (#533).
        `uncertainty=True` gives each day its times' ± band from Delta T,
        as `AlmanacDay.uncertainty` (SR-104).
        `days=False` leaves the days out
        and answers only what is asked beside them; festivals alone are
        then founded as only what their rules read, which is what
        `AlmanacArea.festivals` asks.
        """
        return self._range(
            from_date,
            to_date,
            place,
            utc_offset_seconds,
            None,
            muhurta,
            festivals,
            (PANCHANGA_YEARS if years else 0)
            | (PANCHANGA_ECLIPSES if eclipses else 0)
            | (PANCHANGA_NEPAL_SAMBAT if nepal_sambat else 0)
            | (PANCHANGA_LAGNAS if lagnas else 0)
            | (PANCHANGA_HOMA_AHUTI if homa_ahuti else 0)
            | (PANCHANGA_MARKERS if markers else 0)
            | (PANCHANGA_GOWRI if gowri else 0)
            | (PANCHANGA_VELAS if velas else 0)
            | (PANCHANGA_UNCERTAINTY if uncertainty else 0)
            | (PANCHANGA_SKY if sky else 0)
            | (0 if days else PANCHANGA_WITHOUT_DAYS),
            sky_step_minutes,
        )

    def in_zone(
        self,
        *,
        from_date: CalendarDate,
        to_date: CalendarDate,
        place: Observer,
        zone: ZoneSpec,
        muhurta: Optional[MuhurtaRequest] = None,
        festivals: Optional[FestivalRequest] = None,
        years: bool = False,
        eclipses: bool = False,
        nepal_sambat: bool = False,
        lagnas: bool = False,
        homa_ahuti: bool = False,
        markers: bool = False,
        gowri: bool = False,
        velas: bool = False,
        uncertainty: bool = False,
        sky: bool = False,
        sky_step_minutes: int = 0,
        days: bool = True,
    ) -> Almanac:
        """`of` on a zone's clock: each day on its own offset, and
        the provenance names the zone's offset, source and era at the first
        day (`03-design/time-and-timezone.md` §3.4). A range crossing a
        clock change is refused on `zone` when a section is asked beside the
        days, since a section reckons on one offset."""
        return self._range(
            from_date,
            to_date,
            place,
            0,
            _zone_json(zone),
            muhurta,
            festivals,
            (PANCHANGA_YEARS if years else 0)
            | (PANCHANGA_ECLIPSES if eclipses else 0)
            | (PANCHANGA_NEPAL_SAMBAT if nepal_sambat else 0)
            | (PANCHANGA_LAGNAS if lagnas else 0)
            | (PANCHANGA_HOMA_AHUTI if homa_ahuti else 0)
            | (PANCHANGA_MARKERS if markers else 0)
            | (PANCHANGA_GOWRI if gowri else 0)
            | (PANCHANGA_VELAS if velas else 0)
            | (PANCHANGA_UNCERTAINTY if uncertainty else 0)
            | (PANCHANGA_SKY if sky else 0)
            | (0 if days else PANCHANGA_WITHOUT_DAYS),
            sky_step_minutes,
        )

    def _range(
        self,
        from_date: CalendarDate,
        to_date: CalendarDate,
        place: Observer,
        utc_offset_seconds: int,
        zone_json: Optional[str],
        muhurta: Optional[MuhurtaRequest],
        festivals: Optional[FestivalRequest],
        sections: int,
        sky_step_minutes: int,
    ) -> Almanac:
        request = PanchangaRequest(
            calendar=from_date.calendar,
            sky_step_minutes=sky_step_minutes,
            from_year=from_date.year,
            from_month=from_date.month,
            from_day=from_date.day,
            to_year=to_date.year,
            to_month=to_date.month,
            to_day=to_date.day,
            latitude_deg=place.latitude_deg,
            longitude_deg=place.longitude_deg,
            altitude_m=place.altitude_m,
            utc_offset_seconds=utc_offset_seconds,
            muhurta_json=_muhurta_json(muhurta),
            festivals_json=_festivals_json(festivals),
            zone_json=zone_json,
            sections=sections,
        )
        return Almanac(
            decode_panchanga(
                self._context._through_provider(lambda: self._context.inner.panchanga_days(request))
            )
        )

    def festivals(
        self,
        *,
        from_date: CalendarDate,
        to_date: CalendarDate,
        place: Observer,
        utc_offset_seconds: int,
        festivals: FestivalRequest,
    ) -> FestivalAnswer:
        """The days a set of festival rules falls on in a range, at one place
        (`03-design/festival-rules.md` §7.5), **without the days**: each day
        founded as only what the rules read, so a year costs a fraction of
        the year's almanac and answers exactly what `of(..., festivals=)`
        does. Each observance's `margin_seconds` says how far the place can
        move before its day can change; keep the answer under its
        provenance's answer key."""
        answer = self.of(
            from_date=from_date,
            to_date=to_date,
            place=place,
            utc_offset_seconds=utc_offset_seconds,
            festivals=festivals,
            days=False,
        ).festivals
        if answer is None:
            raise TeistroError(Status.INTERNAL, "a request with festivals answered none")
        return answer

    def published_from_signed(
        self, pack: bytes, signature: bytes, key: bytes, at_least: int = 0
    ) -> PublishedSet:
        """A published set read from a signed pack
        (`03-design/published-overrides.md` §5), ready for a
        :class:`FestivalRequest`'s `published`: `pack` the set's exact
        bytes, `signature` the publisher's detached Ed25519 signature over
        them (64 bytes) and `key` the publisher's public key (32 bytes),
        which the app fixes at its own build; the SDK embeds none. A version
        under `at_least`, the newest the app has applied, is refused, so a
        replayed pack cannot roll a correction back.

        Raises :class:`TeistroError` `INVALID_ARG` on `key`, `signature`,
        `version` or the set's own field, naming what is wrong."""
        verified: PublishedSet = json.loads(
            self._context.inner.published_verify(pack, signature, key, at_least)
        )
        return verified

    def change_pack(self) -> Optional["ChangePackInfo"]:
        """The change pack this context's almanac reads its days from
        (`03-design/change-packs.md`), or `None`. A pack changes no value, only how
        soon a day is answered."""
        raw = json.loads(self._context.inner.almanac_change_pack())
        return None if raw is None else _change_pack_info(raw)

    def load_change_pack(self, pack: bytes, signature: bytes, key: bytes) -> "ChangePackInfo":
        """Puts a signed change pack under this context, in place of any it had:
        `pack` its exact bytes, `signature` the
        publisher's detached Ed25519 signature over them (64 bytes) and
        `key` the publisher's public key (32 bytes), which the app fixes at
        its own build; the SDK embeds none.

        Raises :class:`TeistroError` `INVALID_ARG` on `key`, `signature`,
        the pack's own part, or `sky` for a pack of another sky;
        `CAPABILITY` with no ephemeris. The context
        stays as it was."""
        return _change_pack_info(json.loads(self._context.inner.almanac_load_change_pack(pack, signature, key)))

    def sunrise_pack(self) -> Optional["SunrisePackInfo"]:
        """The sunrise pack this context's days read their places' sunrises from
        (`03-design/sunrise-packs.md`), or `None`. A pack changes no value, only how
        soon a day is answered."""
        raw = json.loads(self._context.inner.almanac_sunrise_pack())
        return None if raw is None else _sunrise_pack_info(raw)

    def load_sunrise_pack(self, pack: bytes, signature: bytes, key: bytes) -> "SunrisePackInfo":
        """Puts a signed sunrise pack under this context, beside a change pack and in place of any sunrise pack it had:
        `pack` its exact bytes, `signature` the
        publisher's detached Ed25519 signature over them (64 bytes) and
        `key` the publisher's public key (32 bytes), which the app fixes at
        its own build; the SDK embeds none.

        Raises :class:`TeistroError` `INVALID_ARG` on `key`, `signature`,
        the pack's own part, or `sky` for a pack of another sky, sunrise convention or horizon;
        `CAPABILITY` with no ephemeris. The context
        stays as it was."""
        return _sunrise_pack_info(json.loads(self._context.inner.almanac_load_sunrise_pack(pack, signature, key)))

    def day(
        self,
        *,
        date: CalendarDate,
        place: Observer,
        utc_offset_seconds: int,
        lagnas: bool = False,
        homa_ahuti: bool = False,
    ) -> AlmanacDay:
        """The almanac of one day, which is the range of one unwrapped;
        `lagnas=True` with its lagna table and `homa_ahuti=True` with its
        homa ahuti, as `Almanac.of` says."""
        return self.of(
            from_date=date,
            to_date=date,
            place=place,
            utc_offset_seconds=utc_offset_seconds,
            lagnas=lagnas,
            homa_ahuti=homa_ahuti,
        ).at(0)

    def pakshi(
        self,
        *,
        from_date: CalendarDate,
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        native: Union[PakshiBirdNative, PakshiStarNative],
        to_date: Optional[CalendarDate] = None,
        rules: Optional[PakshiRules] = None,
    ) -> "PakshiDays":
        """A native's bird read over every day from `from_date` to
        `to_date` (the first when left out) under Pancha Pakshi
        (`03-design/pakshi.md`): each day's ten yamas from the almanac's
        own sunrise, sunset and next sunrise, with the bird's activity and
        its timed sub-periods. A day the Sun does not both rise and set has
        no reading. A native that is both a bird and a star, or neither, is
        refused as `pakshi.native.bird` or `pakshi.native.nakshatra`. The
        answer is the envelope: the days, and the provenance that sealed the
        request.

        The clock is `utc_offset_seconds` or a `zone`, never both; a zone
        is read at each instant's offset then.

        >>> # days = ctx.almanac.pakshi(from_date=date, place=madras, utc_offset_seconds=19800,
        >>> #     native={"nakshatra": Nakshatra.UTTARA_ASHADHA, "paksha": Paksha.SHUKLA})
        """

        def parts(day: CalendarDate) -> Dict[str, int]:
            return {"year": day.year, "month": day.month, "day": day.day}

        if not isinstance(native, Mapping):
            raise TeistroError(
                Status.INVALID_ARG, "native is {'bird': ...} or {'nakshatra': ..., 'paksha': ...}", field="native"
            )
        whose = {key: _member_key(value) if key in ("nakshatra", "paksha") else value for key, value in native.items()}
        asked: Dict[str, Any] = {
            "calendar": from_date.calendar.key,
            "first": parts(from_date),
            "latitudeDeg": place.latitude_deg,
            "longitudeDeg": place.longitude_deg,
            "altitudeM": place.altitude_m,
            **_clock_fields(utc_offset_seconds, zone),
            "native": whose,
        }
        if to_date is not None:
            asked["last"] = parts(to_date)
        if rules is not None:
            asked["rules"] = dict(rules)
        answered = self._context._through_provider(lambda: self._context.inner.pakshi(json.dumps(asked)))
        envelope = json.loads(answered)
        return PakshiDays(
            value=tuple(_pakshi_day(one) for one in envelope["value"]),
            provenance=decode_provenance(envelope["provenance"]),
        )

    def sankalpa(
        self,
        *,
        at: float,
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        ayana: Literal["SIDEREAL", "TROPICAL"] = "SIDEREAL",
    ) -> "SankalpaAnswer":
        """**The time a sankalpa recites** at the instant `at`, a UTC
        Julian day, and a place (`03-design/sankalpa.md`): the samvatsara,
        ayana, ritu, lunar month and vara as the sunrise of the day holding
        the instant has them, and the paksha, tithi, nakshatra, yoga,
        karana and the Sun's, Moon's and Jupiter's signs as they stand at
        the instant. A rite before dawn recites the day before's. `ayana`
        turns at Makara and Karka sankranti (`"SIDEREAL"`) or at the
        solstices (`"TROPICAL"`).

        The clock is `utc_offset_seconds` or a `zone`, never both; a zone
        is read at each instant's offset then.

        >>> # found = ctx.almanac.sankalpa(at=2461055.59375, place=kathmandu, utc_offset_seconds=20700)
        >>> # found.value.tithi  # Tithi.KRISHNA_DWADASHI
        """
        asked: Dict[str, Any] = {
            "at": at,
            "latitudeDeg": place.latitude_deg,
            "longitudeDeg": place.longitude_deg,
            "altitudeM": place.altitude_m,
            **_clock_fields(utc_offset_seconds, zone),
            "ayana": ayana,
        }
        answered = self._context._through_provider(lambda: self._context.inner.almanac_sankalpa(json.dumps(asked)))
        return _sankalpa_answer(answered)

    def sankalpa_words(self, request: SankalpaWordsRequest) -> "SankalpaWordsAnswer":
        """**The sankalpa in words** (`03-design/sankalpa.md` §5): a
        tradition's template (`tradition`, `"sdk.sankalpa.himavatkhande"`
        when left out, or a key a loaded pack carries) filled with the time
        `almanac.sankalpa` reckons at the instant and place, and the
        performer, gotra, purpose, river, holy ground and pitris in
        `slots`, in `locale` or the context's. The request is the wire's,
        `latitudeDeg` and the rest; a refusal is named under
        `sankalpaWords`.

        >>> # said = ctx.almanac.sankalpa_words({"at": 2461055.59375, "latitudeDeg": 27.7172,
        >>> #     "longitudeDeg": 85.324, "utcOffsetSeconds": 20700, "locale": "sa-Deva",
        >>> #     "slots": {"performer": "हरिनाथशर्मा", "gotra": "कौण्डिन्य", "purpose": "गणेशपूजनम्"}})
        >>> # said.value.text  # 'हरिः ॐ तत्सत् …'
        """
        answered = self._context._through_provider(
            lambda: self._context.inner.almanac_sankalpa_words(json.dumps(request))
        )
        envelope = json.loads(answered)
        value = envelope["value"]
        return SankalpaWordsAnswer(
            value=SankalpaWords(
                tradition=value["tradition"],
                locale=value["locale"],
                params=value["params"],
                text=value["text"],
            ),
            provenance=decode_provenance(envelope["provenance"]),
        )

    def ashauch(
        self,
        *,
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        request: "AshauchRequest",
        table: Optional["AshauchTable"] = None,
        tradition: Optional["AshauchTradition"] = None,
    ) -> "AshauchAnswer":
        """**The period of impurity after a birth or a death** at a place
        (`03-design/ashauch.md`): from when, until when, and by which
        clause. The span is a count of sunrise days, the day the event
        falls in the first and an event at night given to a day by the
        table's night rule; `n` days end at the sunrise that begins day
        `n + 1`. `request` and `table` (the *Dharmasindhu*'s when left out)
        cross as written, so a key the SDK does not read is refused by
        name; `tradition` names a table the SDK ships (`"MITAKSHARA"`),
        never beside `table`; a period already running goes in `request["during"]`, each
        one an earlier answer's `value.running()`.

        The clock is `utc_offset_seconds` or a `zone`, never both; a zone
        is read at each instant's offset then.

        >>> # found = ctx.almanac.ashauch(place=kathmandu, utc_offset_seconds=20700, request={
        >>> #     "key": "grandfather", "relation": "SAPINDA",
        >>> #     "event": {"event": "DEATH", "at": 2461051.677083}})  # 2026-01-11 10:00 in Kathmandu
        >>> # found.value.clause["clause"], found.value.days  # ("RELATION", 10)
        """
        asked: Dict[str, Any] = {
            "latitudeDeg": place.latitude_deg,
            "longitudeDeg": place.longitude_deg,
            "altitudeM": place.altitude_m,
            **_clock_fields(utc_offset_seconds, zone),
            "request": request,
        }
        if table is not None:
            asked["table"] = table
        if tradition is not None:
            asked["tradition"] = tradition
        answered = self._context._through_provider(lambda: self._context.inner.almanac_ashauch(json.dumps(asked)))
        return _ashauch_answer(answered)

    def household(
        self,
        *,
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        household: "Household",
        table: Optional["AshauchTable"] = None,
        tradition: Optional["AshauchTradition"] = None,
    ) -> "HouseholdAnswer":
        """**A household's periods of impurity** at a place
        (`03-design/ashauch.md` §11): several births and deaths and
        several observers in one request. Each observer's `ties` name an
        event by its key and the observer's relation to it; they are read
        in the order the news reached that observer, each against the ones
        before it (DS p. 305: the news, not the event, decides).
        `household`, `table` and `tradition` cross as written, so a key the
        SDK does not read is refused by name under `household`.

        The clock is `utc_offset_seconds` or a `zone`, never both; a zone
        is read at each instant's offset then.

        >>> # found = ctx.almanac.household(place=kathmandu, utc_offset_seconds=20700, household={
        >>> #     "events": [{"key": "grandfather", "event": {"event": "DEATH", "at": 2461051.677083}}],
        >>> #     "observers": [{"key": "son", "ties": [{"event": "grandfather", "relation": "CHILD"}]}]})
        >>> # found.value.observers[0].periods[0].days  # 10
        """
        asked: Dict[str, Any] = {
            "latitudeDeg": place.latitude_deg,
            "longitudeDeg": place.longitude_deg,
            "altitudeM": place.altitude_m,
            **_clock_fields(utc_offset_seconds, zone),
            "household": household,
        }
        if table is not None:
            asked["table"] = table
        if tradition is not None:
            asked["tradition"] = tradition
        answered = self._context._through_provider(lambda: self._context.inner.almanac_household(json.dumps(asked)))
        return _household_answer(answered)

    def ashauch_kin(self, *, kin: "KinAsked", table: Optional["KinTable"] = None) -> Kin:
        """**The ashauch relation a path in a family gives**
        (`03-design/ashauch.md` §10): the steps from the observer to the
        one who died or was born (`FATHER`, `MOTHER`, `SON`, `DAUGHTER`,
        `HUSBAND`, `WIFE`), read as the *Dharmasindhu* counts kin (pp.
        299–302). Needs no place or ephemeris; a path that steps back, or
        a fact a row turns on and `kin` leaves out, is refused by name
        under `kin`.

        >>> # found = ctx.almanac.ashauch_kin(kin={"path": ["FATHER", "SON"], "observer": {"sex": "MALE"}})
        >>> # found.relation, found.degree.observer  # ("SAPINDA", 2)
        """
        asked: Dict[str, Any] = {"kin": kin}
        if table is not None:
            asked["table"] = table
        raw = json.loads(self._context.inner.almanac_ashauch_kin(json.dumps(asked)))
        degree = raw.get("degree")
        return Kin(
            relation=raw.get("relation"),
            keeps=raw["keeps"],
            degree=None
            if degree is None
            else KinDegree(observer=degree["observer"], person=degree["person"], reach=degree["reach"]),
            within_girls_reach=raw.get("withinGirlsReach"),
            clause=raw["clause"],
            table=raw["table"],
        )

    def ashauch_rite(self, *, rite: "AshauchRiteAsked", table: Optional["AshauchRiteTable"] = None) -> AshauchRiteAnswer:
        """**Whether a rite may go on during a period of impurity**
        (`03-design/ashauch.md` §12): `GOES_ON`, `IN_PART` or `BARRED`,
        what opens the rite and the clause, from the *Dharmasindhu*'s
        exceptions (pp. 309–310) when no `table` is given. Needs no place
        or ephemeris.

        >>> # found = ctx.almanac.ashauch_rite(rite={"rite": "MARRIAGE", "begun": True, "noOtherWay": True})
        >>> # found.verdict  # "GOES_ON"
        """
        asked: Dict[str, Any] = {"rite": rite}
        if table is not None:
            asked["table"] = table
        raw = json.loads(self._context.inner.almanac_ashauch_rite(json.dumps(asked)))
        return AshauchRiteAnswer(
            rite=raw["rite"],
            verdict=raw["verdict"],
            beginning=raw.get("beginning"),
            row=raw["row"],
            clause=raw["clause"],
            table=raw["table"],
        )

    def death_time(
        self,
        *,
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        at: float,
        cremated_at: Optional[float] = None,
        table: Optional["DeathTimeTable"] = None,
    ) -> "DeathTimeAnswer":
        """**The death-time check** at a place (`03-design/death-time.md`):
        at the death and at the burning, the nakshatra, tithi, vara and
        the Moon's sign, whether it is the panchaka, the nakshatra's feet
        and any pushkara yoga; and the rites the *Dharmasindhu* ties to
        them (pp. 334–335), each with its clause. With no `cremated_at`
        the burning is taken to fall as the death did; one before the
        death is refused as `deathTime.crematedAt`.

        The clock is `utc_offset_seconds` or a `zone`, never both; a zone
        is read at each instant's offset then.

        >>> # found = ctx.almanac.death_time(place=kathmandu, utc_offset_seconds=20700, at=2461051.677083)
        >>> # found.value.death.panchaka  # False
        """
        asked: Dict[str, Any] = {
            "latitudeDeg": place.latitude_deg,
            "longitudeDeg": place.longitude_deg,
            "altitudeM": place.altitude_m,
            **_clock_fields(utc_offset_seconds, zone),
            "at": at,
        }
        if cremated_at is not None:
            asked["crematedAt"] = cremated_at
        if table is not None:
            asked["table"] = table
        answered = self._context._through_provider(lambda: self._context.inner.almanac_death_time(json.dumps(asked)))
        return _death_time_answer(answered)

    def sky_view(
        self,
        *,
        place: Observer,
        at: float,
        grahas: Optional[Sequence[Union[Graha, str]]] = None,
        stars: Optional[Sequence[Union[Star, str]]] = None,
        ecliptic_step_deg: Optional[float] = None,
        horizon_step_deg: Optional[float] = None,
        pressure_hpa: Optional[float] = None,
        temperature_c: Optional[float] = None,
    ) -> "SkyViewAnswer":
        """**The sky at a place and an instant** (`03-design/sky-view.md`):
        where each graha and each nakshatra's junction star stands,
        topocentric, apparent and of date, its altitude airless and
        refracted and its azimuth from north through east; and the
        ecliptic, with the ascendant and the descendant, and the horizon as
        point lists. `grahas` and `stars` are the nine and the twenty-seven
        yogataras when left out; each step is 0.1 to 90 degrees, five when
        left out; the air is 1010 hPa and 10 °C, and a pressure of 0 turns
        refraction off. A context over a classical astronomy is refused
        (C1185).

        >>> # view = ctx.almanac.sky_view(place=kathmandu, at=2461345.25)
        >>> # view.value.grahas[1].azimuth_deg  # the Moon's
        """
        asked = _sky_asked(place, at, grahas, stars, ecliptic_step_deg, horizon_step_deg, pressure_hpa, temperature_c)
        answered = self._context._through_provider(lambda: self._context.inner.almanac_sky_view(json.dumps(asked)))
        return _sky_view_answer(answered)

    def sky_pose(
        self,
        *,
        place: Observer,
        at: float,
        pose: "DevicePose",
        grahas: Optional[Sequence[Union[Graha, str]]] = None,
        stars: Optional[Sequence[Union[Star, str]]] = None,
        ecliptic_step_deg: Optional[float] = None,
        horizon_step_deg: Optional[float] = None,
        pressure_hpa: Optional[float] = None,
        temperature_c: Optional[float] = None,
    ) -> "SkyPoseAnswer":
        """**A device's camera pointed at the sky** (`03-design/sky-pose.md`):
        `sky_view`'s request with a `pose` beside it, answered with the sky
        view's value unchanged as `sky`, and one placement for each of its
        grahas, stars, ecliptic points and horizon points in the camera's
        rectilinear picture, normalised with the origin at the top left. The
        pose's azimuth is from true north (add the declination to a
        magnetic heading); its roll is positive as the phone turns
        clockwise seen from its screen; its field of view is across the
        picture, above 0 and below 180 degrees. The rising lagna point is
        the ecliptic's `ASCENDANT` (`SkyPose.ascendant`).

        >>> # pose = DevicePose(azimuthDeg=90, altitudeDeg=20, rollDeg=0, horizontalFovDeg=60, aspectRatio=0.75)
        >>> # seen = ctx.almanac.sky_pose(place=kathmandu, at=2461345.25, pose=pose)
        >>> # seen.value.screen.grahas[1].in_view  # the Moon's
        """
        asked = _sky_asked(place, at, grahas, stars, ecliptic_step_deg, horizon_step_deg, pressure_hpa, temperature_c)
        asked["pose"] = dict(pose)
        answered = self._context._through_provider(lambda: self._context.inner.almanac_sky_pose(json.dumps(asked)))
        return _sky_pose_answer(answered)

    def limb_angles(self, *, place: Observer, instants: Sequence[float]) -> "LimbAnglesAnswer":
        """**The Sun's and the Moon's sidereal longitudes as the panchanga
        reads them** (`03-design/panchanga-reach.md` §3): at each instant,
        a UTC Julian day, in its order, the two longitudes, the elongation
        (the tithi's and the karana's angle) and the yoga's sum, each in
        degrees from 0 to 360. They are read in the sky the day's limbs are
        found in, every knob of the profile honoured, so at a limb's end the
        day's search found the angle sits on the limb's grid. One to 4096
        instants; the place matters when the panchanga is topocentric.

        >>> # angles = ctx.almanac.limb_angles(place=kathmandu, instants=[2461345.25])
        >>> # angles.value[0].tithi()  # Tithi.KRISHNA_SAPTAMI
        """
        asked: Dict[str, Any] = {
            "instants": list(instants),
            "latitudeDeg": place.latitude_deg,
            "longitudeDeg": place.longitude_deg,
            "altitudeM": place.altitude_m,
        }
        answered = self._context._through_provider(lambda: self._context.inner.almanac_limb_angles(json.dumps(asked)))
        return _limb_angles_answer(answered)

    def blackouts(
        self,
        *,
        from_date: CalendarDate,
        to_date: Optional[CalendarDate] = None,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        kinds: Optional[Sequence[Union[BlackoutKind, str]]] = None,
    ) -> "BlackoutsAnswer":
        """**The blackouts the Sun and the Moon make over a range of civil
        days** by the context's profile (`03-design/panchanga-reach.md`
        §2): Chaturmas, an adhika month (Nepal's malmas), a samsarpa, a
        kshaya month, Kharmas, Pitru paksha, the ghatis about each
        sankranti and Holashtaka, each clipped to the range from the first
        day's local midnight to the midnight after the last, in order of
        their start. The rule is the muhurta search's own season, in every
        build. `kinds` keeps those asked, every one when left out; asta and
        an eclipse's star are refused as `blackouts.kinds`. `to_date` is
        `from_date` when left out and is written in its calendar.

        The clock is `utc_offset_seconds` or a `zone`, never both.

        >>> # year = ctx.almanac.blackouts(from_date=date(Calendar.GREGORIAN, 2026, 1, 1),
        >>> #     to_date=date(Calendar.GREGORIAN, 2026, 12, 31), utc_offset_seconds=20700,
        >>> #     kinds=[BlackoutKind.ADHIKA_MASA])
        >>> # year.value[0].at.from_jd  # the malmas begins
        """
        if to_date is not None and to_date.calendar != from_date.calendar:
            raise TeistroError(
                Status.INVALID_ARG, "the range's last day is written in its first day's calendar", field="blackouts.last"
            )
        asked: Dict[str, Any] = {
            "calendar": from_date.calendar.key,
            "first": {"year": from_date.year, "month": from_date.month, "day": from_date.day},
            **_clock_fields(utc_offset_seconds, zone),
        }
        if to_date is not None:
            asked["last"] = {"year": to_date.year, "month": to_date.month, "day": to_date.day}
        if kinds is not None:
            asked["kinds"] = [_member_key(kind) for kind in kinds]
        answered = self._context._through_provider(lambda: self._context.inner.almanac_blackouts(json.dumps(asked)))
        return _blackouts_answer(answered)

    def first_year(
        self,
        *,
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        request: "FirstYearRequest",
    ) -> "FirstYearAnswer":
        """**A death's first year** at a place (`03-design/shraddha.md`
        §3.3): the *Dharmasindhu*'s sixteen shraddhas, the first abdika
        and the sapindana, each on its day. Every day is the festival
        evaluator's, and the eleventh day is the ashauch's day one plus
        ten, so a monthly, an anniversary and an ashauch never judge a day
        differently. `request` crosses as written, every reading the
        *Dharmasindhu*'s when left out, so a key the SDK does not read is
        refused by name under `firstYear.request`.

        The clock is `utc_offset_seconds` or a `zone`, never both; a zone
        is read at each instant's offset then.

        >>> # found = ctx.almanac.first_year(place=kathmandu, utc_offset_seconds=20700, request={
        >>> #     "key": "GRANDFATHER", "at": 2461051.677083})  # 2026-01-11 10:00 in Kathmandu
        >>> # found.value.rites[0].rite  # "ADYA_MASIKA"
        """
        asked: Dict[str, Any] = {
            "latitudeDeg": place.latitude_deg,
            "longitudeDeg": place.longitude_deg,
            "altitudeM": place.altitude_m,
            **_clock_fields(utc_offset_seconds, zone),
            "request": request,
        }
        answered = self._context._through_provider(lambda: self._context.inner.almanac_first_year(json.dumps(asked)))
        return _first_year_answer(answered)

    def navatara(self, birth: Union[Nakshatra, str]) -> Tuple["NavataraRow", ...]:
        """**The navatara chakra** of a birth star
        (`03-design/navatara-chakra.md`): the 27 stars in the order the
        count from the birth star reaches them, each with its count, tara,
        round of nine (1 janma, 2 anujanma, 3 trijanma) and the special
        star *Muhurta Chintamani* names at that count, or `None`. It reads
        no sky. A star that is not a key is refused as `navatara.birth`.

        >>> # chakra = ctx.almanac.navatara(Nakshatra.ASHWINI)
        >>> # chakra[9].special  # "KARMA", Magha the 10th
        """
        read = json.loads(self._context.inner.navatara(json.dumps({"birth": _member_key(birth)})))
        return tuple(NavataraRow._of(row) for row in read)

    def aayadi(
        self,
        system: "AayadiSystem",
        length: int,
        breadth: int,
        *,
        owner: Union[Nakshatra, str, None] = None,
        measure: Optional["ManasaraMeasure"] = None,
    ) -> "Aayadi":
        """**A building's measure read by remainders** under one vastu
        text (`03-design/aayadi.md`): `MAYAMATA`, `MANASARA`, `SAMARANGANA`
        or `CHINTAMANI`, the two sides in whole units of the caller's
        choosing (1 to 1 000 000), the owner's star for the clauses that
        read it, and for `MANASARA` only the measure (the split by
        default). It answers each quantity the system reckons, the vyaya's
        kind and the tara where it reads them, and each clause it judges,
        never one verdict. It reads no sky. A side out of range is refused
        as `aayadi.length` or `aayadi.breadth`, a measure asked of another
        system as `aayadi.measure`.

        >>> # reading = ctx.almanac.aayadi("CHINTAMANI", 29, 7, owner=Nakshatra.ANURADHA)
        >>> # reading.get("NAKSHATRA").nakshatra  # Nakshatra.ROHINI
        """
        asked: Dict[str, Any] = {"system": system, "length": length, "breadth": breadth}
        if owner is not None:
            asked["owner"] = _member_key(owner)
        if measure is not None:
            asked["measure"] = measure
        return Aayadi._of(json.loads(self._context.inner.aayadi(json.dumps(asked))))

    def disagreements(
        self,
        other: "Context",
        *,
        from_date: CalendarDate,
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        to_date: Optional[CalendarDate] = None,
        days: bool = True,
        festivals: Optional[FestivalRequest] = None,
    ) -> "Disagreements":
        """**Where this context's reckoning and `other`'s disagree**, and
        why (`03-design/setup-disagreements.md`): the official day an app
        shows beside the modern one. `days` holds only the days on which
        some limb's member at sunrise differs, each limb with the member
        each side names, its span, its sunrise and the instant the two
        members meet under that sky; `festivals` each occurrence whose day
        or month differs, or which one side alone gives, with each side's
        observance or fast. Each is `None` when not asked; a request
        comparing nothing is refused as `disagreements.days`.

        The clock is `utc_offset_seconds` or a `zone`, never both; a zone
        is read at each day's offset then.

        >>> # engine = Plugin("/path/to/your-engine-adapter.so")  # your engine's adapter
        >>> # official = Context(**nepal_official(engine))
        >>> # modern = Context(profile="nepali-drik", ephemeris=engine)
        >>> # found = official.almanac.disagreements(modern, from_date=..., place=kathmandu,
        >>> #     utc_offset_seconds=20700, festivals={"rules": "NEPAL"})
        """
        if not isinstance(other, Context):
            raise TeistroError(
                Status.INVALID_ARG, "disagreements compares this context with another Context", field="other"
            )

        def parts(day: CalendarDate) -> Dict[str, int]:
            return {"year": day.year, "month": day.month, "day": day.day}

        asked: Dict[str, Any] = {
            "calendar": from_date.calendar.key,
            "first": parts(from_date),
            "latitudeDeg": place.latitude_deg,
            "longitudeDeg": place.longitude_deg,
            "altitudeM": place.altitude_m,
            **_clock_fields(utc_offset_seconds, zone),
            "days": days,
        }
        if to_date is not None:
            asked["last"] = parts(to_date)
        record = _festivals_json(festivals)
        if record is not None:
            asked["festivals"] = json.loads(record)
        theirs = other.inner
        answered = self._context._through_provider(
            lambda: other._through_provider(lambda: self._context.inner.almanac_disagreements(theirs, json.dumps(asked)))
        )
        return _disagreements_answer(answered)

    def sentences(
        self,
        *,
        date: CalendarDate,
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        locale: Optional[str] = None,
    ) -> "DaySentences":
        """**A day in sentences** (`03-design/day-in-sentences.md`): one
        date's facts as short sentences from templates, every value from
        the day's answer. A locale without the templates raises
        `UNSUPPORTED` on `locale`.

        The clock is `utc_offset_seconds` or a `zone`, never both; a zone
        is read at each day's offset then.

        >>> # day = ctx.almanac.sentences(date=day, place=kathmandu,
        >>> #     utc_offset_seconds=20700, locale="ne-Deva-NP")
        >>> # day.sentences[0].text
        """
        asked: Dict[str, Any] = {
            "calendar": date.calendar.key,
            "date": {"year": date.year, "month": date.month, "day": date.day},
            "latitudeDeg": place.latitude_deg,
            "longitudeDeg": place.longitude_deg,
            "altitudeM": place.altitude_m,
            **_clock_fields(utc_offset_seconds, zone),
        }
        if locale is not None:
            asked["locale"] = locale
        answered = self._context._through_provider(lambda: self._context.inner.almanac_sentences(json.dumps(asked)))
        value = json.loads(answered)["value"]
        return DaySentences(
            locale=value["locale"],
            draft=value["draft"],
            sentences=tuple(DaySentence(key=s["key"], params=s["params"], text=s["text"]) for s in value["sentences"]),
            withheld=tuple(value["withheld"]),
        )

    def next(
        self,
        *,
        after: float,
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        kind: Optional[str] = None,
        rule: Optional[str] = None,
        festivals: Optional[FestivalRequest] = None,
        calendar: Optional[Calendar] = None,
        limit_days: Optional[int] = None,
        group: Optional[str] = None,
    ) -> "NextOccurrence":
        """**The next day a rule or a kind of day falls on** after an
        instant at a place, with no year asked
        (`03-design/next-occurrence.md`). The civil day holding `after`, a
        UTC Julian day, counts. `kind` is `EKADASHI`, `PURNIMA`, `AMAVASYA`
        or `SANKRANTI`, read by rules the SDK states; `rule` is a rule's key
        in `festivals`; `group` a festival group's, whose next span is found,
        one under way counting (`03-design/festival-groups.md`). The search looks `limit_days` ahead, 400 when left out
        and at most 3660; nothing within it raises `LIMIT` on `limitDays`.

        The clock is `utc_offset_seconds` or a `zone`, never both; a zone
        is read at each day's offset then.

        >>> # next = ctx.almanac.next(after=2461345.5, place=kathmandu,
        >>> #     utc_offset_seconds=20700, kind="EKADASHI")
        >>> # next.day, next.keys
        """
        asked: Dict[str, Any] = {
            "after": after,
            "latitudeDeg": place.latitude_deg,
            "longitudeDeg": place.longitude_deg,
            "altitudeM": place.altitude_m,
            **_clock_fields(utc_offset_seconds, zone),
        }
        if calendar is not None:
            asked["calendar"] = calendar.key
        if kind is not None:
            asked["kind"] = kind
        if rule is not None:
            asked["rule"] = rule
        if group is not None:
            asked["group"] = group
        record = _festivals_json(festivals)
        if record is not None:
            asked["festivals"] = json.loads(record)
        if limit_days is not None:
            asked["limitDays"] = limit_days
        answered = self._context._through_provider(lambda: self._context.inner.almanac_next(json.dumps(asked)))
        envelope = json.loads(answered)
        value = envelope["value"]
        return NextOccurrence(
            day=_serde_date(value["day"]),
            keys=tuple(value["keys"]),
            festivals=_festivals_answer(json.dumps({"value": value["festivals"], "provenance": envelope["provenance"]})),
            from_date=_serde_date(value["from"]),
            limit_days=int(value["limitDays"]),
            searched_days=int(value["searchedDays"]),
            group=_group_span(value["group"]) if value.get("group") is not None else None,
        )

    def anniversaries(self, request: AnniversariesRequest) -> "FestivalAnswer":
        """**Anniversaries kept by the tithi over a span of years**, for many
        people in one call (`03-design/anniversary-span.md`). The span's days
        are founded once, and every person's are read from them. `years` is
        1 to 100, counted in `calendar`; `anniversaries`, at most 1000, are
        each as a festival request writes one. Each day's `day_rule` says
        whether its tithi was `KSHAYA` or `VRIDDHI`, the window read, the
        clause that chose the day and its source.

        >>> # span = ctx.almanac.anniversaries({"fromYear": 2026, "years": 10,
        >>> #     "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700,
        >>> #     "anniversaries": [{"key": "GRANDFATHER", "origin": {
        >>> #         "by": "LUNAR", "month": "KARTIKA", "tithi": "SHUKLA_DASHAMI"}}]})
        >>> # span.anniversaries[0].day_rule.clause
        """
        return _festivals_answer(
            self._context._through_provider(lambda: self._context.inner.almanac_anniversaries(json.dumps(_written(request))))
        )

    def occurrences(self, request: OccurrencesRequest) -> "Occurrences":
        """**Every day a rule or a kind of day falls on, year by year** over
        a span of years in one call (`03-design/rule-years.md`). The span's
        days are founded once and the target reckoned once. Each year lists
        the days its dates hold: none (a lunar rule's day slipped into the
        year before, an adhika-only fast in a year with no adhika month),
        one, or several (a lunar rule meeting a solar year twice, a kind).
        `years` is 1 to 50, counted in `calendar` (Gregorian when left out);
        a `kind`, or a `rule` or a `group` of `festivals`, as `next` reads
        them.

        >>> # span = ctx.almanac.occurrences({"fromYear": 2080, "years": 8,
        >>> #     "calendar": "BIKRAM_SAMBAT", "latitudeDeg": 27.7172, "longitudeDeg": 85.324,
        >>> #     "utcOffsetSeconds": 20700, "rule": "VIJAYA_DASHAMI",
        >>> #     "festivals": {"rules": "NEPAL_PANCHANGA"}})
        >>> # span.years[0].days[0].day
        """
        answered = self._context._through_provider(
            lambda: self._context.inner.almanac_occurrences(json.dumps(_written(request)))
        )
        envelope = json.loads(answered)
        value = envelope["value"]
        provenance = envelope["provenance"]
        return Occurrences(
            keys=tuple(value["keys"]),
            years=tuple(
                OccurrenceYear(
                    year=int(year["year"]),
                    first=_serde_date(year["first"]),
                    last=_serde_date(year["last"]),
                    days=tuple(
                        OccurrenceDay(day=_serde_date(d["day"]), keys=tuple(d["keys"])) for d in year["days"]
                    ),
                    festivals=_festivals_answer(json.dumps({"value": year["festivals"], "provenance": provenance})),
                )
                for year in value["years"]
            ),
            provenance=decode_provenance(provenance),
        )

    def festival_pack(self, pack: str, *, about: bool = False) -> Mapping[str, Any]:
        """Every rule of a festival pack with what it is: ``{pack, rules}``,
        each row ``{key, form, source, meta, unsourced}``, ``meta`` its kind,
        tradition, communities, regions and fast and ``unsourced`` the fields no
        source gives (``03-design/festival-metadata.md``). With ``about``, also
        ``about``, each described festival and group as ``{key, about,
        observance, who, sources}`` whose items render with ``intl.render``,
        and ``unwritten``, the keys not described yet
        (``03-design/festival-about.md``).

        >>> rows = sdk.almanac.festival_pack("INDIA_CENTRAL")["rules"]  # doctest: +SKIP
        """
        asked: dict[str, Any] = {"pack": pack, "about": True} if about else {"pack": pack}
        answered = self._context._through_provider(
            lambda: self._context.inner.almanac_festival_pack(json.dumps(asked))
        )
        listing: Mapping[str, Any] = json.loads(answered)
        return listing

    def changes(self, request: ChangesRequest) -> "ChangePoints":
        """Every instant in a range at which the tithi, nakshatra, yoga,
        karana, the Moon's or Sun's sign or the weekday changes, sorted, as
        one list (`03-design/change-points.md`): the points in `request`'s
        `kinds`, or every kind. The range is asked on `utcOffsetSeconds` or
        a `zone`, and every point is the same instant either way."""
        answered = self._context._through_provider(
            lambda: self._context.inner.almanac_changes(json.dumps(request))
        )
        envelope = json.loads(answered)
        value = envelope["value"]
        return ChangePoints(
            points=tuple(
                ChangePoint(at=p["at"], kind=p["kind"], from_key=p["from"], to_key=p["to"])
                for p in value["points"]
            ),
            window=_interval(value["window"]),
            provenance=decode_provenance(envelope["provenance"]),
        )

    def cells(self, request: CellsRequest) -> "DayCells":
        """**What a month grid prints of every date in a range**
        (`03-design/month-cells.md`): each date's weekday and sunrise, the
        tithi at the sunrise and its paksha, the lunar month, the tithis
        ending before the next sunrise and whether one is skipped
        (`KSHAYA`) or repeated (`VRIDDHI`), and, when `festivals` is asked,
        the keys kept on it with the observances beside. Each sunrise and
        tithi is the full day's, to the bit; no Moon rise or set, period or
        muhurta is computed. At most 366 dates; the clock is
        `utcOffsetSeconds` or a `zone`.

        >>> # month = ctx.almanac.cells({"first": {"year": 2083, "month": 1, "day": 1},
        >>> #     "last": {"year": 2083, "month": 1, "day": 31}, "calendar": "BIKRAM_SAMBAT",
        >>> #     "latitudeDeg": 27.7172, "longitudeDeg": 85.324,
        >>> #     "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}})
        >>> # month.cells[0].tithi, month.cells[0].kind
        """
        answered = self._context._through_provider(
            lambda: self._context.inner.almanac_cells(json.dumps(_written(request)))
        )
        return _cells_answer(answered)

    def published_reasons(
        self,
        *,
        from_date: CalendarDate,
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        festivals: FestivalRequest,
        to_date: Optional[CalendarDate] = None,
        places: Sequence[ReckonedPlace] = (),
        sky: Optional["Context"] = None,
    ) -> PublishedReasons:
        """**Why each published day differs from the rule's**
        (`03-design/published-overrides.md` §4). The festival request, with
        its `published` sets, is asked again under one change at a time:
        each of `places` the publisher may have reckoned at, then `sky`
        (another context: the committee's Surya Siddhanta beside a modern
        sky), then each shipped pack's rule of the same key. The first
        change whose rule's day is the published one is the reason, else
        `PUBLISHER`; every change tried is listed with the day it gave.
        The clock is `utc_offset_seconds` or a `zone`, never both, for the
        request and for each of `places`; a zone is read at each day's
        offset then."""
        if sky is not None and not isinstance(sky, Context):
            raise TeistroError(Status.INVALID_ARG, "the publisher's sky is another Context", field="sky")

        def parts(day: CalendarDate) -> Dict[str, int]:
            return {"year": day.year, "month": day.month, "day": day.day}

        asked: Dict[str, Any] = {
            "calendar": from_date.calendar.key,
            "first": parts(from_date),
            "latitudeDeg": place.latitude_deg,
            "longitudeDeg": place.longitude_deg,
            "altitudeM": place.altitude_m,
            **_clock_fields(utc_offset_seconds, zone),
            "festivals": json.loads(_festivals_json(festivals) or "null"),
            "places": [
                {
                    "name": at.name,
                    "latitudeDeg": at.place.latitude_deg,
                    "longitudeDeg": at.place.longitude_deg,
                    "altitudeM": at.place.altitude_m,
                    **_clock_fields(at.utc_offset_seconds, at.zone),
                }
                for at in places
            ],
        }
        if to_date is not None:
            asked["last"] = parts(to_date)
        text = json.dumps(asked)
        if sky is None:
            # This context as the other tries no sky.
            ours = self._context.inner
            answered = self._context._through_provider(lambda: ours.almanac_published_reasons(ours, text))
        else:
            theirs = sky.inner
            answered = self._context._through_provider(
                lambda: sky._through_provider(lambda: self._context.inner.almanac_published_reasons(theirs, text))
            )
        return _published_reasons_answer(answered)

    def festival_calendar(
        self,
        *,
        from_date: CalendarDate,
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        festivals: FestivalRequest,
        to_date: Optional[CalendarDate] = None,
        stamp_unix_seconds: Optional[int] = None,
        name: Optional[str] = None,
        product: Optional[str] = None,
        refresh_minutes: Optional[int] = 1440,
        categories: Optional[Sequence[str]] = None,
        color: Optional[str] = None,
        alarm: Optional[FeedAlarm] = None,
        only: Optional[Sequence[FeedSelector]] = None,
        hints: Optional[Sequence[FeedHint]] = None,
        events: Optional[Sequence[SuppliedEvent]] = None,
    ) -> str:
        """**A range's observances as an iCalendar feed** (RFC 5545,
        `03-design/icalendar.md`) a calendar app subscribes to: one
        whole-day event for each observance and Ekadashi fast, its summary
        the festival's name in this context's locale, its description the
        rule's source and the answer's provenance, its `UID` stable for the
        rule, the day and the place. The same request writes the same
        bytes; `stamp_unix_seconds` is now when left out, and
        `refresh_minutes=None` (or zero) writes no refresh interval.
        `events` merges the caller's own, `only` filters, `hints`, `alarm`,
        `categories` and `color` say more (`03-design/icalendar.md` §6).

        The clock is `utc_offset_seconds` or a `zone`, never both; a zone
        is read at each day's offset then.

        >>> # ics = sdk.almanac.festival_calendar(from_date=..., to_date=..., place=kathmandu,
        >>> #     utc_offset_seconds=20700, festivals={"rules": "NEPAL_PANCHANGA"}, name="Nepal 2026")
        >>> # Path("nepal-2026.ics").write_bytes(ics.encode())
        """

        def parts(day: CalendarDate) -> Dict[str, int]:
            return {"year": day.year, "month": day.month, "day": day.day}

        asked: Dict[str, Any] = {
            "calendar": from_date.calendar.key,
            "first": parts(from_date),
            "latitudeDeg": place.latitude_deg,
            "longitudeDeg": place.longitude_deg,
            "altitudeM": place.altitude_m,
            **_clock_fields(utc_offset_seconds, zone),
            "stampUnixSeconds": int(time.time()) if stamp_unix_seconds is None else stamp_unix_seconds,
            "refreshMinutes": 0 if refresh_minutes is None else refresh_minutes,
        }
        if to_date is not None:
            asked["last"] = parts(to_date)
        record = _festivals_json(festivals)
        if record is not None:
            asked["festivals"] = json.loads(record)
        if name is not None:
            asked["name"] = name
        if product is not None:
            asked["product"] = product
        extras: Dict[str, Any] = {
            "categories": categories,
            "color": color,
            "alarm": alarm,
            "only": only,
            "hints": hints,
            "events": events,
        }
        asked.update({key: value for key, value in extras.items() if value is not None})
        feed: str = self._context._through_provider(
            lambda: self._context.inner.almanac_festival_calendar(json.dumps(asked))
        )
        return feed

    def digest(
        self,
        *,
        first: CalendarDate,
        place: Observer,
        utc_offset_seconds: Optional[int] = None,
        zone: Optional[ZoneSpec] = None,
        days: Optional[int] = None,
        festivals: Optional[FestivalRequest] = None,
    ) -> bytes:
        """**The N-day digest** (`03-design/digest-format.md`): the days from
        `first`, 60 unless `days` says, every limb and window, the Moon and
        the observances, as bytes a process with no engine reads with
        `bindings/c/digest`, and `decode_digest` reads here. The same request
        writes the same bytes on every platform. It is asked on
        `utc_offset_seconds` or a `zone`, each day then on its own offset.

        >>> # bytes_ = sdk.almanac.digest(first=..., place=kathmandu, utc_offset_seconds=20700)
        >>> # Path("widget.digest").write_bytes(bytes_)
        """
        asked: Dict[str, Any] = {
            "calendar": first.calendar.key,
            "first": {"year": first.year, "month": first.month, "day": first.day},
            "latitudeDeg": place.latitude_deg,
            "longitudeDeg": place.longitude_deg,
            "altitudeM": place.altitude_m,
        }
        if utc_offset_seconds is not None:
            asked["utcOffsetSeconds"] = utc_offset_seconds
        if zone is not None:
            asked["zone"] = json.loads(_zone_json(zone))
        if days is not None:
            asked["days"] = days
        record = _festivals_json(festivals) if festivals is not None else None
        if record is not None:
            asked["festivals"] = json.loads(record)
        digest: bytes = self._context._through_provider(
            lambda: self._context.inner.almanac_digest(json.dumps(asked))
        )
        return digest

    def elect(self, request: ElectRequest) -> "FinderAnswer":
        """**The times a muhurta rule set leaves, ranked**
        (``03-design/election-search.md``): the search ``days`` runs with
        ``muhurta``, asked on its own, each window ranked from 1 with the
        clauses for it (``holds``) and against it (``fails``). The answer
        keeps the wire's spelling: catalogue members are bare keys.

        >>> # sdk.almanac.elect({"first": {"year": 2026, "month": 11, "day": 20},
        >>> #     "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700,
        >>> #     "muhurta": {"rules": "RAMAN_MARRIAGE", "most": 3}}).value["windows"][0]["rank"]
        """
        answered = self._context._through_provider(
            lambda: self._context.inner.almanac_elect(json.dumps(request))
        )
        return _finder_answer(answered)

    def observance(self, request: ObservanceRequest, other: Optional["Context"] = None) -> "FinderAnswer":
        """**When an observance falls under each tradition**
        (``03-design/observance-finder.md``): each tradition's rule over a
        year or a range, the occurrences paired by their tithi, and where
        they part what differs and why (``RULE``, ``SKY``,
        ``RULE_AND_SKY``, ``PUBLISHED``). A tradition reckoned ``OTHER`` is
        reckoned under ``other``, another Context."""
        if other is not None and not isinstance(other, Context):
            raise TeistroError(Status.INVALID_ARG, "the other reckoning is another Context", field="other")
        text = json.dumps(request)
        if other is None:
            # This context as the other is no other.
            ours = self._context.inner
            answered = self._context._through_provider(lambda: ours.almanac_observance(ours, text))
        else:
            theirs = other.inner
            answered = self._context._through_provider(
                lambda: other._through_provider(lambda: self._context.inner.almanac_observance(theirs, text))
            )
        return _finder_answer(answered)

    def people(self, request: PeopleRequest) -> "FinderAnswer":
        """**A day for many people at once** (``03-design/people-digest.md``):
        each birth's running dasha, every graha's gochar from their Moon,
        the day's transit hits on their chart, the day's tara and the Moon's
        house from theirs, the day running sunrise to sunrise at the place."""
        answered = self._context._through_provider(
            lambda: self._context.inner.almanac_people(json.dumps(request))
        )
        return _finder_answer(answered)


@dataclass(frozen=True)
class FinderAnswer:
    """What ``almanac.elect``, ``almanac.observance`` and ``almanac.people``
    answer: the record as the wire spells it, and its provenance."""

    value: Mapping[str, Any]
    """The record, catalogue members as bare keys."""

    provenance: Provenance
    """What computed it."""


def _finder_answer(answered: str) -> FinderAnswer:
    envelope = json.loads(answered)
    value: Mapping[str, Any] = envelope["value"]
    return FinderAnswer(value=value, provenance=decode_provenance(envelope["provenance"]))


class MatchingArea(_Area):
    """`sdk.matching` — what matches without a chart: two names, star to
    star (`03-design/matching.md`, C291 to C296). A match of two births is
    asked of the charts, through `matching` beside a chart request."""

    def naam(self, bride: str, groom: str, rules: Optional[NaamRules] = None) -> NaamMilan:
        """Two names matched star to star (naam milan): each name's first
        syllable in the śatapada cakra, the varga koota of *Muhurta
        Chintamani* VI.35, and the Ashta Koota and the ten considerations
        read from the two name stars.

        A name is read in Devanagari, or in IAST when `rules["name"]["latin"]`
        is `"IAST"`; an English spelling is refused rather than guessed. A
        name in Abhijit's row is refused unless `rules["name"]["abhijit"]`
        places it. Each refusal is named, `naam.groom.abhijit` and the like.

        >>> read = sdk.matching.naam("सीता", "राम")  # doctest: +SKIP
        """
        request: Dict[str, Any] = {"bride": bride, "groom": groom}
        written = _record_json(rules, "rules", "{'name': {'latin': 'IAST'}}")
        if written is not None:
            request["rules"] = json.loads(written)
        d = decode_naam(self._context.inner.naam_milan(json.dumps(request)))
        n = d.naam_names

        def name(at: int) -> NameSyllable:
            return NameSyllable(
                cell=n.cell[at],
                nakshatra=None if n.abhijit[at] == 1 else Nakshatra(n.nakshatra[at]),
                quarter=n.quarter[at],
                varga=NameVarga(n.varga[at]),
            )

        bride_name, groom_name = name(0), name(1)
        return NaamMilan(
            bride=bride_name,
            groom=groom_name,
            varga=VargaKoota(bride_name.varga, groom_name.varga, VargaRelation(d.relation)),
            ashta=_matchings_in(d.matchings, d.matching_kootas, 1)[0],
            porutham=_poruthams_in(d.poruthams, d.porutham_rows, 1)[0],
        )

    def band(self, request: BandRequest) -> "BandWords":
        """**A guna total graded into bands** (`03-design/matching.md`,
        "Grading a total into bands"): the band a total out of 36 takes in
        a shipped table (`shipped`: `"MUHURTA_MARTANDA"`, the default,
        `"NEPALI_ALMANAC"` or `"ARYAVARTA"`) or a consumer's own
        (`bands`), with the band in words and the total said with it, in
        `locale` or the context's. A refusal is named under `band`.

        >>> said = sdk.matching.band({"total": 28, "shipped": "NEPALI_ALMANAC", "locale": "en-Latn"})  # doctest: +SKIP
        >>> said.text  # doctest: +SKIP
        '28 of 36 gunas: a good match'
        """
        value = json.loads(self._context.inner.matching_band(json.dumps(request)))
        return BandWords(
            total=value["total"],
            dushkuta=value["dushkuta"],
            band=value["band"],
            bands=value["bands"],
            row=value["row"],
            locale=value["locale"],
            words=value["words"],
            text=value["text"],
        )


class NumerologyArea(_Area):
    """`sdk.numerology` — a name and a birth date under Balliett's letter
    cycle and Cheiro's Chaldean table (`03-design/numerology.md`, C320 to
    C328). It reads no sky."""

    def profile(self, name: str, date: _date, rules: Optional[NumerologyRequestRules] = None) -> NumerologyProfile:
        """Everything numerology says of a name and a birth date: the name
        under both systems, word by word with every reduction step,
        Balliett's birth number, Cheiro's day and year, and the baseline
        engine's own numbers under every baseline reading only.

        The name is read in the 26 Latin letters; anything else is refused,
        named `numerology.name`, unless `rules["nonLatin"]` is `"SKIP"`.
        `rules` is the record, or `"BASELINE"` for every reading the
        baseline engine takes.

        >>> read = sdk.numerology.profile("Henry Elder", datetime.date(1872, 1, 17))  # doctest: +SKIP
        >>> baseline = sdk.numerology.profile("Henry Elder", datetime.date(1872, 1, 17), "BASELINE")  # doctest: +SKIP
        """
        if not isinstance(date, _date):
            raise TeistroError(
                Status.INVALID_ARG,
                "date is a datetime.date, such as datetime.date(1872, 1, 17)",
                field="date",
            )
        request: Dict[str, Any] = {
            "name": name,
            "date": {"year": date.year, "month": date.month, "day": date.day},
        }
        if isinstance(rules, str):
            # A preset's name crosses as it is, and the SDK names a wrong one.
            request["rules"] = rules
        else:
            written = _record_json(rules, "rules", "{'masters': 'NONE'} or 'BASELINE'")
            if written is not None:
                request["rules"] = json.loads(written)
        return NumerologyProfile._of(json.loads(self._context.inner.numerology_profile(json.dumps(request))))

def _naming_record(value: Any, field: str, example: str) -> Optional[Any]:
    """A record a naming call takes, written as JSON; nothing where it was
    not given."""
    written = _record_json(value, field, example)
    return None if written is None else json.loads(written)


class NamingArea(_Area):
    """`sdk.naming` — the naming of a child (nāmakaraṇa,
    `03-design/namakarana.md`): the syllables a pada, a star or a sign names
    a child by, names read and checked, the names a birth gives, and a
    consumer's own name book. It reads no sky, and the SDK ships no names.
    Every refusal is named under `naming`."""

    def _ask(self, call: Callable[[str], str], request: Dict[str, Any]) -> Any:
        return json.loads(call(json.dumps(request)))

    def syllables(self, of: SyllablesOf, rules: Optional[NamingRules] = None) -> Tuple[PadaSyllable, ...]:
        """The syllables a pada, a star or a sign names a child by, in cakra
        order, each with every initial that reaches it.

        >>> sdk.naming.syllables({"of": "RASHI", "rashi": "CAPRICORN"})  # doctest: +SKIP
        """
        request: Dict[str, Any] = {"of": _naming_record(of, "of", "{'of': 'PADA', 'nakshatra': 'ASHWINI', 'pada': 1}")}
        written = _naming_record(rules, "rules", "{'sutra': 'ASHVALAYANA'}")
        if written is not None:
            request["rules"] = written
        return tuple(PadaSyllable._of(one) for one in self._ask(self._context.inner.naming_syllables, request))

    def read(self, names: Sequence[str], rules: Optional[NamingRules] = None) -> Tuple[NameRead, ...]:
        """Names read into the cakra, each on its own; a name refused is its
        row's `refused`, named `naming.names[i]`."""
        request: Dict[str, Any] = {"names": list(names)}
        written = _naming_record(rules, "rules", "{'name': {'latin': 'CASUAL'}}")
        if written is not None:
            request["rules"] = written
        return tuple(
            NameRead(
                reading=None
                if one["reading"] is None
                else NameReading(
                    readings=tuple(SpelledName._of(r) for r in one["reading"]["readings"]),
                    ambiguous=one["reading"]["ambiguous"],
                ),
                refused=None if one["refused"] is None else NameRefusal._of(one["refused"]),
            )
            for one in self._ask(self._context.inner.naming_read, request)
        )

    def check(self, names: Sequence[str], birth: Birth, rules: Optional[NamingRules] = None) -> Tuple[NameChecked, ...]:
        """Names checked against a birth's pada, each on its own: facts, not
        a score."""
        request: Dict[str, Any] = {
            "names": list(names),
            "birth": _naming_record(birth, "birth", "{'nakshatra': 'ASHWINI', 'pada': 1}"),
        }
        written = _naming_record(rules, "rules", "{'finalA': 'SILENT'}")
        if written is not None:
            request["rules"] = written
        checked = []
        for one in self._ask(self._context.inner.naming_check, request):
            raw = one["check"]
            checked.append(
                NameChecked(
                    check=None
                    if raw is None
                    else NameCheck(
                        read=_name_syllable(raw["read"]),
                        prescribed=PadaSyllable._of(raw["prescribed"]),
                        same_star=raw["sameStar"],
                        same_pada=raw["samePada"],
                        by_substitute=raw["bySubstitute"],
                        clauses=NameClauses._of(raw["clauses"]),
                    ),
                    refused=None if one["refused"] is None else NameRefusal._of(one["refused"]),
                )
            )
        return tuple(checked)

    def of(self, birth: Birth, rules: Optional[NamingRules] = None) -> Names:
        """The names a birth gives: its pada's syllable and its star's
        deity."""
        request: Dict[str, Any] = {"birth": _naming_record(birth, "birth", "{'nakshatra': 'KRITTIKA', 'pada': 1}")}
        written = _naming_record(rules, "rules", "{'nasal': 'NONE'}")
        if written is not None:
            request["rules"] = written
        raw = self._ask(self._context.inner.naming_of, request)
        return Names(syllable=PadaSyllable._of(raw["syllable"]), deity=_member(Deity, raw["deity"]))

    def load(self, book: Book) -> LoadedBook:
        """Loads a name book into this context, indexed by the cakra's cell,
        and answers its id; the same book loaded again is the same book."""
        request = {"book": _naming_record(book, "book", "{'names': [{'devanagari': 'राम'}]}")}
        raw = self._ask(self._context.inner.naming_load, request)
        return LoadedBook(book=raw["book"], names=raw["names"], refused=_refused_names(raw["refused"]))

    def suggest(
        self,
        book: Union[str, Book],
        birth: Birth,
        filter: Optional[SuggestFilter] = None,
        rules: Optional[NamingRules] = None,
    ) -> Suggestions:
        """The names a book suggests for a birth: a loaded book by its id, or
        a book given whole for this one call."""
        request: Dict[str, Any] = (
            {"bookId": book}
            if isinstance(book, str)
            else {"book": _naming_record(book, "book", "a loaded book's id, or {'names': [{'devanagari': 'राम'}]}")}
        )
        request["birth"] = _naming_record(birth, "birth", "{'nakshatra': 'ASHWINI', 'pada': 1}")
        for name, value, example in (("filter", filter, "{'sex': 'FEMALE'}"), ("rules", rules, "{'sutra': 'ASHVALAYANA'}")):
            written = _naming_record(value, name, example)
            if written is not None:
                request[name] = written
        raw = self._ask(self._context.inner.naming_suggest, request)
        return Suggestions(
            book=raw["book"],
            prescribed=PadaSyllable._of(raw["prescribed"]),
            names=tuple(
                Suggested(
                    index=one["index"],
                    reading=SpelledName._of(one["reading"]),
                    by=one["by"],
                    same_pada=one["samePada"],
                )
                for one in raw["names"]
            ),
            refused=_refused_names(raw["refused"]),
        )


@dataclass(frozen=True)
class ResearchBirth:
    """One birth of a study (`03-design/research.md`): its instant, a Julian
    day in UTC, where, under which clock, and how far either side its
    recorded time may be wrong, 0 to 720 minutes. A rule whose answer
    differs anywhere in that window, read every step of the study, is
    counted unstable on the chart."""

    instant: float
    place: Observer
    utc_offset_seconds: Optional[int] = None
    """The clock, seconds east of UTC; or `zone`, never both."""
    uncertainty_minutes: float = 0.0
    zone: Optional[ZoneSpec] = None
    """The zone the birth is read on, at its offset then; or
    `utc_offset_seconds`."""


@dataclass(frozen=True)
class ResearchSubject:
    """One subject of an event study: a birth and when the event of its
    life happened, a Julian day in UTC."""

    birth: ResearchBirth
    event: float


class ResearchGroupTest(TypedDict, total=False):
    """A permutation test of a design's groups: `seed`, `permutations` (1 to
    10 000 000) and `contrast` (`{"kind": "CASE_VS_REST", "case": 1}` or
    `{"kind": "ANY_DIFFERENCE"}`) required; `alternative`, `level`, `alpha`
    and `parallelism` optional."""

    seed: int
    permutations: int
    contrast: Mapping[str, Any]
    alternative: Literal["GREATER", "LESS", "TWO_SIDED"]
    level: float
    alpha: float
    parallelism: Union[Literal["ONE"], Mapping[str, int]]


class ResearchEventTest(TypedDict, total=False):
    """A test of events against the shuffled-event null: `seed` and
    `permutations` required, `afterBirth` `"REFUSE"` (the default) or
    `"RESTRICT_PAIRINGS"`, and `maxPairs` the most instants a transit rule
    may have the sky read at (the SDK's default when absent)."""

    seed: int
    permutations: int
    alternative: Literal["GREATER", "LESS", "TWO_SIDED"]
    afterBirth: Literal["REFUSE", "RESTRICT_PAIRINGS"]
    level: float
    alpha: float
    parallelism: Union[Literal["ONE"], Mapping[str, int]]
    maxPairs: int


class ResearchControl(TypedDict, total=False):
    """Gauquelin's control: the sample refounded `replicates` times (1 to
    100 000) from `seed`, clock times moving only inside `strata` when
    given."""

    seed: int
    replicates: int
    strata: Sequence[int]


class ResearchReplicateTest(TypedDict, total=False):
    """How a sample is read against its replicates, every member optional."""

    alternative: Literal["GREATER", "LESS", "TWO_SIDED"]
    level: float
    alpha: float


@dataclass(frozen=True)
class ResearchGroupCount:
    """A predicate's charts in one group: read and holding, read and not,
    not read, and unstable inside the time uncertainty; the last two are
    left out of every denominator."""

    present: int
    absent: int
    unreadable: int
    unstable: int


@dataclass(frozen=True)
class ResearchInterval:
    """An estimate with its interval at the test's level."""

    estimate: float
    low: float
    high: float


@dataclass(frozen=True)
class ResearchPValue:
    """`(exceed + 1)/(m + 1)`, never zero, with its Clopper–Pearson
    interval."""

    exceed: int
    value: float
    low: float
    high: float


@dataclass(frozen=True)
class ResearchAdjusted:
    """The family's adjusted p-values: max-T, Holm, Bonferroni,
    Benjamini–Hochberg and Benjamini–Yekutieli."""

    max_t: float
    holm: float
    bonferroni: float
    bh: float
    by: float


@dataclass(frozen=True)
class ResearchPooled:
    """The cases against the rest within strata, pooled: Mantel–Haenszel's
    risk ratio (Greenland and Robins's interval) and odds ratio (Robins,
    Breslow and Greenland's), each `None` where every stratum leaves it
    undefined, and Breslow–Day's p with Tarone's correction that the strata
    share one odds ratio, `None` under two informative strata."""

    risk_ratio: Optional[ResearchInterval]
    odds_ratio: Optional[ResearchInterval]
    homogeneity_p: Optional[float]


@dataclass(frozen=True)
class ResearchEffect:
    """The cases against the rest: each group's share, their difference and
    ratio with intervals, the odds ratio and Cohen's *h*. The ratio and the
    odds are `None` where a cell is empty. A design with strata adds the
    ratios pooled over them, which beside the crude ones show the
    confounding the strata removed."""

    risk_case: ResearchInterval
    risk_rest: ResearchInterval
    risk_difference: ResearchInterval
    risk_ratio: Optional[ResearchInterval]
    odds_ratio: Optional[float]
    cohen_h: float
    pooled: Optional[ResearchPooled]


@dataclass(frozen=True)
class ResearchExpectation:
    """A one-group study's share against the share its null expects, and
    their ratio where anything is expected."""

    observed: float
    expected: float
    ratio: Optional[float]


@dataclass(frozen=True)
class ResearchUnderAlpha:
    """Which methods put a predicate at or under the caller's alpha."""

    raw: bool
    max_t: bool
    holm: bool
    bonferroni: bool
    bh: bool
    by: bool


@dataclass(frozen=True)
class ResearchCountRow:
    """One predicate's charts in each group, groups in index order."""

    predicate: str
    counts: Tuple[ResearchGroupCount, ...]


@dataclass(frozen=True)
class ResearchRow:
    """One predicate's row of a test. `exact`, `effect`, `expected` and
    `under_alpha` are `None` where they do not apply."""

    predicate: str
    counts: Tuple[ResearchGroupCount, ...]
    observed: Optional[float]
    """The statistic under the observed labels; `None` when it is
    unbounded, a recombined sample beyond replicates that all agree."""
    p: ResearchPValue
    exact: Optional[float]
    adjusted: ResearchAdjusted
    effect: Optional[ResearchEffect]
    expected: Optional[ResearchExpectation]
    under_alpha: Optional[ResearchUnderAlpha]


@dataclass(frozen=True)
class ResearchCounts:
    """A study's counts, with the provenance whose `input_hash` is its
    pre-registration."""

    rows: Tuple[ResearchCountRow, ...]
    provenance: Provenance


@dataclass(frozen=True)
class ResearchTested:
    """A test's rows, per predicate and never a single verdict: how many
    permutations, the smallest p-value they can give, whether the
    reference set was `enumerated` (every arrangement read once, because
    there were no more than the permutations asked, so each p-value is
    exact), and the generator and shuffle that drew them, so a reader can
    rerun the study."""

    rows: Tuple[ResearchRow, ...]
    permutations: int
    resolution: float
    enumerated: bool
    shuffle: str
    provenance: Provenance


class VerifyArea(_Area):
    """`sdk.verify`: what a text claims of the time, checked against what
    the almanac computes at an instant and a place
    (`03-design/lexicon.md` §3)."""

    def claims(self, request: ClaimsRequest) -> "ClaimsAnswer":
        """Every claim a text makes of the time, each `HELD`,
        `CONTRADICTED` (with the member computed) or `UNREAD` (with why),
        judged against `almanac.sankalpa` at the instant. The grammar is
        narrow: a member of a day's kind, a graha in a sign, the Moon in a
        nakshatra.

        >>> # sdk.verify.claims({"text": "आज एकादशी हो", "at": 2461055.59375, "latitudeDeg": 27.7172,
        >>> #     "longitudeDeg": 85.324, "utcOffsetSeconds": 20700}).value.claims[0].verdict
        """
        envelope = json.loads(
            self._context._through_provider(lambda: self._context.inner.verify_claims(json.dumps(request)))
        )
        return ClaimsAnswer(
            value=Claims(
                claims=tuple(
                    Claim(
                        start=raw["start"],
                        end=raw["end"],
                        text=raw["text"],
                        kind=raw["kind"],
                        graha=raw["graha"],
                        claimed=tuple(raw["claimed"]),
                        verdict=raw["verdict"],
                        computed=raw["computed"],
                        reason=raw["reason"],
                    )
                    for raw in envelope["value"]["claims"]
                )
            ),
            provenance=decode_provenance(envelope["provenance"]),
        )

    def issue(self, request: IssueRequest) -> "Issued":
        """A record's answer and its receipt: what was asked, under which
        settings, ephemeris and versions, and the digest of what was
        answered (`03-design/receipts-and-datasets.md` §1). The answer is
        the record's own JSON, as `verify.receipt` digests it; the receipt
        is handed back whole.

        >>> # issued = sdk.verify.issue({"record": "calendar.convert", "request": {
        >>> #     "date": {"year": 2026, "month": 10, "day": 10}, "into": "calendar.BIKRAM_SAMBAT"}})
        >>> # sdk.verify.receipt(issued.receipt).verdict  # 'HELD'
        """
        issued = json.loads(
            self._context._through_provider(lambda: self._context.inner.verify_issue(json.dumps(request)))
        )
        return Issued(answer=issued["answer"], receipt=issued["receipt"])

    def receipt(self, receipt: Union[Receipt, Mapping[str, Any], str]) -> "ReceiptCheck":
        """A receipt checked: answered again under its own settings and
        compared, `HELD`, `DIFFERS`, `NOT_RERUN` (with why) or `BROKEN` (a
        field edited after issue), with every version that moved between
        the two sides. A receipt is the record or its JSON text."""
        text = receipt if isinstance(receipt, str) else json.dumps(receipt)
        raw = json.loads(self._context._through_provider(lambda: self._context.inner.verify_receipt(text)))
        reason = raw["reason"]
        return ReceiptCheck(
            verdict=raw["verdict"],
            record=raw["record"],
            moved=tuple(ReceiptMove(field=m["field"], issued=m["issued"], now=m["now"]) for m in raw["moved"]),
            broken=tuple(raw["broken"]),
            issued=_receipt_side(raw["issued"]),
            now=_receipt_side(raw["now"]),
            reason=None if reason is None else NotRerunReason(cause=reason["cause"], detail=reason["detail"]),
        )


def _receipt_side(raw: Mapping[str, Any]) -> "ReceiptSide":
    version = raw["sdkVersion"]
    return ReceiptSide(
        sdk_version=(version["major"], version["minor"], version["patch"]),
        calculation_version=raw["calculationVersion"],
        catalogue_version=raw["catalogueVersion"],
        provider=None if raw["provider"] is None else MappingProxyType(dict(raw["provider"])),
        tzdb=raw["tzdb"],
    )


@dataclass(frozen=True)
class Issued:
    """What `verify.issue` answers."""

    answer: Any
    """The record's own answer, `{value, provenance}` or the value alone,
    as its JSON reads."""

    receipt: Receipt
    """The receipt, to hand back whole to `verify.receipt`."""


@dataclass(frozen=True)
class ReceiptSide:
    """What answered a receipt: its versions, ephemeris and zone database."""

    sdk_version: Tuple[int, int, int]
    calculation_version: int
    catalogue_version: int
    provider: Optional[Mapping[str, str]]
    """`name`, `version` and `dataVersion` of the ephemeris; `None` where
    none was read."""

    tzdb: str


@dataclass(frozen=True)
class ReceiptMove:
    """A field that moved between the receipt's side and this one."""

    field: str
    """`output`, `sdkVersion`, `calculationVersion`, `catalogueVersion`,
    `provider` or `tzdb`."""

    issued: str
    now: str


@dataclass(frozen=True)
class NotRerunReason:
    """Why a receipt was not answered again."""

    cause: Literal["RECORD", "PROVIDER", "SETTINGS", "LOCALE", "PACKS", "OUT_OF_RANGE", "REFUSED"]
    detail: str


@dataclass(frozen=True)
class ReceiptCheck:
    """What `verify.receipt` answers."""

    verdict: Literal["HELD", "DIFFERS", "NOT_RERUN", "BROKEN"]
    record: str
    moved: Tuple[ReceiptMove, ...]
    """Every field that moved, `output` first when the digest did."""

    broken: Tuple[str, ...]
    """The digests that no longer hold, on a receipt `BROKEN`."""

    issued: ReceiptSide
    now: ReceiptSide
    reason: Optional[NotRerunReason]
    """Why it was not answered again, on `NOT_RERUN`."""


@dataclass(frozen=True)
class Claim:
    """One claim a text makes of the time, and what it was found to be."""

    start: int
    """Where the span naming the member begins, counted in code points."""

    end: int
    """Where it ends, exclusive, in the same count."""

    text: str
    """The span's text."""

    kind: Optional[str]
    """The kind claimed (`tithi`, `rashi`); `None` on a claim ambiguous
    between kinds."""

    graha: Optional[str]
    """The graha whose sign or nakshatra is claimed, a full key."""

    claimed: Tuple[str, ...]
    """Every member the span may name: the claim holds when the SDK
    computes any of them."""

    verdict: Literal["HELD", "CONTRADICTED", "UNREAD"]
    """What the claim was found to be."""

    computed: Optional[str]
    """The member the SDK computes, on a claim judged."""

    reason: Optional[Literal["QUESTION", "NEGATED", "OTHER_TIME", "NOT_COMPUTED", "AMBIGUOUS"]]
    """Why the claim was not judged, on one unread."""


@dataclass(frozen=True)
class Claims:
    """Every claim a text makes, in the text's order."""

    claims: Tuple[Claim, ...]


@dataclass(frozen=True)
class ClaimsAnswer:
    """What `verify.claims` answers."""

    value: Claims
    provenance: Provenance
    """What computed the sankalpa the claims were judged against."""


class ResearchArea(_Area):
    """`sdk.research` — counts and permutation tests over a batch of births
    (`03-design/research.md`). Every rule of `rules` is a predicate, read
    once on every chart, and the predicates are one family for the
    corrections. A study's provenance seals it: its `input_hash` is the
    pre-registration a study publishes before its data are collected."""

    def counts(
        self,
        *,
        births: Sequence[ResearchBirth],
        rules: RuleRequest,
        design: ResearchDesign,
        holds: Optional[Literal["STANDING", "FORMED"]] = None,
        uncertainty_step_minutes: Optional[float] = None,
    ) -> ResearchCounts:
        """How often each rule holds in each group, the charts it cannot be
        read on and those it is unstable on counted apart.

        A birth uncertain by some minutes is read across its window every
        `uncertainty_step_minutes` (2 when left out), and a rule that
        changes anywhere in it is unstable there; `compare` and `expected`
        read it the same way.

        >>> # table = ctx.research.counts(births=births, rules={"shipped": ["YOGAS"]},
        >>> #     design={"groups": [i % 2 for i in range(len(births))]})
        """
        answer = self._run(
            "COUNTS",
            rules,
            holds,
            births=births,
            uncertaintyStepMinutes=uncertainty_step_minutes,
            design=design,
        )
        return ResearchCounts(
            rows=tuple(
                ResearchCountRow(predicate=row["predicate"], counts=_research_counts(row["counts"]))
                for row in answer["value"]["rows"]
            ),
            provenance=decode_provenance(answer["provenance"]),
        )

    def compare(
        self,
        *,
        births: Sequence[ResearchBirth],
        rules: RuleRequest,
        design: ResearchDesign,
        test: ResearchGroupTest,
        holds: Optional[Literal["STANDING", "FORMED"]] = None,
        uncertainty_step_minutes: Optional[float] = None,
    ) -> ResearchTested:
        """Whether the design's groups differ on each rule, the labels
        permuted (within strata when the design has them), with the
        family's corrections and the effect sizes."""
        return _research_tested(
            self._run(
                "COMPARE",
                rules,
                holds,
                births=births,
                uncertaintyStepMinutes=uncertainty_step_minutes,
                design=design,
                test=test,
            )
        )

    def expected(
        self,
        *,
        births: Sequence[ResearchBirth],
        rules: RuleRequest,
        control: ResearchControl,
        test: Optional[ResearchReplicateTest] = None,
        holds: Optional[Literal["STANDING", "FORMED"]] = None,
        uncertainty_step_minutes: Optional[float] = None,
    ) -> ResearchTested:
        """Whether each rule is commoner (or rarer) in this sample than in
        its own recombined population: the sample refounded with clock
        times shuffled among its births, date and place kept."""
        return _research_tested(
            self._run(
                "EXPECTED",
                rules,
                holds,
                births=births,
                uncertaintyStepMinutes=uncertainty_step_minutes,
                control=control,
                test=test,
            )
        )

    def timed(
        self,
        *,
        subjects: Sequence[ResearchSubject],
        rules: RuleRequest,
        dasha: Union[DashaSystem, str],
        shuffle: Literal["EVENT_DATES", "AGES_AT_EVENT", "SELF_MATCHED"],
        test: ResearchEventTest,
        depth: Optional[int] = None,
        strata: Optional[Sequence[int]] = None,
        referents: Optional[ResearchReferents] = None,
        holds: Optional[Literal["STANDING", "FORMED"]] = None,
    ) -> ResearchTested:
        """Whether each rule is delivered by `dasha`'s running periods, to
        `depth` (2 when left out), at the subjects' own events more (or
        less) often than at events shuffled among them: by date
        (`EVENT_DATES`, the calendar of events kept) or by age
        (`AGES_AT_EVENT`, each person's age at the event kept); or, under
        `SELF_MATCHED`, than at each person's own `referents`, every
        person their own control and no strata. The shuffle has no
        default. A rule that reads transits holds under the sky at each
        instant instead, and the test's `maxPairs` caps how many skies
        that is."""
        return _research_tested(
            self._run(
                "TIMED",
                rules,
                holds,
                subjects=subjects,
                dasha=_member_key(dasha),
                test=test,
                depth=depth,
                shuffle=shuffle,
                strata=None if strata is None else list(strata),
                referents=None if referents is None else dict(referents),
            )
        )

    def _run(self, study: str, rules: RuleRequest, holds: Optional[str], **fields: Any) -> Dict[str, Any]:
        """The study's answer: every field given crosses, and one the study
        does not read is refused by name there rather than dropped here."""

        def birth(given: ResearchBirth) -> Dict[str, Any]:
            return {
                "instant": given.instant,
                "latitudeDeg": given.place.latitude_deg,
                "longitudeDeg": given.place.longitude_deg,
                "altitudeM": given.place.altitude_m,
                **_clock_fields(given.utc_offset_seconds, given.zone),
                "uncertaintyMinutes": given.uncertainty_minutes,
            }

        written = _rules_json(rules)
        asked: Dict[str, Any] = {"study": study, "rules": {} if written is None else json.loads(written)}
        if holds is not None:
            asked["holds"] = holds
        for name, value in fields.items():
            if value is None:
                continue
            if name == "births":
                asked[name] = [birth(one) for one in value]
            elif name == "subjects":
                asked[name] = [{"birth": birth(one.birth), "event": one.event} for one in value]
            elif name in ("design", "test", "control"):
                asked[name] = json.loads(_record_json(value, name, "{'seed': 1, 'permutations': 999}") or "{}")
            else:
                asked[name] = value
        answered = self._context._through_provider(lambda: self._context.inner.research(json.dumps(asked)))
        decoded: Dict[str, Any] = json.loads(answered)
        return decoded


class Context(RecordCalls):
    """A context, and everything a consumer asks of one.

    A context frees its native memory when it is collected, so `close` is
    the explicit form rather than the only one (ADR-0007); `with` is the
    idiomatic one.

    Any record entry point is also answered by name, as the agent server
    answers it (`record`, typed by the generated `RecordCalls`): brief,
    full, or the fields a caller names (`03-design/result-detail.md`).
    """

    def __init__(
        self,
        teistro: Teistro,
        inner: TeistroContext,
        host: Optional[HostProvider] = None,
        layouts: Sequence[LayoutRow] = (),
        dasha_systems: Sequence[DashaDefinition] = (),
    ) -> None:
        self.teistro = teistro
        """The library this context was built on."""
        self.inner = inner
        """The generated context, for a call this layer does not wrap."""
        self._host = host
        self._host_held = host is not None
        # Kept so a context derived from this one registers the same rows.
        self._layouts = tuple(layouts)
        self._dasha_systems = tuple(dasha_systems)
        # The member id of each layout this context registered, by its full
        # key: asked once, here, so a request resolves a consumer's own
        # layout without crossing the boundary again
        # (`03-design/chart-geometry.md` §7f).
        self._registered_layouts: dict[str, int] = {
            f"chart_layout.{row['key']}": inner.key_parse(f"chart_layout.{row['key']}") & 0xFFFF
            for row in layouts
        }
        # The same for the dasha systems it registered, and turned round so a
        # batch names a registered id by its key.
        self._registered_dashas: dict[str, int] = {
            f"dasha_system.{row['key']}": inner.key_parse(f"dasha_system.{row['key']}") & 0xFFFF
            for row in dasha_systems
        }
        self._dasha_names: dict[int, str] = {
            id: key for key, id in self._registered_dashas.items()
        }

    # ── The areas ─────────────────────────────────────────────────────
    #
    # A `cached_property` apiece: the first read builds it and every later
    # one is the same object, so `calendar = sdk.calendar` is a value a
    # consumer can hold (`03-design/surface-areas.md`).

    @cached_property
    def calendar(self) -> CalendarArea:
        """The calendars, and the fixed day they share."""
        return CalendarArea(self)

    @cached_property
    def time(self) -> TimeArea:
        """The scales, the zones and what separates them."""
        return TimeArea(self)

    @cached_property
    def intl(self) -> IntlArea:
        """The locale, its messages and the scripts they are in."""
        return IntlArea(self)

    @cached_property
    def keys(self) -> KeysArea:
        """The catalogue's keys and their packed ids."""
        return KeysArea(self)

    @cached_property
    def geo(self) -> GeoArea:
        """A place's zone, ground height and admin codes, from a geo provider."""
        return GeoArea(self)

    @cached_property
    def frame(self) -> FrameArea:
        """The coordinate conventions a request is expressed in."""
        return FrameArea(self)

    @cached_property
    def chart(self) -> ChartArea:
        """A chart founded at an instant and a place."""
        return ChartArea(self)

    @cached_property
    def almanac(self) -> AlmanacArea:
        """A day, or a run of days, with its limbs."""
        return AlmanacArea(self)

    @cached_property
    def matching(self) -> MatchingArea:
        """What matches without a chart: two names, star to star."""
        return MatchingArea(self)

    @cached_property
    def numerology(self) -> NumerologyArea:
        """What a name and a birth date say under numerology's two systems."""
        return NumerologyArea(self)

    @cached_property
    def naming(self) -> NamingArea:
        """The naming of a child: syllables, names read and checked, and a
        name book."""
        return NamingArea(self)

    @cached_property
    def verify(self) -> VerifyArea:
        """What a text claims of the time, checked against the almanac."""
        return VerifyArea(self)

    @cached_property
    def research(self) -> ResearchArea:
        """Counts and permutation tests over a batch of births."""
        return ResearchArea(self)

    # ── The context itself ────────────────────────────────────────────

    @property
    def engine(self) -> Engine:
        """The engine's own operations, beyond the eight the SDK names.

        **Not `ephemeris`**: `engine` says *this particular engine, not
        the portable contract*, so a consumer reading their own code sees
        the difference between a call that survives changing provider and
        one that does not (ADR-0030).

        Raises `TeistroError` when the context has no ephemeris, or when
        the one it has describes nothing of its own.
        """
        engine = Engine(self.inner)
        # Ask now rather than at the first call, so a context that cannot
        # offer this says so where a caller can act on it.
        engine.manifest_json
        return engine

    @property
    def profile(self) -> str:
        """The id of the profile the settings came from."""
        return self.inner.profile()

    @property
    def settings_json(self) -> str:
        """The resolved settings as their canonical JSON document."""
        return self.inner.settings_json()

    @property
    def settings(self) -> Any:
        """The resolved settings, parsed."""
        return json.loads(self.settings_json)

    @property
    def settings_hash(self) -> str:
        """The settings hash, as the hexadecimal every result stamps."""
        return self.inner.settings_hash().bytes.hex()

    def _record_answer(
        self,
        name: str,
        request: Any,
        detail: Detail,
        fields: Optional[Sequence[str]],
    ) -> Any:
        if isinstance(request, str):
            text = request
        elif isinstance(request, Mapping):
            text = json.dumps(_written(request))
        else:
            raise TypeError(
                f"request: expected the record's request, e.g. {{'date': ...}} for {name}"
            )
        if fields is not None and (
            isinstance(fields, str) or not all(isinstance(path, str) for path in fields)
        ):
            raise TypeError("fields: expected a list of field paths, e.g. ['date.year']")
        mask = None if fields is None else json.dumps(list(fields))
        return json.loads(self.inner.record_answer(name, text, detail, mask))

    def recorded_settings(self, snapshot: Union[Mapping[str, Any], str]) -> Any:
        """A stored baseline settings snapshot translated into what a
        context opens with (`03-design/compat-shim.md` §4): ``natal``,
        ``kp`` and ``muhurta`` (the natal one from the Earth's centre with
        the true node, which a muhurta is searched on), each a
        ``{"profile", "settings"}`` to open a context with,
        the ``ephemeris`` the natal chain needs at its front
        (``"SURYA_SIDDHANTA"`` or ``None``), the ``locale``, and the
        ``notes`` on every field read and set aside. It reads none of this
        context's settings.

        A field or value the translation does not know raises
        `TeistroError` with ``INVALID_ARG`` on ``snapshot.<field>``; one
        the SDK decided not to carry, such as the Surya bija,
        ``UNSUPPORTED``, with the crux as its hint.
        """
        if isinstance(snapshot, str):
            text = snapshot
        elif isinstance(snapshot, Mapping):
            text = json.dumps(dict(snapshot))
        else:
            raise TypeError(
                "snapshot: expected the stored settings, e.g. "
                "{'ayanamsaId': 1, 'houseSystem': 'whole-sign'}"
            )
        return json.loads(self.inner.recorded_settings(text))

    @property
    def last_error(self) -> Error:
        """The outcome of the last call on the context."""
        return self.inner.last_error()

    @property
    def provider(self) -> Optional[EphemerisProvider]:
        """The ephemeris written in Python this context was given."""
        return None if self._host is None else self._host.provider

    def with_settings(
        self, patch: Mapping[str, Any], locale: Optional[str] = None
    ) -> Context:
        """**This context with a settings patch over its settings**: the
        per-call override, without opening a context again.

        ``patch`` names only the knobs it changes, as a context's
        ``settings`` does, and is laid over this context's resolved settings
        (not over its profile); ``locale``, when given, is the one the new
        context renders in. The new context keeps this one's profile id and
        shares its ephemeris and that ephemeris's cache, its registrations,
        its packs and its own provider, so nothing is opened or read again.
        This context is unchanged, and either may be closed first::

            mean = ctx.with_settings({"frame": {"node": "MEAN"}})

        A knob that does not exist, or a merge that breaks a coherence rule,
        raises `TeistroError` naming the knob under ``settings``
        (``settings.frame.nod``).
        """
        if not isinstance(patch, Mapping):
            raise TypeError(
                "patch: expected a settings patch, e.g. {'frame': {'node': 'MEAN'}}"
            )
        if locale is not None and not isinstance(locale, str):
            raise TypeError("locale: expected a locale tag, e.g. 'ne-Deva-NP'")
        inner = self.inner.derive(json.dumps(dict(patch), separators=(",", ":")), locale)
        host = None if self._host is None else self._host.retain()
        return Context(
            self.teistro, inner, host, self._layouts, self._dasha_systems
        )

    def explain_settings(self, knobs: Optional[Sequence[str]] = None) -> SettingsExplained:
        """**Why each knob has its value** (``settings.explain``): each knob
        with its value, the layer that set it (``ROOT``, ``PROFILE``,
        ``CONTEXT`` for the context's ``settings``, ``REQUEST`` for a
        `with_settings` patch), the source the root or the profile cites
        for it, what a difference in it moves (``SKY``, ``SUNRISE``,
        ``RULE``, ``TIME``, ``FORM``) and its effect note in this context's
        locale. ``knobs`` names groups (``frame``) or knobs
        (``frame.ayanamsha``), every knob when left out; an unknown one
        raises `TeistroError` naming it (``knobs[0]``)::

            explained = ctx.explain_settings(["frame", "day.sunrise"])
            explained["knobs"][0]["citation"]  # {"text": ..., "reference": ...}
        """
        asked = _settings_query(knobs, "explain_settings")
        return cast(SettingsExplained, json.loads(self.inner.explain_settings(asked)))

    def check_profile(self, document: Union[ConsumerProfile, str]) -> ProfileChecked:
        """**A consumer profile's document checked** over this context's
        ``profiles``, which it may extend, without building: its id,
        version, hash, canonical text and the settings hash it resolves
        to. A document with the id of one of the context's replaces it, so
        a new version is checked against the rest. A refusal raises
        `TeistroError` named under ``profile`` (``profile.patch.frame.node``
        for a value a lock under it holds)::

            checked = ctx.check_profile({"schema": 1, "id": "house", "version": 2,
                                         "extends": "nepali-drik", "mark": "VERIFIED"})
            checked["hash"]
        """
        text = document if isinstance(document, str) else json.dumps(document, separators=(",", ":"))
        return cast(ProfileChecked, json.loads(self.inner.check_profile(text)))

    def coverage(self) -> Coverage:
        """**What this context answers over** (SR-136): the first and last
        instants its ephemeris covers under its profile (Julian days on UT1)
        with their Gregorian dates, the Bikram Sambat years the shipped table
        holds and those the government published, and each holiday set's
        years. Every date from ``ephemeris["first"]`` to
        ``ephemeris["last"]`` is answered; a lunar month, year or span the
        coverage cuts says so in its ``clipped``::

            span = ctx.coverage()["ephemeris"]
            span["first"]["year"], span["last"]["year"]  # 1800, 2399
        """
        return cast(Coverage, json.loads(self.inner.coverage()))

    def diff_settings(
        self, other: Context, knobs: Optional[Sequence[str]] = None
    ) -> SettingsDiff:
        """**Where two contexts' settings part** (``settings.diff``): each
        knob ``knobs`` names, every one when left out, on which this
        context's settings and ``other``'s differ, both values beside what
        it moves and its effect note in this context's locale::

            committee = Context(profile="nepali-committee")
            drik = Context(profile="nepali-drik")
            [knob["knob"] for knob in committee.diff_settings(drik)["knobs"]]
        """
        if not isinstance(other, Context):
            raise TeistroError(
                Status.INVALID_ARG, "diff_settings compares this context with another Context", field="other"
            )
        asked = _settings_query(knobs, "diff_settings")
        return cast(SettingsDiff, json.loads(self.inner.diff_settings(other.inner, asked)))

    def close(self) -> None:
        """Frees the context, and then whatever its provider held once no
        context derived from it still uses it."""
        self.inner.close()
        if self._host is not None and self._host_held:
            self._host_held = False
            self._host.close()

    def __enter__(self) -> Context:
        return self

    def __exit__(
        self,
        kind: Optional[type[BaseException]],
        value: Optional[BaseException],
        traceback: Optional[TracebackType],
    ) -> None:
        self.close()

    # ── Positions ─────────────────────────────────────────────────────

    def positions(
        self,
        *,
        instants: Sequence[float],
        bodies: Sequence[Body],
        scale: TimeScale = TimeScale.UT1,
        frame: Optional[Frame] = None,
        speeds: bool = True,
        observer: Optional[Observer] = None,
    ) -> PositionGrid:
        """The positions of a grid of bodies at a grid of instants.

        The cells run instants outermost: cell `i * len(bodies) + j` is
        instant `i`, body `j`, which is what `at` reads.

        `observer` is read for positions only under a topocentric
        `frame`: under the default, geocentric frame an observer does not
        move a single position. A chart's place still serves its houses
        and lagna, which are read from the place whatever the frame.
        """
        if not instants:
            raise ValueError("a request needs at least one instant")
        if not bodies:
            raise ValueError("a request needs at least one body")
        bits = self.teistro.pack_frame(
            self.teistro.canonical_frame if frame is None else frame
        )
        request = PositionRequest(
            scale=scale,
            frame_bits=bits,
            speeds=speeds,
            sweep=False,
            jds=list(instants),
            bodies=list(bodies),
            observer=observer,
            conventions=_STANDARD_CONVENTIONS,
        )
        return PositionGrid(
            decode_positions(self._through_provider(lambda: self.inner.positions(request)))
        )

    def _through_provider(self, call: Any) -> Any:
        """Runs a call that may reach a provider written in Python, and
        re-raises what the provider raised.

        Only a code crosses the C boundary, so without this a provider's
        own message would be lost and the caller would see the port's
        summary of it instead.
        """
        if self._host is None:
            return call()
        self._host.raised = None
        try:
            return call()
        except TeistroError as refusal:
            raised = self._host.raised
            if raised is None:
                raise
            # The provider's own exception, with the boundary's refusal
            # kept as its cause: a caller catches the type it wrote, and
            # a traceback still shows what the port made of it.
            raise raised from refusal

@dataclass(frozen=True)
class Placement:
    """Where a graha sits in a set of bhavas."""

    bhava: int
    """The bhava, 1 to 12."""

    method: HouseSystem
    """The house system that produced it."""

    through: float
    """How far through the bhava it is, 0 to 1."""

    from_madhya_deg: float
    """Its distance from the bhava's centre, degrees."""


@dataclass(frozen=True)
class EdgeDistance:
    """How near a body stands to a boundary, which is what an ayanamsha
    that moved would change."""

    sign_deg: float
    """To the nearer edge of its sign, degrees."""

    nakshatra_deg: float
    """To the nearer edge of its nakshatra, degrees."""

    pada_deg: float
    """To the nearer edge of its pada, degrees."""


@dataclass(frozen=True)
class Combustion:
    """What the Sun does to a body."""

    burning: Burning
    """How badly it burns."""

    from_sun_deg: float | None
    """How far from the Sun it stands, degrees, or None when the chart
    carries no Sun — in which case nothing is burnt and this says why
    rather than claiming the sky is clear."""

    orb_deg: float | None
    """Combust inside this, degrees, or None for a body that does not
    burn at all."""

    deep_orb_deg: float | None
    """Deeply combust inside this, degrees, where the table gives one."""


@dataclass(frozen=True)
class Friendship:
    """How a body stands to its dispositor, three ways."""

    natural: Relationship
    """The table's own reading."""

    temporary: Relationship
    """Where the dispositor stands."""

    compound: Relationship
    """The five-fold compound of the two."""

    dispositor: Graha | None
    """The lord of the sign, which all three are with; None only for a
    body the catalogue gives no sign."""


@dataclass(frozen=True)
class Lajjitadi:
    """The lajjitadi a body holds, is ruled out of, and nothing decides."""

    holding: list[AvasthaLajjitadi]
    """The states that hold."""

    ruled_out: list[AvasthaLajjitadi]
    """The states that certainly do not hold."""

    undecided: list[AvasthaLajjitadi]
    """The states nothing decides: the necessary condition holds and what
    narrows it further is not in the chart."""


@dataclass(frozen=True)
class War:
    """A planetary war a body is in."""

    opponent: Graha
    """The other body."""

    is_winner: bool
    """Whether this body won it."""

    apart_deg: float
    """How far apart they stand, degrees."""


@dataclass(frozen=True)
class Sayanadi:
    """A graha's Sayanadi state, with its sub-state under a name of each
    anka (BPHS ch. 45 vv. 30 to 37)."""

    avastha: AvasthaSayanadi
    """The state, Shayana to Nidra."""

    cheshtas: tuple[AvasthaCheshta, ...]
    """The sub-state under a name whose first syllable's anka is 1 to 5, in
    that order."""

    def cheshta(self, anka: int) -> AvasthaCheshta:
        """The sub-state under a name of this anka.

        >>> # state.sayanadi.cheshta(3)

        Raises `ValueError` outside 1 to 5.
        """
        if not 1 <= anka <= 5:
            raise ValueError(f"anka: {anka} is not a syllable's anka; it is 1 to 5")
        return self.cheshtas[anka - 1]


@dataclass(frozen=True)
class GrahaState:
    """What one graha **is**, as opposed to where it is."""

    graha: Graha
    """Which graha."""

    sign: Rashi
    """The sign it stands in."""

    house: int
    """The bhava it falls in, under the chart's placement system."""

    dignity: Dignity
    """Its dignity."""

    friendship: Friendship
    """How it stands to its dispositor."""

    combustion: Combustion
    """What the Sun does to it."""

    age: AvasthaBaladi
    """Which fifth of its sign it stands in."""

    wakefulness: AvasthaJagradadi
    """Awake, dreaming or asleep."""

    deeptadi: AvasthaDeeptadi | None
    """The bright state, where the SDK can decide one."""

    lajjitadi: Lajjitadi
    """The lajjitadi that hold, and the ones nothing decides."""

    war: War | None
    """The war it is in, if it is in one."""

    sayanadi: Sayanadi | None
    """The Sayanadi state and its sub-states, or `None` for a body the
    verses give no number."""

    pushkara_navamsha: bool | None
    """Whether it stands in one of its sign's two pushkara navamshas
    (Vidyamadhaviyam ch. 1 v. 18), or `None` for an outer planet."""

    pushkara_bhaga: bool | None
    """Whether it stands on its sign's pushkara bhaga in the table
    `state.pushkara_bhaga` names, or `None` for a body that table gives no
    row: Jataka Parijata's gives the Moon's alone."""

    marana_karaka_sthana: bool | None
    """Whether it stands in its marana karaka sthana (Jataka Parijata
    ch. 17 vv. 34 and 35), or `None` for Ketu and the outer planets, which
    the verses do not name."""

    boundaries: EdgeDistance
    """How near it stands to a classification boundary."""


@dataclass(frozen=True)
class ServiceBhava:
    """One bhava as the houses service reads it."""

    number: int
    """The bhava, 1 to 12."""

    sign: Rashi
    """The sign its **middle** falls in, which under an unequal division
    is not the sign it begins in."""

    lord: Graha
    """The lord of that sign."""

    quadrant: Quadrant
    """Which third of the wheel it stands in."""


@dataclass(frozen=True)
class DerivedPoint:
    """One derived point: an upagraha or a special lagna."""

    point: Point
    """Which point."""

    longitude_deg: float
    """Its longitude in the chart's zodiac, degrees."""

    sign: Rashi
    """The sign it falls in."""

    boundaries: EdgeDistance
    """How near it stands to a sign, nakshatra or pada edge."""


@dataclass(frozen=True)
class Drishti:
    """One body looking at another."""

    from_graha: Graha
    """The body looking. Named `from_graha` because `from` is a keyword."""

    to: Graha
    """The body looked at."""

    houses: int
    """Which house of the first's sign the second stands in, counting
    inclusively from one."""

    strength: Strength
    """How strongly."""

    from_edge: EdgeDistance
    """How near the looking body stands to a boundary."""

    to_edge: EdgeDistance
    """How near the body looked at stands to one."""


@dataclass(frozen=True)
class SphutaDrishti:
    """One graha's sphuta drishti on another body, by degree (crux C45)."""

    from_graha: Graha
    """The graha looking: one of the seven. Named `from_graha` because
    `from` is a keyword."""

    to: Graha
    """The body looked at, a node included."""

    virupas: float
    """How strongly, in virupas: 0 to 60, Mars's, Jupiter's and Saturn's
    special aspects adding 15, 30 and 45 over their spans."""


@dataclass(frozen=True)
class RashiDrishti:
    """One body's Jaimini rashi drishti."""

    graha: Graha
    """The body whose sign looks."""

    signs: Tuple[Rashi, ...]
    """The three signs its sign aspects, in the zodiac's order from Aries;
    each aspects it back."""


@dataclass(frozen=True)
class GrahaAshtakavarga:
    """One graha's Ashtakavarga."""

    graha: Graha
    """Which graha, Sun to Saturn."""

    bindus: Tuple[int, ...]
    """Its bindus by sign, Aries to Pisces, 0 to 8."""

    reduced: Optional[Tuple[int, ...]]
    """The same after both reductions, when they were made in each graha's
    own Ashtakavarga; None otherwise."""

    rashi_pinda: int
    """Its rashi pinda."""

    graha_pinda: int
    """Its graha pinda."""

    yoga_pinda: int
    """Its yoga pinda, the two together."""


@dataclass(frozen=True)
class BhavaStrength:
    """One bhava's Bhava bala, in virupas."""

    bhava: int
    """Which bhava, 1 to 12."""

    lord: Graha
    """The lord of the sign its madhya falls in."""

    adhipati: float
    """The lord's Shadbala."""

    dig: float
    """From its direction, 0 to 60."""

    drishti: float
    """From the drishtis it receives, which may be negative."""

    special: float
    """From its occupants and its sign's rising, under BPHS's special rules."""

    virupas: float
    """The four together."""


@dataclass(frozen=True)
class BhavaBala:
    """A chart's Bhava bala, read under the context's `strength.bhava_*`
    settings (`03-design/bhava-bala-measured.md`)."""

    bhavas: Tuple[BhavaStrength, ...]
    """Each bhava's, the first to the twelfth."""


@dataclass(frozen=True)
class SthanaBala:
    """A graha's Sthana bala by component, virupas."""

    uchcha: float
    """From its distance to its debilitation point, 0 to 60."""

    saptavargaja: float
    """From its dignity in the seven vargas."""

    ojayugma: float
    """From its rasi's and navamsha's parity, 0, 15 or 30."""

    kendradi: float
    """From its house: 60, 30 or 15."""

    drekkana: float
    """From its decanate: 0 or 15."""

    @property
    def total(self) -> float:
        """The five together."""
        return self.uchcha + self.saptavargaja + self.ojayugma + self.kendradi + self.drekkana


@dataclass(frozen=True)
class KaalaBala:
    """A graha's Kaala bala by component, virupas."""

    nathonnatha: float
    """From the hour, 0 to 60."""

    paksha: float
    """From the Moon's elongation, the Moon's doubled."""

    tribhaga: float
    """60 to the lord of the third of the day or night, and to Jupiter."""

    abda: float
    """15 to the year's lord."""

    masa: float
    """30 to the month's lord."""

    vara: float
    """45 to the weekday's lord."""

    hora: float
    """60 to the hour's lord."""

    ayana: float
    """From its declination."""

    yuddha: float
    """Gained by the victor and lost by the vanquished of a planetary war."""

    @property
    def total(self) -> float:
        """The nine together."""
        return (
            self.nathonnatha
            + self.paksha
            + self.tribhaga
            + self.vara
            + self.hora
            + self.ayana
            + self.abda
            + self.masa
            + self.yuddha
        )


@dataclass(frozen=True)
class GrahaShadbala:
    """One graha's Shadbala, in virupas."""

    graha: Graha
    """Which graha, Sun to Saturn."""

    sthana: SthanaBala
    """Positional strength by component."""

    dig: float
    """Directional strength, 0 to 60."""

    kaala: KaalaBala
    """Temporal strength by component."""

    cheshta: float
    """Motional strength."""

    naisargika: float
    """Natural strength."""

    drik: float
    """Aspectual strength, which may be negative."""

    virupas: float
    """The six together."""

    rupas: float
    """The six together, in rupas."""

    required_rupas: float
    """The rupas it must reach to be strong."""

    strong: bool
    """Whether it reaches them."""

    ishta: float
    """How far it tends to good, 0 to 60 (BPHS ch. 28)."""

    kashta: float
    """How far it tends to harm, 0 to 60."""

    subha_rashmi: float
    """Its auspicious rays, 1 to 7: the mean of its Uchcha and Cheshta rays
    (BPHS ch. 28 v. 5)."""

    ashubha_rashmi: float
    """Its inauspicious rays, 8 less the auspicious."""


@dataclass(frozen=True)
class Shadbala:
    """A chart's Shadbala, read under the context's `strength.*` settings
    (`03-design/shadbala-measured.md`)."""

    grahas: Tuple[GrahaShadbala, ...]
    """Each graha's, Sun to Saturn."""


@dataclass(frozen=True)
class GrahaDashaPhala:
    """One graha's dasha phala (BPHS ch. 28 vv. 7 to 10, ch. 47 vv. 3 to 6)."""

    graha: Graha
    """Which graha, Sun to Ketu."""

    subhankas: Tuple[float, ...]
    """Its Subhanka in the D1, D2, D3, D7, D9, D12 and D30: out of 60 in the
    first and 30 in the rest."""

    subhanka: float
    """The seven together, out of 240."""

    asubhanka: float
    """Their complements together, out of 240."""

    nature: Nature
    """Whether its rasi place is auspicious (benefic), neutral or
    inauspicious (malefic)."""

    phase: DashaPhase
    """Where in its dasha its effects come."""

    favourable: bool
    """Whether its placement makes its dasha favourable."""

    unfavourable: bool
    """Whether its placement makes its dasha unfavourable; both can hold."""


def returns_request(
    start: float, end: float, *, grahas: Sequence[Union[Graha, str]] = (Graha.MOON,)
) -> HitRequest:
    """The hit list that is each graha's returns: its conjunction, at 0°, with
    its own natal place (`03-design/western-returns.md`), the Moon's by
    default (the lunar return); the Sun's is the solar. Asked for several
    grahas, the list also holds each one's crossing of another's natal place,
    its `to` naming the place.

    >>> returns_request(2451546, 2451911.25)["aspects"]
    [0]

    The figure is a chart founded at a return's `instant`, wherever the native
    is (C258): `ctx.chart.found(instant=hit.instant, place=..., ...)`."""
    named = list(grahas)
    return {
        "from": start,
        "to": end,
        "grahas": named,
        "kinds": [HitKind.ASPECT],
        "points": list(named),
        "aspects": [0],
    }

@dataclass(frozen=True)
class NatalPoint:
    """A natal point a transit aspects: a natal graha, the lagna or the
    midheaven. It goes into `HitRequest["points"]` as it comes back in an
    aspect's `to`."""

    point: Literal["GRAHA", "LAGNA", "MIDHEAVEN"]
    graha: Optional[Graha] = None
    """Which graha, for a `"GRAHA"` point; `None` for the angles."""


@dataclass(frozen=True)
class SignIngress:
    """The graha entered a sign; a retrograde ingress enters the one before
    the line it crossed."""

    into: Rashi
    motion: Motion
    kind: HitKind = field(default=HitKind.SIGN_INGRESS, init=False)


@dataclass(frozen=True)
class NakshatraIngress:
    """The graha entered a nakshatra."""

    into: Nakshatra
    motion: Motion
    kind: HitKind = field(default=HitKind.NAKSHATRA_INGRESS, init=False)


@dataclass(frozen=True)
class Station:
    """The graha stood still in longitude."""

    turns: Motion
    """The motion it turned to."""

    kind: HitKind = field(default=HitKind.STATION, init=False)


@dataclass(frozen=True)
class AspectHit:
    """The graha aspected a natal point, or came within or left its orb."""

    to: NatalPoint
    angle: int
    """The angle, 0 to 180 degrees, either side of the natal point (C145)."""

    phase: AspectPhase
    """Where in the orb's window (C146); always exact without an orb."""

    motion: Motion
    kind: HitKind = field(default=HitKind.ASPECT, init=False)


@dataclass(frozen=True)
class VargaIngress:
    """The graha entered a new sign of a divisional chart (C418)."""

    varga: Varga
    """The divisional chart whose sign changed."""

    into: Rashi
    """The sign entered in that chart."""

    motion: Motion
    kind: HitKind = field(default=HitKind.VARGA_INGRESS, init=False)


@dataclass(frozen=True)
class LunarPhase:
    """The Moon reached a principal phase, in the chart's frame (C419)."""

    phase: MoonPhase
    kind: HitKind = field(default=HitKind.LUNAR_PHASE, init=False)


@dataclass(frozen=True)
class PhaseReturn:
    """The Moon's elongation from the Sun came back to the natal chart's
    (C420)."""

    kind: HitKind = field(default=HitKind.PHASE_RETURN, init=False)


@dataclass(frozen=True)
class SolarEclipseHit:
    """A solar eclipse fell on a natal point, within `eclipseOrbDeg`
    (C421)."""

    to: NatalPoint
    eclipse: SolarEclipseKind
    kind: HitKind = field(default=HitKind.SOLAR_ECLIPSE, init=False)


@dataclass(frozen=True)
class LunarEclipseHit:
    """A lunar eclipse fell on a natal point, within `eclipseOrbDeg`
    (C421)."""

    to: NatalPoint
    eclipse: LunarEclipseKind
    kind: HitKind = field(default=HitKind.LUNAR_ECLIPSE, init=False)


HitEvent = Union[
    SignIngress,
    NakshatraIngress,
    Station,
    AspectHit,
    VargaIngress,
    LunarPhase,
    PhaseReturn,
    SolarEclipseHit,
    LunarEclipseHit,
]
"""What a hit was: one event class a kind, each with its `kind`."""


@dataclass(frozen=True)
class Hit:
    """One event of the transit hit list: `event` is one of the `HitEvent`
    classes, `SignIngress`, `NakshatraIngress`, `Station` or `AspectHit` by
    default, each with its `kind`.

    >>> # chart = ctx.chart.found(..., hits={"from": 2460676.5, "to": 2461041.5})
    >>> # saturn = [h for h in chart.hits if h.graha is Graha.SATURN and isinstance(h.event, SignIngress)]
    """

    instant: float
    """When, a UTC Julian day."""

    graha: Graha
    """The transiting graha."""

    event: HitEvent


@dataclass(frozen=True)
class SadeSatiVisit:
    """One stay of Saturn's in a house, half-open."""

    from_: Optional[float]
    """When Saturn entered, a UTC Julian day; `None` before the ephemeris's
    coverage. `from_` because `from` is a keyword."""

    to: Optional[float]
    """When it left; `None` after the ephemeris's coverage."""


@dataclass(frozen=True)
class SadeSatiSpell:
    """Every stay of Saturn's in one house of one period, a retrograde
    re-entry a visit of its own (C148)."""

    house: int
    """The house from the reference, 1 to 12."""

    visits: Tuple[SadeSatiVisit, ...]


@dataclass(frozen=True)
class SadeSati:
    """One Sade Sati: the rising (12th), peak (1st) and setting (2nd) spells,
    in order."""

    phases: Tuple[SadeSatiSpell, ...]


@dataclass(frozen=True)
class SadeSatiReport:
    """A chart's Sade Satis and smaller spells, each period **whole** however
    far its bounds fall outside the window asked about.

    >>> # chart = ctx.chart.found(..., sade_sati={"from": 2460676.5, "to": 2464329.0})
    >>> # peak = chart.sade_sati.sade_sati[0].phases[1].visits[0]
    """

    reference: "GocharReference"
    """What the houses were counted from, and that point's sign."""

    reckoning: Reckoning
    sade_sati: Tuple[SadeSati, ...]
    """Every Sade Sati reaching into the window, in time order."""

    spells: Tuple[SadeSatiSpell, ...]
    """The smaller spells asked for, in time order."""


@dataclass(frozen=True)
class KpSpan:
    """An arc of the zodiac, half-open, in nanoarcseconds (divide by
    `3.6e12` for degrees)."""

    start: int
    end: int


@dataclass(frozen=True)
class KpLevel:
    """One level of a point's lords below the sign: its lord, and the arc
    it rules."""

    lord: Graha
    span: KpSpan


@dataclass(frozen=True)
class KpLords:
    """A point's lords: of its sign, its star, its sub and its sub-sub."""

    sign: Graha
    star: KpLevel
    sub: KpLevel
    sub_sub: KpLevel


@dataclass(frozen=True)
class KpCusp:
    """A cusp, its longitude in nanoarcseconds of the sidereal zodiac."""

    house: int
    """1 to 12."""

    longitude: int
    lords: KpLords


@dataclass(frozen=True)
class KpPlanet:
    """A planet, its longitude in nanoarcseconds of the sidereal zodiac."""

    graha: Graha
    longitude: int
    retrograde: bool
    house: int
    """The house whose cusp arc holds it, 1 to 12."""

    lords: KpLords


@dataclass(frozen=True)
class KpChart:
    """A chart as KP reads it: its cusps, the horary number's when one was
    named, and its planets."""

    system: HouseSystem
    cusps: Tuple[KpCusp, ...]
    planets: Tuple[KpPlanet, ...]


@dataclass(frozen=True)
class KpHouseSignificators:
    """A house's significators in KP Reader VI's order, strongest first
    (C154)."""

    house: int
    in_occupants_stars: Tuple[Graha, ...]
    """(a) Planets in the stars of the house's occupants."""

    occupants: Tuple[Graha, ...]
    """(b) The occupants."""

    in_lords_star: Tuple[Graha, ...]
    """(c) Planets in the star of the house's lord."""

    lord: Graha
    """(d) The house's lord."""

    conjoined: Tuple[Graha, ...]
    """(e) Planets joined to a significator above."""

    aspected: Tuple[Graha, ...]
    """(f) Planets aspecting the house under the settings' node aspects."""

    intercepted: Tuple[Rashi, ...]
    """Signs wholly inside the house."""


@dataclass(frozen=True)
class KpNodeAgency:
    """What a node stands for, in Reader VI's order (C155)."""

    node: Graha
    conjoined: Tuple[Graha, ...]
    star_lord: Graha
    aspecting: Tuple[Graha, ...]
    sign_lord: Graha


@dataclass(frozen=True)
class KpSignificators:
    """A chart's significators: the twelve houses, and the nodes' agency."""

    houses: Tuple[KpHouseSignificators, ...]
    nodes: Tuple[KpNodeAgency, ...]


@dataclass(frozen=True)
class KpReason:
    """Why a planet is a ruling planet: `kind` is `LAGNA_STAR`, `LAGNA_SIGN`,
    `LAGNA_SUB`, `MOON_STAR`, `MOON_SIGN`, `MOON_SUB`, `DAY_LORD` or
    `AGENT`, a node standing for the ruler `of`, `by` being `IN_ITS_SIGN`
    or `CONJOINED` (C152)."""

    kind: str
    of: Optional[Graha] = None
    by: Optional[str] = None


@dataclass(frozen=True)
class KpRejection:
    """A retrograde planet rejecting a ruler through its star, or its sub
    (C153)."""

    retrograde: Graha
    by_star: bool


@dataclass(frozen=True)
class KpRuler:
    """One ruling planet, every reason it rules, and what rejects it."""

    graha: Graha
    reasons: Tuple[KpReason, ...]
    """Every reason it rules, the first the strongest."""

    retrograde: bool
    """Itself retrograde, which the Reader reads as delay and not rejection."""

    rejected_by: Optional[KpRejection]
    """What rejects it under the settings; `None` when it stands."""

    rejected_by_sub: Optional[KpRejection]
    """What would reject it under the other reading of C153."""


@dataclass(frozen=True)
class KpRulingRules:
    """The settings the ruling planets were read under: `count` (`FIVE` or
    `WITH_SUBS`, C150), `node_rulers` (`SIGN_OR_CONJOINED` or `SIGN`, C152)
    and `retrograde_rejection` (`STAR` or `STAR_OR_SUB`, C153)."""

    count: str
    node_rulers: str
    retrograde_rejection: str


@dataclass(frozen=True)
class KpRuling:
    """The ruling planets of a moment, and the settings they were read
    under."""

    rulers: Tuple[KpRuler, ...]
    rules: KpRulingRules

    @property
    def accepted(self) -> Tuple[Graha, ...]:
        """The rulers that stand, in order."""
        return tuple(ruler.graha for ruler in self.rulers if ruler.rejected_by is None)


@dataclass(frozen=True)
class KpReading:
    """A chart read as KP: the chart, its significators and the ruling
    planets of its moment (`03-design/kp.md`).

    >>> # chart = ctx.chart.found(..., kp={"number": 74})
    >>> # standing = chart.kp.ruling.accepted
    """

    chart: KpChart
    significators: KpSignificators
    ruling: KpRuling


@dataclass(frozen=True)
class DignityScores:
    """What each dignity and debility was worth."""

    house: int
    exaltation: int
    triplicity: int
    term: int
    face: int
    detriment: int
    fall: int
    peregrine: int


@dataclass(frozen=True)
class AppliedDignityRules:
    """The terms and triplicities a reading used; `Terms.TABLE` for the
    request's own table."""

    terms: Terms
    triplicities: Triplicities


@dataclass(frozen=True)
class EssentialDignity:
    """The dignities and debilities a planet holds where it stands."""

    house: bool
    exaltation: bool
    triplicity: bool
    term: bool
    face: bool
    detriment: bool
    fall: bool


@dataclass(frozen=True)
class PlanetDignity:
    """One planet's dignities and its score."""

    planet: Graha
    longitude_deg: float
    """Degrees of the chart's zodiac."""

    dignity: EssentialDignity
    peregrine: bool
    """In none of its five dignities, whatever its debilities."""

    score: int
    """Its score from its own dignities alone."""

    reception: int
    """What Lilly's table adds for mutual reception (p. 115): the house's
    score when received by house, the exaltation's when by exaltation,
    nothing for a mixed reception or one by a lesser dignity (C210). A
    total is `score + reception`."""


DignityKind = Literal["house", "exaltation", "triplicity", "term", "face"]
"""One of the five essential dignities, by the name its flag has."""

_DIGNITY_KINDS: Tuple[DignityKind, ...] = ("house", "exaltation", "triplicity", "term", "face")
_DIGNITY_FLAGS = (*_DIGNITY_KINDS, "detriment", "fall")


@dataclass(frozen=True)
class Reception:
    """Two planets each standing in at least one of the other's five
    dignities (Lilly, p. 112), each side reported whole.

    >>> # by_house = [one for one in chart.dignities.receptions if "house" in one.mutual]
    """

    planets: Tuple[Graha, Graha]
    """The two, in the Chaldean order."""

    first_in: EssentialDignity
    """The second's dignities where the first stands."""

    second_in: EssentialDignity
    """The first's dignities where the second stands."""

    @property
    def mutual(self) -> Tuple[DignityKind, ...]:
        """The kinds each stands in of the other's, strongest first; empty
        for a mixed reception."""
        return tuple(
            kind for kind in _DIGNITY_KINDS if getattr(self.first_in, kind) and getattr(self.second_in, kind)
        )


@dataclass(frozen=True)
class DispositorEnd:
    """Where chains of dispositors stop (`03-design/essential-dignities.md`
    §Dispositors, C415)."""

    kind: ChainEnd
    """A planet in its own sign, or a cycle."""

    planets: Tuple[Graha, ...]
    """The planet in its own sign, or the cycle's from its slowest member,
    each in the next one's sign and the last in the first's."""


@dataclass(frozen=True)
class DispositorChain:
    """One planet's dispositors, followed until one repeats."""

    planet: Graha
    """The planet the chain starts from."""

    dispositors: Tuple[Graha, ...]
    """Its dispositor, that planet's, and so on; empty for a planet in its
    own sign."""

    end: DispositorEnd
    """Where it stops: one of the chart's `ends`."""


@dataclass(frozen=True)
class Dispositions:
    """A chart's dispositors under the traditional rulers
    (`03-design/essential-dignities.md` §Dispositors).

    >>> # read = chart.dignities.dispositions
    >>> # sun = next(c for c in read.chains if c.planet is Graha.SUN)
    """

    chains: Tuple[DispositorChain, ...]
    """One chain a planet, in the order `Dignities.planets` gives them."""

    ends: Tuple[DispositorEnd, ...]
    """Where the chains stop, each once, in the order the chains first
    reach it."""

    final_dispositor: Optional[Graha]
    """The one planet in its own sign every chain stops at; `None` for more
    than one end or a cycle (C415)."""

    rulers: Literal["TRADITIONAL"] = "TRADITIONAL"
    """The rulers the chains were followed under: the dignities' own."""


@dataclass(frozen=True)
class Dignities:
    """A chart's essential dignities, with everything that made them: the
    sect, the rule that chose it, the rules and the scores
    (`03-design/essential-dignities.md`).

    >>> # chart = ctx.chart.found(..., dignities={})
    >>> # mars = next(at for at in chart.dignities.planets if at.planet is Graha.MARS)
    """

    sect: Sect
    sect_rule: SectRule
    rules: AppliedDignityRules
    scores: DignityScores
    planets: Tuple[PlanetDignity, ...]
    """The seven in the Chaldean order, Saturn first."""

    receptions: Tuple[Reception, ...]
    """Every pair in reception, in the Chaldean order of the first and then
    the second."""

    dispositions: Dispositions
    """The seven's chains of dispositors, where they stop, and the final
    dispositor when every chain stops at one."""


_CHALDEAN_NAMES = ("saturn", "jupiter", "mars", "sun", "venus", "mercury", "moon")
"""The seven in the Chaldean order, as the `fortitude_houses` almuten
columns name them."""

_ACCIDENTAL_LINES = (
    "direct",
    "retrograde",
    "swift",
    "slow",
    "superior_oriental",
    "superior_occidental",
    "inferior_oriental",
    "inferior_occidental",
    "increasing",
    "decreasing",
    "free_from_combustion",
    "cazimi",
    "combust",
    "under_beams",
    "conjunct_benefic",
    "conjunct_north_node",
    "trine_benefic",
    "sextile_benefic",
    "conjunct_malefic",
    "conjunct_south_node",
    "opposed_malefic",
    "square_malefic",
    "besieged",
    "regulus",
    "spica",
    "algol",
)
"""Lilly's accidental lines, in the order the `fortitudes` section scores
them."""


@dataclass(frozen=True)
class AccidentalRules:
    """The orbs and limits Lilly's accidental fortitudes were judged by
    (`03-design/essential-dignities.md` §Accidental fortitudes). Handed
    back as a request's `rules`, it asks for the same again."""

    combustion_deg: float
    """Combust within this many degrees of the Sun."""

    combustion_in_sign: bool
    """Whether combustion also asks for the Sun's sign (C211)."""

    beams_deg: float
    """Under the beams within this many degrees (C212)."""

    cazimi_deg: float
    """Cazimi within this many degrees."""

    cusp_orb_deg: float
    """A planet this near the next cusp is in its house (p. 33, C214)."""

    star_orb_deg: float
    """With a star within this many degrees."""

    partile: Partile
    """By the same degree, Lilly's, or within `partile_orb_deg` of the exact
    aspect (C216)."""

    partile_orb_deg: float
    """The orb of `Partile.WITHIN`; 0 for `SAME_DEGREE`."""

    siege: Siege
    """Within one sign, Lilly's example, or on an arc no wider than
    `siege_span_deg` (C215)."""

    siege_span_deg: float
    """The span of `Siege.WITHIN`; 0 for `SAME_SIGN`."""

    mean_motion_deg: Tuple[float, ...]
    """The mean daily motions swift and slow are judged against, the seven
    in the Chaldean order."""

    def _record(self) -> Dict[str, Any]:
        """The rules as a request writes them."""

        def with_orb(member: Member, field: str, orb: float) -> Any:
            return {"WITHIN": {field: orb}} if member.key == "WITHIN" else member.key

        return {
            "combustionDeg": self.combustion_deg,
            "combustionInSign": self.combustion_in_sign,
            "beamsDeg": self.beams_deg,
            "cazimiDeg": self.cazimi_deg,
            "cuspOrbDeg": self.cusp_orb_deg,
            "starOrbDeg": self.star_orb_deg,
            "partile": with_orb(self.partile, "orbDeg", self.partile_orb_deg),
            "siege": with_orb(self.siege, "spanDeg", self.siege_span_deg),
            "meanMotionDeg": list(self.mean_motion_deg),
        }


@dataclass(frozen=True)
class AccidentalScores:
    """What each of Lilly's accidental lines was worth (p. 115): positive
    for a fortitude, negative for a debility. Handed back as a request's
    `scores`, it asks for the same again."""

    houses: Tuple[int, ...]
    """The first house to the twelfth."""

    direct: int
    retrograde: int
    swift: int
    slow: int
    superior_oriental: int
    """Saturn, Jupiter or Mars oriental."""

    superior_occidental: int
    """Saturn, Jupiter or Mars occidental."""

    inferior_oriental: int
    """Venus or Mercury oriental."""

    inferior_occidental: int
    """Venus or Mercury occidental."""

    increasing: int
    decreasing: int
    free_from_combustion: int
    cazimi: int
    combust: int
    under_beams: int
    conjunct_benefic: int
    conjunct_north_node: int
    trine_benefic: int
    sextile_benefic: int
    conjunct_malefic: int
    conjunct_south_node: int
    opposed_malefic: int
    square_malefic: int
    besieged: int
    regulus: int
    spica: int
    algol: int

    def _record(self) -> Dict[str, Any]:
        """The scores as a request writes them."""
        return {
            "houses": list(self.houses),
            **{_camel(line): getattr(self, line) for line in _ACCIDENTAL_LINES},
        }


@dataclass(frozen=True)
class AlmutenRules:
    """How a chart's almutens are read, Lilly's by default
    (`03-design/essential-dignities.md` §The almuten).

    >>> sign = AlmutenRules(place=PlaceReading.SIGN)
    """

    place: PlaceReading = PlaceReading.DEGREE
    """What of a place its dignities are counted from: the degree (all
    five) or the sign (house, exaltation, triplicity), C218."""

    fortune: FortuneRule = FortuneRule.DAY_AND_NIGHT
    """How Fortune is taken by night: Lilly's, reversed, or reversed while
    the Moon is up (C220, C221)."""


@dataclass(frozen=True)
class AlmutenTotal:
    """One planet's total in an almuten's ranking."""

    planet: Graha
    total: int


@dataclass(frozen=True)
class Almuten:
    """An almuten as a ranking. Lilly breaks no tie, so every planet
    holding the greatest total is an almuten (C219)."""

    totals: Tuple[AlmutenTotal, ...]
    """The seven's totals, in the Chaldean order."""

    almutens: Tuple[Graha, ...]
    """Every planet holding the greatest total: one unless they tie."""

    partakers: Tuple[Graha, ...]
    """Every planet holding the next total down, Chapter CV's partakers;
    empty when all seven tie."""

    @staticmethod
    def _of(planets: Sequence[Graha], totals: Sequence[int]) -> "Almuten":
        top = max(totals)
        below = [total for total in totals if total < top]

        def holding(total: Optional[int]) -> Tuple[Graha, ...]:
            return tuple(planet for planet, each in zip(planets, totals) if each == total)

        return Almuten(
            totals=tuple(AlmutenTotal(planet=planet, total=total) for planet, total in zip(planets, totals)),
            almutens=holding(top),
            partakers=holding(max(below)) if below else (),
        )


@dataclass(frozen=True)
class Almutens:
    """A chart's almutens three ways, with the rules that made them.

    >>> # lord = chart.fortitudes.almutens.figure.almutens  # Lilly's lord of the geniture
    """

    rules: AlmutenRules
    fortune_deg: float
    """The Part of Fortune, one of the five places."""

    figure: Almuten
    """Lilly's almuten of the figure: each planet's `net`."""

    places: Almuten
    """Chapter CV's: essential dignities over the ascendant, midheaven,
    Sun, Moon and Fortune."""

    houses: Tuple[Almuten, ...]
    """Each house's, of its cusp, the first to the twelfth."""


@dataclass(frozen=True)
class AccidentalSky:
    """What a chart's accidental fortitudes were read from, in the chart's
    zodiac."""

    houses: HouseSystem
    """Regiomontanus, Lilly's, unless a profile names another division for
    the `hellenistic` module."""

    cusps_deg: Tuple[float, ...]
    """The twelve cusps, the first to the twelfth."""

    ascendant_deg: float
    """The ascendant, from the chart's angles: whole-sign and equal houses
    do not put it on a cusp."""

    midheaven_deg: float
    """The midheaven, from the chart's angles."""

    speeds_deg_per_day: Tuple[float, ...]
    """The seven's daily motions in the Chaldean order, negative when
    retrograde."""

    north_node_deg: float
    regulus_deg: float
    """The star's apparent place of date, as are Spica's and Algol's."""

    spica_deg: float
    algol_deg: float


@dataclass(frozen=True)
class AccidentLine:
    """One accidental line a planet meets, and what it scores for that
    planet: orientality scores Saturn, Jupiter and Mars one way and Venus
    and Mercury the other."""

    accident: Accident
    points: int


@dataclass(frozen=True)
class PlanetAccidents:
    """One planet's accidental fortitudes and debilities."""

    planet: Graha
    house: int
    """Its house, 1 to 12, under the five-degree rule."""

    accidents: Tuple[AccidentLine, ...]
    """Every line beyond its house, in Lilly's order."""

    fortitude: int
    """The sum of its fortitudes, its house's included."""

    debility: int
    """The sum of its debilities, its house's included, as a positive
    number."""

    net: int
    """Lilly's net over the whole table: its essential `score + reception`
    and `fortitude - debility`."""


@dataclass(frozen=True)
class Fortitudes:
    """Both halves of Lilly's table in one chart, with everything that made
    them (`03-design/essential-dignities.md` §Accidental fortitudes).

    >>> # chart = ctx.chart.found(..., fortitudes={})
    >>> # strongest = max(chart.fortitudes.planets, key=lambda at: at.net)
    """

    dignities: Dignities
    """The essential half, which the chart's `dignities` also reads."""

    sky: AccidentalSky
    rules: AccidentalRules
    scores: AccidentalScores
    planets: Tuple[PlanetAccidents, ...]
    """The seven in the Chaldean order, Saturn first."""

    almutens: Almutens


@dataclass(frozen=True)
class LotRules:
    """The rules a chart's lots were read under, every field filled."""

    sect_rule: SectRule
    fortune: FortuneRule
    """How Fortune is taken by night (C221)."""


@dataclass(frozen=True)
class LotPlace:
    """Where a lot fell, in the chart's zodiac."""

    longitude_deg: float
    """Degrees in [0, 360)."""

    sign: Rashi
    lord: Graha
    """The sign's lord, the lot's ruler."""

    house: int
    """1 to 12, counted in whole signs from the ascendant's sign."""


@dataclass(frozen=True)
class PlacedLot:
    """One lot and where it fell."""

    lot: Lot
    place: LotPlace


@dataclass(frozen=True)
class Lots:
    """A chart's lots, with its sect and the rules they were read under
    (`03-design/hellenistic-lots.md`).

    >>> # chart = ctx.chart.found(..., lots={})
    >>> # fortune = next(at for at in chart.lots.lots if at.lot is Lot.FORTUNE).place.sign
    """

    sect: Sect
    request: LotRules
    fortune_reversed: bool
    """Whether Fortune was counted from the Moon to the Sun, and Daimon the
    other way."""

    lots: Tuple[PlacedLot, ...]
    """All fourteen, in the catalogue's order."""


@dataclass(frozen=True)
class ConsiderationRules:
    """The rules a chart's considerations were read under, every field
    filled."""

    moon_late_from_deg: float
    """From what degree of her sign the Moon is late (C229)."""

    orbs_deg: Tuple[float, ...]
    """The seven whole orbs in the Chaldean order: Saturn, Jupiter, Mars,
    the Sun, Venus, Mercury, the Moon (C230)."""


@dataclass(frozen=True)
class Perfection:
    """An aspect the Moon perfects with a planet."""

    planet: Graha
    aspect: PtolemaicAspect
    days: float
    """Days until it is exact, at the motions of the moment."""

    gap_deg: float
    """How far it is from exact now, degrees."""


@dataclass(frozen=True)
class MoonCourse:
    """Where the Moon is going before she leaves her sign (p. 112)."""

    next: Optional[Perfection]
    """Her first perfection before she leaves her sign; `None` when void by
    that reading."""

    within_orb: Optional[Perfection]
    """The first already within the two planets' moieties; `None` when void
    by Lilly's moieties (C230)."""

    days_in_sign: float
    eased: bool
    """Taurus, Cancer, Sagittarius or Pisces, where void "somewhat she
    performes"."""


@dataclass(frozen=True)
class Radicality:
    """Whether the figure is radical (p. 121)."""

    hour_lord: Graha
    """The lord of the chart's planetary hour."""

    ascendant_lord: Graha
    grounds: Tuple[RadicalGround, ...]
    """Every ground that holds; empty when the figure is not radical."""


@dataclass(frozen=True)
class AscendantClause:
    """The Ascendant's degree (p. 122)."""

    sign: Rashi
    degree: float
    """Degrees within the sign, [0, 30)."""

    early: bool
    """Fewer than 3 degrees rise."""

    late: bool
    """27 degrees or more rise."""

    short_ascension: bool
    """A sign of short ascension, Capricorn to Gemini."""


@dataclass(frozen=True)
class MoonClause:
    """The Moon's place and course (pp. 112, 122)."""

    sign: Rashi
    degree: float
    late: bool
    late_sign: bool
    """Gemini, Scorpio or Capricorn."""

    via_combusta: bool
    """Libra 15° to Scorpio 15°."""

    course: MoonCourse


@dataclass(frozen=True)
class SeventhClause:
    """The seventh house and its lord (pp. 122–123)."""

    cusp_deg: float
    lord: Graha
    infortunes_in_house: Tuple[Graha, ...]
    """Saturn and Mars when counted in the seventh house (C231)."""

    lord_retrograde: bool
    lord_combust: bool
    lord_in_fall: bool
    lord_in_infortune_term: bool
    lord_net: int
    """Essential and accidental fortitudes less debilities."""


@dataclass(frozen=True)
class Considerations:
    """A chart's considerations before judgement, each clause with the facts
    it rests on and none folded into a verdict
    (`03-design/hellenistic-considerations.md`).

    >>> # chart = ctx.chart.found(..., considerations={})
    >>> # radical = bool(chart.considerations.radicality.grounds)
    """

    radicality: Radicality
    ascendant: AscendantClause
    moon: MoonClause
    seventh: SeventhClause
    saturn_house: int
    """1 to 12."""

    saturn_retrograde: bool
    ascendant_lord_combust: bool
    rules: ConsiderationRules


@dataclass(frozen=True)
class PerfectionRules:
    """The rules a chart's perfection was read under."""

    orbs_deg: Tuple[float, ...]
    """The seven whole orbs in the Chaldean order (p. 107)."""

    horizon_days: Optional[float]
    """The horizon asked for; `None` when unset, until the swifter
    significator leaves its sign (C232)."""

    within_sign: bool
    """Whether a third planet's contact counted only before the planet
    applying left its sign (C234)."""


@dataclass(frozen=True)
class Application:
    """The significators coming to an aspect (p. 107)."""

    aspect: PtolemaicAspect
    days: float
    """Days until it is exact."""

    applying: Graha
    """The significator whose motion closes it."""

    kind: ApplicationKind
    gap_deg: float
    """How far it is from exact now, degrees."""

    within_moieties: bool
    """Whether the gap is already within the two planets' moieties of orb."""


@dataclass(frozen=True)
class Separation:
    """Two planets past an aspect and still within their moieties (p. 110)."""

    aspect: PtolemaicAspect
    past_deg: float
    """How far past exact, degrees."""


@dataclass(frozen=True)
class Impediment:
    """What stops or hinders the application (pp. 110–113)."""

    kind: ImpedimentKind
    significator: Graha
    """The significator it falls on."""

    third: Optional[Graha]
    """The third planet; `None` for a refranation."""

    aspect: PtolemaicAspect
    """The aspect the third perfects, or the one refrained from."""

    days: float
    """Days until the contact, or the station."""


@dataclass(frozen=True)
class Translation:
    """A lighter planet carrying one significator's light to the other
    (p. 111)."""

    translator: Graha
    from_: Graha
    """The significator it separates from (`from` is Python's own word)."""

    to: Graha
    separating: Separation
    aspect: PtolemaicAspect
    """The aspect it applies to `to` by."""

    days: float
    received: EssentialDignity
    """The dignities of `from_` the translator stands in: how it is received
    (p. 126)."""


@dataclass(frozen=True)
class ContactAhead:
    """A significator's application to a collector."""

    aspect: PtolemaicAspect
    days: float


@dataclass(frozen=True)
class Collection:
    """A heavier planet both significators apply to (p. 112); who must
    receive whom is C233."""

    collector: Graha
    from_querent: ContactAhead
    from_quesited: ContactAhead
    collector_in_querent: EssentialDignity
    collector_in_quesited: EssentialDignity
    querent_in_collector: EssentialDignity
    quesited_in_collector: EssentialDignity


@dataclass(frozen=True)
class SignificatorPlace:
    """Where a significator stands."""

    planet: Graha
    house: int
    """1 to 12."""

    dignity: EssentialDignity


@dataclass(frozen=True)
class Ways:
    """The ways of perfection (pp. 125–127): what they weigh, and which
    hold."""

    querent: SignificatorPlace
    quesited: SignificatorPlace
    mutual_by_house: bool
    """Each stands in the other's house."""

    infortunes_between: Tuple[Graha, ...]
    """Saturn and Mars among the thirds that come between the significators
    before they perfect."""

    moon_relays: bool
    """The Moon, neither significator, separating from the quesited's and
    coming next to the querent's."""

    quesited_in_ascendant: bool
    held: Tuple[Way, ...]
    """The ways the figure holds, in `Way`'s order."""


@dataclass(frozen=True)
class Matter:
    """Whether a horary matter is brought to pass: the relations between two
    significators with the facts each rests on, never a verdict
    (`03-design/hellenistic-perfection.md`).

    >>> # chart = ctx.chart.found(..., perfection={"house": 7})
    >>> # perfects = bool(chart.perfection.ways.held)
    """

    querent: Graha
    quesited: Graha
    application: Optional[Application]
    separation: Optional[Separation]
    impediments: Tuple[Impediment, ...]
    translations: Tuple[Translation, ...]
    collections: Tuple[Collection, ...]
    ways: Ways
    horizon_days: float
    """How many days ahead it was read."""

    rules: PerfectionRules


class AnnualDashaRules(TypedDict, total=False):
    """Where the sources differ on an annual dasha, each a named reading
    (`03-design/annual-dashas.md`).

    >>> rules: AnnualDashaRules = {"clock": {"DAYS": 360}, "depth": 1}
    """

    clock: Union[Literal["SUN_DEGREES", "EVEN"], "YearOfDays"]
    """What a unit of the year is (crux C122): `"SUN_DEGREES"`, the Sun's
    motion through one degree and the source's own, so the year closes on
    the next return; an `"EVEN"` share of the time between the returns; or
    `{"DAYS": n}`, the whole year as so many civil days from the return,
    the printed durations (360, and 365 for the Patyayini)."""

    balance: Literal["NATAL_MOON", "ENTRY_MOON", "WHOLE"]
    """Where a nakshatra year's balance comes from (crux C123): what
    remained of the birth Moon's nakshatra, the source's own; the Moon's at
    the return; or none."""

    measure: BalanceMeasure
    """How the balance is measured, by arc or by time; absent, each
    balance's source's own: by arc for the birth Moon, by time for the Moon
    at the return."""

    birth_period: BirthPeriod
    """How the first lord's two pieces are divided among sub-lords, as the
    natal birth period's; `"COMPRESSED"` by default."""

    depth: int
    """How many levels the periods go down: 2, mahadashas and antardashas,
    by default."""


class DrishtiRules(TypedDict, total=False):
    """How the Tajika aspects read a pair less than a degree past."""

    sub_degree: Literal["POORNA", "ISHRAFA"]
    """Poorna, the default, or Ishrafa (crux C112)."""


class MasaPhalaRules(TypedDict, total=False):
    """The floors the month's and the day's results judge strong and weak
    by, and when the Moon wanes (`03-design/varshesha.md`, "The month's
    results").

    >>> floors: MasaPhalaRules = {"strong_from": 9 * 3600}
    """

    weak_below: int
    """The strength below which a planet with no dignity is weak, in
    **sub-sub units**, 3600 to a unit: `5 * 3600` by default."""
    strong_from: int
    """The strength from which a planet is strong, sub-sub units;
    `10 * 3600` by default, never below `weak_below`."""
    kshina: KshinaRule
    """When the Moon wanes and so counts a malefic: the gloss's
    `DARK_EIGHTH_TO_BRIGHT_EIGHTH` by default."""


class SahamRules(TypedDict, total=False):
    """Where the sources differ on a saham, each a named reading
    (`03-design/tajika-sahams.md`).

    >>> rules: SahamRules = {"add_sign": "SIGNS", "houses": "EQUAL"}
    """

    add_sign: Literal["DEGREES", "SIGNS", "NEVER"]
    """When a saham is carried a sign further: when c does not fall between
    b and a by degrees, the source's own; by whole signs, as a widely used
    program reads it; or never."""

    houses: Literal["SRIPATI", "CHALIT", "EQUAL"]
    """Where a house's point stands: Sripati's mid-point built from the
    angles, the source's own; the chart's chalit under its profile; or
    equal houses from the lagna's degree."""

    roga: Literal["LAGNA", "SATURN"]
    """Roga's formula: lagna − Moon + lagna, or the other authority's
    Saturn − Moon + lagna."""


class SahamStrengthReadings(TypedDict, total=False):
    """Where the sources differ on a saham's strength
    (`03-design/tajika-saham-strength.md`).

    >>> readings: SahamStrengthReadings = {"natures": "PARASHARI"}
    """

    natures: Literal["CHAPTER", "PARASHARI"]
    """Which planets are benefic and malefic: the chapter's own, the Sun a
    malefic among them, or the catalogue's Parashari natures."""

    friendship: Literal["POSITIONAL", "NATURAL"]
    """Tajika's positional friendship, the source's, or the catalogue's
    natural one."""

    weak_below: int
    """The Vishwa bala below which a saham's lord is weak, in **sub-sub
    units**, 3600 to a unit: `5 * 3600` by default."""


class VarsheshaRules(TypedDict, total=False):
    """Where the sources differ on the lord of the year, each a named
    reading (`03-design/varshesha.md`).

    >>> rules: VarsheshaRules = {"moon": "LIKE_ANY_OTHER"}
    """

    none_aspects: Literal["MUNTHA_LORD", "ANNUAL_LAGNA_LORD", "STRONGEST"]
    """Who takes the year when nobody aspects the lagna: the Muntha's lord
    by default, the annual lagna's lord, or the Nilakanthi's strongest of
    the five."""

    tied: Literal["MUNTHA_LORD", "DINA_RATRI_PATI"]
    """Who takes it on an outright tie."""

    moon: Literal["PASSED_OVER", "ITHASALA", "LIKE_ANY_OTHER"]
    """Whether the Moon may hold it: passed over by default, stepping down
    to the next claimant and else to its Ithasala successor; the
    Nilakanthi's successor at once; or like any other."""

    moon_partner: Literal["ANY_PLANET", "OFFICE_BEARER"]
    """Who may succeed the Moon: any planet by default, or only an
    office-bearer."""

    drishti: "DrishtiRules"
    """How the Ithasala the Moon's successor needs is read."""


class YogaRules(TypedDict, total=False):
    """Where the source leaves the sixteen Tajika yogas a choice, each a
    named reading (`03-design/tajika-yogas.md`).

    >>> rules: YogaRules = {"tambira": "EITHER_LORD", "strong_from": 12 * 3600}
    """

    drishti: "DrishtiRules"
    """How a pair less than a degree past reads (crux C112)."""

    weak_below: int
    """The strength below which a planet with no dignity is weak, in
    **sub-sub units**, 3600 to a unit: `5 * 3600` by default (crux C116)."""

    strong_from: int
    """The strength from which a planet is strong, sub-sub units; `10 * 3600`
    by default."""

    tambira: Literal["KARYESHA", "EITHER_LORD"]
    """Which lord a Tambira lets reach the next sign: the definition's
    karyesha by default, or either, the source's "some authorities"."""

    moon_benefic: Literal["ALWAYS", "WAXING"]
    """When the Moon counts among Kuttha's benefics: always by default,
    Charak's list, or waxing, the commentary's "full Moon" (crux C117)."""




@dataclass(frozen=True)
class ProgressedPlanet:
    """A planet of the progressed chart."""

    graha: Graha
    longitude_deg: float
    """Its longitude in the chart's zodiac."""

    tropical_deg: float
    speed_deg_per_day: float
    """Degrees a day at the instant of sky; below zero when retrograde."""


@dataclass(frozen=True)
class ProgressedAngles:
    """The progressed angles, by the request's `angles` (C237)."""

    ascendant_deg: float
    midheaven_deg: float


@dataclass(frozen=True)
class Progressed:
    """The chart at the instant of sky that measures an instant of life."""

    life: float
    sky: float
    armc_deg: float
    """The progressed meridian's right ascension."""

    angles: ProgressedAngles
    grahas: Tuple[ProgressedPlanet, ...]


@dataclass(frozen=True)
class DirectedPlanet:
    """A birth's planet moved by the direction's arc."""

    graha: Graha
    longitude_deg: float


@dataclass(frozen=True)
class Directed:
    """A birth's points moved by one arc."""

    life: float
    arc_deg: float
    """The arc; a solar arc is signed."""

    ascendant_deg: float
    midheaven_deg: float
    planets: Tuple[DirectedPlanet, ...]


@dataclass(frozen=True)
class ProgressedContact:
    """One exact aspect a progressed planet makes to a radical point."""

    life: float
    """The instant of life it falls due, a UTC Julian day."""

    sky: float
    """The instant of sky it is exact at."""

    graha: Graha
    to: "NatalPoint"
    angle: int
    """A whole degree 0 to 180."""

    motion: Motion


@dataclass(frozen=True)
class MutualContact:
    """Two progressed planets exactly in aspect with each other: a line of
    Leo's "P. to P." list (*The Progressed Horoscope*, p. 41)."""

    life: float
    """The instant of life it falls due, a UTC Julian day."""

    sky: float
    """The instant of sky it is exact at."""

    first: Graha
    """The first planet, in the request's order."""

    second: Graha
    angle: int
    """A whole degree 0 to 180."""


@dataclass(frozen=True)
class ProgressedParallel:
    """A stretch of life a progressed planet stands within the orb of a
    radical point's distance from the equator, on either side of it (Leo,
    *The Progressed Horoscope*, p. 34)."""

    graha: Graha
    to: "NatalPoint"
    enters: Optional[float]
    """The instant of life it came within the orb, a UTC Julian day;
    `None` when it already stood within it at the window's start."""

    leaves: Optional[float]
    """The instant of life it left the orb; `None` when it still stood
    within it at the window's end."""

    closest: float
    """The first instant of life the two distances stood closest: the
    exact parallel, when the span reaches it."""

    closest_deg: float
    """How far apart the two distances stood then, degrees."""

    contrary: bool
    """Whether the two stood on opposite sides of the equator then."""


@dataclass(frozen=True)
class Progressions:
    """A birth read through its progressions
    (`03-design/western-progressions.md`): `progressed` and `directed` are
    `None` without `at`, `contacts` `None` without a window, and
    `parallels` and `mutual` `None` unless the window asked for them.

    >>> # chart = ctx.chart.found(..., progressions={"at": 2460676.5})
    >>> # moon = next(g for g in chart.progressions.progressed.grahas if g.graha is Graha.MOON)
    """

    progressed: Optional[Progressed]
    directed: Optional[Directed]
    contacts: Optional[Tuple[ProgressedContact, ...]]
    parallels: Optional[Tuple[ProgressedParallel, ...]] = None
    mutual: Optional[Tuple[MutualContact, ...]] = None


@dataclass(frozen=True)
class WesternAspectRow:
    """One pair of planets within an aspect's orb
    (`03-design/western-aspects.md`), the pair in catalogue order."""

    first: Graha
    second: Graha
    aspect: WesternAspect
    apart_deg: float
    """The shorter arc between them, degrees 0 to 180."""

    from_exact_deg: float
    """How far that arc is from the aspect's exact angle, degrees."""

    orb_deg: float
    """The orb the model allowed the pair at this aspect, degrees."""

    applying: bool
    """Whether the faster planet is closing on the exact angle."""


class WesternConfigurationRequest(WesternAspectRequest, total=False):
    """The aspect configurations to find in every chart
    (`03-design/western-configurations.md`): the aspect table the shapes
    are made of, as `WesternAspectRequest` spells it, and `stelliumLeast`,
    the bodies in one tropical sign that make a stellium, three or more
    (three by default).

    >>> leo: WesternConfigurationRequest = {}
    >>> four: WesternConfigurationRequest = {"stelliumLeast": 4}
    """

    stelliumLeast: int


WesternConfigurationKind = Literal[
    "GRAND_TRINE",
    "T_SQUARE",
    "GRAND_CROSS",
    "YOD",
    "KITE",
    "MYSTIC_RECTANGLE",
    "STELLIUM",
]
"""Which aspect configuration a shape is."""


@dataclass(frozen=True)
class WesternConfiguration:
    """One shape a chart's planets make, of aspects the chart holds
    (`03-design/western-configurations.md`)."""

    kind: WesternConfigurationKind
    bodies: Tuple[Graha, ...]
    """Its bodies, in the order the chart's planets are read."""

    apex: Optional[Graha]
    """The graha a T-square, yod or kite points at; `None` for the others."""

    sign: Optional[Rashi]
    """The tropical rashi a stellium stands in; `None` for the others."""

    widest_from_exact_deg: Optional[float]
    """How far from exact its loosest aspect is, degrees; `None` for a
    stellium."""

    inside: Tuple[int, ...]
    """The positions in the chart's tuple of the larger shapes this one
    is wholly inside; empty when it stands alone."""


class WesternHouseRequest(TypedDict, total=False):
    """What a chart's Western houses are asked (`03-design/western-houses.md`):
    `system`, the division, a `HouseSystem` or its key; the profile's
    `houses.module_overrides.western` when absent, else Placidus, the
    division Leo's figures are cast in (C249).

    >>> leo: WesternHouseRequest = {}
    >>> koch: WesternHouseRequest = {"system": HouseSystem.KOCH}
    """

    system: Union[HouseSystem, str]


@dataclass(frozen=True)
class Antiscion:
    """A planet's two reflections, tropical degrees
    (`03-design/western-antiscia.md`)."""

    graha: Graha
    antiscion_deg: float
    """Its reflection about the solstices: 180° less its longitude."""

    contrantiscion_deg: float
    """Its reflection about the equinoxes: 360° less its longitude."""


@dataclass(frozen=True)
class AntiscionRow:
    """Two planets in antiscion within the orb: in a chart's own pair the
    two in catalogue order, across a synastry the chart's first and the
    partner's second."""

    first: Graha
    second: Graha
    contrary: bool
    """Whether it is the contrantiscion, the reflection about the equinoxes."""

    apart_deg: float
    """How far the one's reflection stands from the other, degrees."""

    orb_deg: float
    """The orb the request allowed the pair, degrees."""


@dataclass(frozen=True)
class Antiscia:
    """A chart's antiscia (Lilly, *Christian Astrology*, pp. 90–92):
    each planet's reflections, the pairs within the orb closest first, and
    the planets the orbs give none."""

    points: Tuple[Antiscion, ...]
    pairs: Tuple[AntiscionRow, ...]
    unpaired: Tuple[Graha, ...]
    on_cusps: Tuple[CuspAntiscion, ...]
    """The reflections upon a cusp's very degree (C251); empty unless the
    request asked `cusps`."""

    cusp_system: Optional[HouseSystem]
    """The division `on_cusps` was read in; `None` unless asked."""


@dataclass(frozen=True)
class CuspAntiscion:
    """A planet's reflection upon a cusp's very degree, its own sign and
    whole degree (Lilly, *Christian Astrology*, p. 165; C251)."""

    graha: Graha
    house: int
    """The house whose cusp it falls upon, 1 to 12."""

    contrary: bool
    """Whether it is the contrantiscion, the reflection about the equinoxes."""


@dataclass(frozen=True)
class WesternHousePlacement:
    """Where a planet is counted among a chart's Western houses."""

    graha: Graha
    house: int
    """The house whose cusp it has passed and whose next cusp it has not."""

    with_ascendant: bool
    """Whether Leo counts it with the ascendant (C250): in the first house,
    or above the ascendant no further than the degree that rose one
    sidereal hour before; its house is never moved for it."""


@dataclass(frozen=True)
class HarmonicPoint:
    """A point of a harmonic chart: a planet, the ascendant or the
    midheaven."""

    point: Literal["GRAHA", "ASCENDANT", "MIDHEAVEN"]
    graha: Optional[Graha] = None
    """Which planet, for a `"GRAHA"` point; `None` for an angle."""


@dataclass(frozen=True)
class HarmonicPlaced:
    """A point's place in a harmonic chart."""

    point: HarmonicPoint
    longitude_deg: float
    """Its longitude multiplied by the harmonic, degrees in `[0, 360)`."""

    house: int
    """Its equal house from the harmonic ascendant, 1 to 12 (C254)."""


@dataclass(frozen=True)
class HarmonicRow:
    """Two points meeting in a harmonic chart, within the orb of each other
    there: the planets in the catalogue's order first, then the ascendant,
    then the midheaven."""

    first: HarmonicPoint
    second: HarmonicPoint
    apart_deg: float
    """How far apart they stand in the harmonic chart, degrees."""

    multiple: int
    """Which multiple k of the harmonic's aspect, k × 360° / n, they stand
    at in the chart itself."""

    orb_deg: float
    """The orb the request allowed, degrees."""


@dataclass(frozen=True)
class HarmonicChart:
    """A chart's harmonic chart (Addey, *Harmonics in Astrology*), in the
    chart's own zodiac (C253)."""

    harmonic: int
    points: Tuple[HarmonicPlaced, ...]
    """The planets in the catalogue's order, then the ascendant and the
    midheaven."""

    rows: Tuple[HarmonicRow, ...]
    """The pairs meeting within the orb, closest first."""


# The readings the Kuja dosha is computed under, each the verse's own when
# absent (`03-design/matching.md`): `houses`, *Manasagari*'s five,
# `"MANASAGARI"`, or `"WITH_SECOND"` (C285); and `from`, `"LAGNA"` or
# `"LAGNA_MOON_VENUS"` (C286); and `lifts`, the lifts that lift it, none
# when absent (C288, C755). Declared by call since `from` is a keyword:
# `everywhere: KujaRules = {"from": "LAGNA_MOON_VENUS"}`.
@dataclass(frozen=True)
class BhakootExceptions:
    """The five exceptions of VI.32–33 that lift a bad Bhakoot, each a
    clause that holds or not."""

    one_lord: bool
    """One lord rules both signs."""

    lords_friends: bool
    """The sign lords are each other's friends."""

    navamsha_lords_friends: bool
    """The navamsha lords are one or each other's friends."""

    tara_pure: bool
    """The tara is pure both ways."""

    vashya: bool
    """One sign is vashya to the other."""


@dataclass(frozen=True)
class VarnaKoota:
    """The varnas of the two Moon signs (VI.22)."""

    bride: Varna
    groom: Varna
    koota: Koota = Koota.VARNA


@dataclass(frozen=True)
class VashyaKoota:
    """How the two Moon signs stand in Vashya (VI.23, C260)."""

    relation: VashyaRelation
    koota: Koota = Koota.VASHYA


@dataclass(frozen=True)
class TaraKoota:
    """The taras each way, 1 to 9 (VI.24); the 3rd, 5th and 7th are bad."""

    bride_to_groom: int
    """Counted from the bride's nakshatra to the groom's."""

    groom_to_bride: int
    """Counted from the groom's nakshatra to the bride's."""

    koota: Koota = Koota.TARA


@dataclass(frozen=True)
class YoniKoota:
    """The two yonis and how they stand (VI.25–26, C261)."""

    bride: Yoni
    groom: Yoni
    relation: YoniRelation
    koota: Koota = Koota.YONI


@dataclass(frozen=True)
class MaitriKoota:
    """The two Moon signs' lords and how they stand by the natural
    friendships (VI.27–28)."""

    bride: Graha
    groom: Graha
    relation: MaitriRelation
    lifted: bool
    """Whether a good Bhakoot lifts the lords' enmity (VI.33); false with no
    enmity."""

    koota: Koota = Koota.GRAHA_MAITRI


@dataclass(frozen=True)
class GanaKoota:
    """The two ganas (VI.29–30)."""

    bride: Gana
    groom: Gana
    dosha: bool
    """Whether a Rakshasa stands beside another gana."""

    lifted: bool
    """Whether the dosha is lifted: the sign lords or the navamsha lords
    befriended (VI.33), or one sign or one star between the two (VI.36);
    false with no dosha."""

    koota: Koota = Koota.GANA


@dataclass(frozen=True)
class BhakootKoota:
    """How far the groom's Moon sign stands from the bride's (VI.31–33)."""

    apart: int
    """The groom's sign counted from the bride's, 1 to 12."""

    dosha: Optional[BhakootDosha]
    """The bad Bhakoot the signs stand at, or `None`."""

    exceptions: BhakootExceptions
    lifted: bool
    """Whether the exceptions lift the dosha under the rules; false with no
    dosha."""

    koota: Koota = Koota.BHAKOOT


@dataclass(frozen=True)
class NadiKoota:
    """The two nadis (VI.34)."""

    bride: Nadi
    groom: Nadi
    dosha: bool
    """Whether the shared nadi is a dosha under the rules."""

    lifted: bool
    """Whether the dosha is lifted by one sign with two stars, one star
    across two signs or one star in two padas (VI.36); false with no
    dosha."""

    koota: Koota = Koota.NADI


KootaReading = Union[
    VarnaKoota,
    VashyaKoota,
    TaraKoota,
    YoniKoota,
    MaitriKoota,
    GanaKoota,
    BhakootKoota,
    NadiKoota,
]
"""What a koota read, one class a koota, each carrying its `koota`."""


@dataclass(frozen=True)
class KootaRow:
    """One koota's points and what it read."""

    points: float
    """Its points, a multiple of a half."""

    max_points: float
    """The most it gives, 1 for Varna to 8 for Nadi."""

    reading: KootaReading


@dataclass(frozen=True)
class AshtaKoota:
    """The Ashta Koota of a bride and a groom (*Muhurta Chintamani*
    VI.21–34). Never a verdict: the doshas and their exceptions are
    clauses."""

    kootas: Tuple[KootaRow, ...]
    """The eight, in the verse's order."""

    total: float
    """Their points, out of 36."""


@dataclass(frozen=True)
class DhinamPorutham:
    """Dhinam: the count and the rule of *Kalaprakasika* XIII that decided
    it (pp. 69–72)."""

    count: int
    """The groom's nakshatra counted from the bride's, 1 to 27."""

    rule: DhinamRule
    koota: Koota = Koota.TARA


@dataclass(frozen=True)
class GanamPorutham:
    """Ganam: the two ganas (p. 72)."""

    bride: Gana
    groom: Gana
    diminished: bool
    """A Rakshasa beside another gana, the bride's star beyond the 14th
    from the groom's: the evil "diminishes", the disagreement stands
    (C279)."""

    koota: Koota = Koota.GANA


@dataclass(frozen=True)
class MahendraPorutham:
    """Mahendra: the count, which agrees at the 4th, 7th and every third to
    the 25th (p. 72)."""

    count: int
    koota: Koota = Koota.MAHENDRA


@dataclass(frozen=True)
class DeerghaPorutham:
    """Sthree-Dheergham: the count, which agrees beyond the 13th (p. 72,
    C272)."""

    count: int
    koota: Koota = Koota.STREE_DEERGHA


@dataclass(frozen=True)
class YoniPorutham:
    """Yoni on the chapter's own table, Uttarashadha the cow (p. 73,
    C278)."""

    bride: Yoni
    groom: Yoni
    hostile: bool
    """Whether they are among the chapter's eight enmities."""

    koota: Koota = Koota.YONI


@dataclass(frozen=True)
class RasiPorutham:
    """Rasi: how far the groom's Moon sign stands from the bride's (pp.
    73–74)."""

    apart: int
    """The groom's sign counted from the bride's, 1 to 12."""

    koota: Koota = Koota.BHAKOOT


@dataclass(frozen=True)
class RasyadhipathiPorutham:
    """Rasyadhipathi: the two Moon signs' lords on the chapter's own
    friendships (pp. 74–75)."""

    bride: Graha
    groom: Graha
    bride_calls_friend: bool
    """Whether the bride's lord calls the groom's a friend; a lord is its
    own."""

    groom_calls_friend: bool
    koota: Koota = Koota.GRAHA_MAITRI


@dataclass(frozen=True)
class VasyamPorutham:
    """Vasyam on p. 75's table, never a sign to itself (C274)."""

    bride_to_groom: bool
    """Whether the bride's sign is concordant to the groom's."""

    groom_to_bride: bool
    koota: Koota = Koota.VASHYA


@dataclass(frozen=True)
class RajjuPorutham:
    """Rajju: the two divisions (p. 75, C275)."""

    bride: Rajju
    groom: Rajju
    koota: Koota = Koota.RAJJU


@dataclass(frozen=True)
class VedhaiPorutham:
    """Vedhai: whether the two nakshatras pierce each other (p. 76,
    C276)."""

    pierced: bool
    koota: Koota = Koota.VEDHA


PoruthamReading = Union[
    DhinamPorutham,
    GanamPorutham,
    MahendraPorutham,
    DeerghaPorutham,
    YoniPorutham,
    RasiPorutham,
    RasyadhipathiPorutham,
    VasyamPorutham,
    RajjuPorutham,
    VedhaiPorutham,
]
"""What one of the ten considerations read, one class each, each carrying
its catalogue `koota` (C282)."""


@dataclass(frozen=True)
class PoruthamRow:
    """One consideration: whether it agrees, and what it read."""

    agrees: bool
    """Whether it agrees, a lift included."""

    lifted: bool
    """Whether it agrees only by the p. 76 exception."""

    reading: PoruthamReading


@dataclass(frozen=True)
class KujaReading:
    """Mars's house from one reference."""

    reference: Literal["LAGNA", "MOON", "VENUS"]
    """The place the house is counted from, the answer's `from`."""

    house: int
    """Mars's house from it by sign, 1 to 12 (C287)."""

    in_houses: bool
    """Whether the house is one of the rules' houses; it makes the dosha
    only from a reference the rules count."""


@dataclass(frozen=True)
class KujaLifts:
    """The lifts of the Kuja dosha that hold on one side, each a clause
    (C288, C755): BPHS ch. 80 v. 47's benefic aspect or conjunction and
    vv. 48–49's dosha in both charts, then the five the almanacs printed
    in Nepal give, from the lagna."""

    benefic: bool
    """A benefic aspects Mars or stands with it."""
    mutual: bool
    """The other chart carries the dosha too."""
    saturn: bool
    """Saturn in the 1st, 4th, 7th, 9th or 12th."""
    moon_venus_second: bool
    """The Moon and Venus both in the 2nd."""
    jupiter_aspect: bool
    """Jupiter aspects Mars."""
    rahu_kendra: bool
    """Rahu in a kendra."""
    with_rahu: bool
    """Mars with Rahu."""

    @staticmethod
    def of_bits(bits: int) -> Optional["KujaLifts"]:
        """A side's lifts from the boundary's bit set, or `None` where bit
        7 says none were read."""
        if bits & 0x80 == 0:
            return None
        return KujaLifts(*(bits >> n & 1 == 1 for n in range(7)))


@dataclass(frozen=True)
class KujaSide:
    """One native's Kuja dosha."""

    readings: Tuple[KujaReading, ...]
    """Mars's house from the lagna, the Moon and Venus, whatever the rules
    count."""

    dosha: bool
    """Whether Mars stands in one of the rules' houses from a reference the
    rules count."""

    held: Optional[KujaLifts]
    """Every lift that holds, whatever the rules count; `None` where the
    chart gave no sky to read them in."""

    lifted: bool
    """Whether the side carries the dosha and a lift the rules count holds."""


@dataclass(frozen=True)
class Kuja:
    """The Kuja dosha of a bride and a groom (*Manasagari*, jāyābhāva
    v. 4), as clauses, with each side's lifts (C288, C755)."""

    bride: KujaSide
    groom: KujaSide
    both: bool
    """Whether both carry it, the fact the popular cancellation reads."""


@dataclass(frozen=True)
class MarriageDosha:
    """One marriage dosha a match carries (C289). No severity is given,
    since no text grades one (C290)."""

    system: DoshaSystem
    """The reading it comes from."""

    koota: Optional[Koota]
    """The koota or consideration it is; `None` for the Kuja dosha, which
    is no koota."""

    side: Optional[MatchRole]
    """The side carrying it, for the Kuja dosha; `None` for the rest."""

    lifted: bool
    """Whether an exception the source names lifts it."""


@dataclass(frozen=True)
class PoruthamException:
    """The p. 76 exception's clauses, any one of which lifts Ganam, Rasi,
    Rajju and Vedhai (C277)."""

    one_lord: bool
    lords_friendly: bool
    opposite: bool


@dataclass(frozen=True)
class Porutham:
    """The ten considerations of a bride and a groom (*Kalaprakasika*
    XIII). Never a verdict: "at least five" is the reader's to apply."""

    considerations: Tuple[PoruthamRow, ...]
    """The ten, in the chapter's order."""

    agreeing: int
    """How many agree."""

    chief_agreeing: int
    """How many of the chief five agree: Dhinam, Ganam, Yoni, Rasi and
    Rajju."""

    exception: PoruthamException


@dataclass(frozen=True)
class NameSyllable:
    """A name's first syllable in the śatapada cakra (*Svarodaya* vv. 3–8)."""

    cell: int
    """Its place among the cakra's 112 cells, 0 for a, Krittika's first."""

    nakshatra: Optional[Nakshatra]
    """Its star, or `None` for Abhijit, which is none of the 27;
    `NameRules.abhijit` decides the star it is matched as."""

    quarter: int
    """Which of the star's four syllables it is, 1 to 4: the pada, for
    one of the 27."""

    varga: NameVarga
    """The letter group the name begins in, as written (VI.35)."""


InitialBy = Literal["CELL", "PAIRED", "SUBSTITUTE"]
"""How an initial reaches a pada's cell: its own letter, a paired letter
(C294), or the patro's substitute for a nasal no name begins with (C770)."""

ClauseSource = Literal["PARASKARA", "ASHVALAYANA", "APASTAMBA_HIRANYAKESHIN"]
"""Whose text a clause of a name in daily use is reported from (C774)."""


@dataclass(frozen=True)
class NameInitial:
    """A letter a name may begin with to take a pada's syllable."""

    devanagari: str
    iast: str
    by: InitialBy
    """How it reaches the cell."""


@dataclass(frozen=True)
class PadaSyllable:
    """One cell of the cakra as a name may begin with it (C297, C770,
    C771)."""

    cell: int
    """Its place among the cakra's 112 cells, 0 for a, Krittika's first."""

    nakshatra: Optional[Nakshatra]
    """Its star, or `None` for Abhijit's row."""

    pada: Optional[int]
    """Its pada, 1 to 4, or `None` for Abhijit's, which is no pada (C298)."""

    rashi: Rashi
    """The sign it stands in; Makara for Abhijit's (C771)."""

    devanagari: str
    """The print's spelling (C299)."""

    iast: str
    varga: NameVarga
    initials: Tuple[NameInitial, ...]
    """Every letter that reaches the cell, its own first."""

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "PadaSyllable":
        return PadaSyllable(
            cell=raw["cell"],
            nakshatra=None if raw["nakshatra"] is None else _member(Nakshatra, raw["nakshatra"]),
            pada=raw["pada"],
            rashi=_member(Rashi, raw["rashi"]),
            devanagari=raw["devanagari"],
            iast=raw["iast"],
            varga=_member(NameVarga, raw["varga"]),
            initials=tuple(NameInitial(one["devanagari"], one["iast"], one["by"]) for one in raw["initials"]),
        )


def _name_syllable(raw: Mapping[str, Any]) -> NameSyllable:
    return NameSyllable(
        cell=raw["cell"],
        nakshatra=None if raw["nakshatra"] is None else _member(Nakshatra, raw["nakshatra"]),
        quarter=raw["quarter"],
        varga=_member(NameVarga, raw["varga"]),
    )


@dataclass(frozen=True)
class NameClauseRow:
    """One clause of a name in daily use, as one sutra gives it (C774)."""

    clause: NameClause
    holds: bool
    """Whether the name meets it."""

    source: ClauseSource


@dataclass(frozen=True)
class NameClauses:
    """A name's syllables and the clauses of a name in daily use (C774)."""

    syllables: int
    """Its syllables, counted by their vowels."""

    counted: FinalA
    """How the final inherent a was counted."""

    rows: Tuple[NameClauseRow, ...]

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "NameClauses":
        return NameClauses(
            syllables=raw["syllables"],
            counted=raw["counted"],
            rows=tuple(NameClauseRow(row["clause"], row["holds"], row["source"]) for row in raw["rows"]),
        )


@dataclass(frozen=True)
class SpelledName:
    """One cell a name's spelling reaches."""

    spelled: str
    """The Devanagari it was read as."""

    syllable: NameSyllable
    rashi: Rashi
    """The sign that syllable's pada stands in."""

    clauses: NameClauses

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "SpelledName":
        return SpelledName(
            spelled=raw["spelled"],
            syllable=_name_syllable(raw["syllable"]),
            rashi=_member(Rashi, raw["rashi"]),
            clauses=NameClauses._of(raw["clauses"]),
        )


@dataclass(frozen=True)
class NameReading:
    """A name read: one entry per first syllable its spelling reaches."""

    readings: Tuple[SpelledName, ...]
    ambiguous: bool
    """Whether there is more than one."""


@dataclass(frozen=True)
class NameRefusal:
    """Why a name of a batch, or of a book, was refused: the SDK's error
    as a record."""

    status: str
    detail: Optional[str]
    message: str
    field: Optional[str]
    """The field it names: `naming.names[2]`, `book.names[4].devanagari`."""

    hint: Optional[str]

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "NameRefusal":
        return NameRefusal(raw["status"], raw["detail"], raw["message"], raw["field"], raw["hint"])


@dataclass(frozen=True)
class NameRead:
    """One name of a batch read: its reading, or its refusal."""

    reading: Optional[NameReading]
    refused: Optional[NameRefusal]


@dataclass(frozen=True)
class NameCheck:
    """A name read against a birth's pada: facts, not a score (C334,
    C770)."""

    read: NameSyllable
    prescribed: PadaSyllable
    """The birth pada's syllable, with every initial that reaches it."""

    same_star: bool
    same_pada: bool
    by_substitute: bool
    """Whether it begins with the pada's substitute (C770)."""

    clauses: NameClauses


@dataclass(frozen=True)
class NameChecked:
    """One name of a batch checked: its check, or its refusal."""

    check: Optional[NameCheck]
    refused: Optional[NameRefusal]


@dataclass(frozen=True)
class Names:
    """The names a birth gives, of Dharmasindhu's four the SDK computes
    (C773)."""

    syllable: PadaSyllable
    """The pada's syllable: the default, the avakahada reading."""

    deity: Deity
    """The star's deity, whose name the Śāṅkhāyanas give."""


@dataclass(frozen=True)
class RefusedName:
    """A name a book holds that the cakra refused."""

    index: int
    error: NameRefusal


def _refused_names(raw: Sequence[Mapping[str, Any]]) -> Tuple[RefusedName, ...]:
    return tuple(RefusedName(one["index"], NameRefusal._of(one["error"])) for one in raw)


@dataclass(frozen=True)
class LoadedBook:
    """A book loaded into a context."""

    book: str
    """Its id, the SHA-256 of its canonical JSON, which a suggestion names
    it by."""

    names: int
    """How many names it holds."""

    refused: Tuple[RefusedName, ...]


@dataclass(frozen=True)
class Suggested:
    """A name a book suggests for a birth."""

    index: int
    """Its place in the book."""

    reading: SpelledName
    by: InitialBy
    same_pada: bool


@dataclass(frozen=True)
class Suggestions:
    """The names a book suggests for a birth."""

    book: str
    prescribed: PadaSyllable
    names: Tuple[Suggested, ...]
    """In cakra order, then the book's."""

    refused: Tuple[RefusedName, ...]
    """Every name the book holds that the cakra refused, listed, never
    dropped."""


@dataclass(frozen=True)
class Ghata:
    """What strikes a native of one Moon sign: Muhurta Chintamani's four
    rows of the ghata chakra (C758)."""

    chandra: Rashi
    """The sign the Moon strikes from (v. 27)."""

    tithi: TithiClass
    """The class of tithi that strikes (v. 28)."""

    vara: Vara
    """The weekday that strikes (v. 29)."""

    nakshatra: Nakshatra
    """The nakshatra that strikes (v. 30)."""


@dataclass(frozen=True)
class BirthSyllable:
    """The syllable a child is named by: the birth pada's own cell in the
    śatapada cakra (C297 to C299)."""

    cell: int
    """Its place among the cakra's 112 cells, 0 for a, Krittika's first."""

    devanagari: str
    """As *Muhurta Chintamani* p. 173 prints it, e.g. `चू`."""

    iast: str
    """Its IAST, e.g. `cū`."""

    varga: NameVarga
    """The letter group it begins in (VI.35)."""


@dataclass(frozen=True)
class Avakahada:
    """What a janma-patrika prints of the Moon: its star and pada, the
    syllable the child is named by, and the readings the Ashta Koota takes
    of the same Moon (C301). Vashya, paya, disha and tatwa are not here
    (C300).

    >>> # chart = ctx.chart.found(..., avakahada=True)
    >>> # name_by = chart.avakahada.syllable.devanagari
    """

    nakshatra: Nakshatra
    """The Moon's nakshatra."""

    pada: int
    """Its pada, 1 to 4."""

    rashi: Rashi
    """The Moon's sign."""

    nakshatra_lord: Graha
    """The nakshatra's lord, the Vimshottari dasha's."""

    rashi_lord: Graha
    """The sign's lord, the one Graha Maitri reads."""

    varna: Varna
    """The sign's varna, as Varna koota reads it (VI.22)."""

    yoni: Yoni
    """The nakshatra's yoni."""

    gana: Gana
    """The nakshatra's gana."""

    nadi: Nadi
    """The nakshatra's nadi."""

    syllable: BirthSyllable
    """The syllable the child is named by."""

    ghata: Ghata
    """The ghata chakra of the Moon's sign: what strikes the native (Muhurta Chintamani XI vv. 27–30, C758)."""

    paya_by_nakshatra: Paya
    """The birth paya by the Moon's nakshatra (Vishwavidyalaya Panchang, C1106)."""

    paya_by_house: Paya
    """The birth paya by the Moon's house counted from the lagna's sign (Sangraha Shiromani XIII v. 92, C1105, C1107)."""


@dataclass(frozen=True)
class RisingSign:
    """The sign rising at a chart's instant, and its span (C378)."""

    sign: Rashi
    """The sign."""

    rose: Optional[float]
    """When it began to rise, a UTC Julian day found to a second; `None`
    when it was already rising a day before, which only a place inside a
    polar circle sees."""

    sets: Optional[float]
    """When the next sign begins to rise, a UTC Julian day; `None`
    likewise."""


@dataclass(frozen=True)
class MomentEclipse:
    """The eclipse a chart's instant falls in, seen where the chart is
    cast: a lunar eclipse's umbral phase with the Moon up, or a solar
    eclipse with the Sun up. A classical astronomy's chart is `UNJUDGED`
    (C188)."""

    kind: BirthEclipse
    """Which, or `NONE`."""

    greatest: Optional[float]
    """Its greatest moment, a UT1 Julian day; `None` unless `LUNAR` or
    `SOLAR`."""


@dataclass(frozen=True)
class MoonStay:
    """The Moon's stay in the nakshatra it holds at a chart's instant, and
    the two counts a janma patrika prints of it in ghatis of twenty-four
    minutes (C756): the bhayat, how much had passed, and the bhabhoga, the
    whole stay, which can run past sixty ghatis."""

    entered: float
    """When the Moon entered the nakshatra, a UTC Julian day."""

    leaves: float
    """When it leaves it, a UTC Julian day."""

    bhayat: GhatiPala
    """The stay passed at the instant."""

    bhabhoga: GhatiPala
    """The whole stay."""


@dataclass(frozen=True)
class Moment:
    """What a chart's instant falls in: the sign rising and its span,
    which BPHS ch. 92 v. 4's lagna gandanta reads, the eclipse seen where
    the chart is cast, which Brihat Jataka ch. 6 v. 9 reads (C378), and
    the Moon's stay in its nakshatra.

    >>> # chart = ctx.chart.found(..., moment=True)
    >>> # chart.moment.rising.sign, chart.moment.eclipse.kind
    """

    rising: RisingSign
    """The sign rising and when it rose and sets."""

    eclipse: MomentEclipse
    """The eclipse the instant falls in."""

    nakshatra: Optional[MoonStay]
    """The Moon's stay in its nakshatra; `None` on a tropical chart, where
    a nakshatra means nothing."""


@dataclass(frozen=True)
class VargaKoota:
    """Two names' vargas and how they stand (*Muhurta Chintamani* VI.35,
    C295)."""

    bride: NameVarga
    groom: NameVarga
    relation: VargaRelation
    """One varga, enemies (each the 5th from the other), or neither."""


@dataclass(frozen=True)
class NaamMilan:
    """Two names matched star to star (naam milan)."""

    bride: NameSyllable
    groom: NameSyllable
    varga: VargaKoota
    ashta: AshtaKoota
    """The Ashta Koota of the two name stars, as a chart's `matching`
    reads two Moons."""

    porutham: Porutham
    """The ten considerations of the two name stars, as a chart's
    `porutham` reads two Moons."""


@dataclass(frozen=True)
class Reduction:
    """A number reduced: every sum, so "33, so 6" and "38, so 11" read
    back."""

    steps: Tuple[int, ...]
    """The sums in order: the number reduced, then each digit sum."""

    number: int
    """Where it stopped: one digit, or a master the rules keep."""

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "Reduction":
        return Reduction(steps=tuple(raw["steps"]), number=raw["number"])


@dataclass(frozen=True)
class NumerologyLetter:
    """One letter of a word and what the system's table makes it worth."""

    letter: str
    """The letter, upper case."""

    value: int


@dataclass(frozen=True)
class WordNumber:
    """One word of a name."""

    text: str
    """The word as written."""

    letters: Tuple[NumerologyLetter, ...]
    total: int
    """The letters added."""

    reduction: Reduction


@dataclass(frozen=True)
class NameNumber:
    """A name read under one system."""

    system: Literal["PYTHAGOREAN", "CHALDEAN"]
    words: Tuple[WordNumber, ...]
    """Every word, in order, so either reduction can be read back."""

    total: int
    """What the final reduction started from."""

    compound: Optional[int]
    """Cheiro's compound number, for the Chaldean system only."""

    reduction: Reduction

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "NameNumber":
        return NameNumber(
            system=raw["system"],
            words=tuple(
                WordNumber(
                    text=word["text"],
                    letters=tuple(NumerologyLetter(letter["letter"], letter["value"]) for letter in word["letters"]),
                    total=word["total"],
                    reduction=Reduction._of(word["reduction"]),
                )
                for word in raw["words"]
            ),
            total=raw["total"],
            compound=raw["compound"],
            reduction=Reduction._of(raw["reduction"]),
        )


@dataclass(frozen=True)
class BirthNumber:
    """Balliett's birth number."""

    month: Reduction
    day: Reduction
    year: Reduction
    sum: Optional[Reduction]
    """The parts that are not masters, added and reduced; `None` when every
    part is a master."""

    apart: Tuple[int, ...]
    """The parts that are masters, which stand apart from the sum
    (Balliett p. 90), in the order month, day, year."""


@dataclass(frozen=True)
class ChaldeanDate:
    """Cheiro's numbers of a date, which are "not added together" (p. 93)."""

    birth: Reduction
    """The day of the month, reduced."""

    year: Reduction
    """The year's digits reduced."""


@dataclass(frozen=True)
class BaselineNumerology:
    """The numbers only the baseline engine computes, with no public-domain
    source in hand."""

    soul: Reduction
    """The vowels A, E, I, O and U under Balliett's cycle."""

    personality: Reduction
    """The other letters."""

    chaldean_destiny: Reduction
    """The date's digit sum under Cheiro, which he forbids (p. 93)."""


@dataclass(frozen=True)
class AmountInWords:
    """An amount's parts, for an application that composes them its own way."""

    currency: str
    """The ISO 4217 code."""

    major: int
    """The major units."""

    minor: int
    """The minor units after them."""

    major_words: str
    """The major units in words."""

    major_unit: str
    """The major unit's word for that count."""

    minor_words: Optional[str]
    """The minor units in words; None for a currency with no minor unit."""

    minor_unit: Optional[str]
    """The minor unit's word for that count; None with `minor_words`."""

    rounded: bool
    """Whether a decimal lost digits to the rounding."""


@dataclass(frozen=True)
class CivilPart:
    """One part of a date or a time."""

    kind: str
    """What it is: `YEAR`, `MONTH`, `DAY`, `WEEKDAY`, `ERA`, `HOUR`, `MINUTE`,
    `SECOND`, `DAY_PERIOD` or `LITERAL`."""

    text: str
    """Its text."""


@dataclass(frozen=True)
class LexiconForm:
    """One form of a name: what it is, its text, and the locale that gave
    it."""

    form: str
    """`name`, `prose`, `short`, `iast`, any the locale adds, `also`,
    another name it goes by, or `romanised`, derived."""

    text: str
    """Its text."""

    locale: str
    """The locale that gave it: the one asked for, or a fallback."""

    everyday: bool
    """Whether its text is an everyday word or a person's name too,
    as `गुरु` is a teacher."""

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "LexiconForm":
        return LexiconForm(
            form=raw["form"],
            text=raw["text"],
            locale=raw["locale"],
            everyday=raw["everyday"],
        )


@dataclass(frozen=True)
class LexiconEntry:
    """A member and its forms."""

    key: str
    """The catalogue key, `kind.MEMBER`."""

    forms: Tuple[LexiconForm, ...]
    """Its forms, each text once a locale, the locale's own first."""


@dataclass(frozen=True)
class Lexicon:
    """A locale's names for every member asked for, as `intl.lexicon`
    gives them."""

    locale: str
    """The loaded locale the request's tag meant."""

    entries: Tuple[LexiconEntry, ...]
    """Every member a locale in the chain names, in the catalogue's
    order."""

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "Lexicon":
        return Lexicon(
            locale=raw["locale"],
            entries=tuple(
                LexiconEntry(key=entry["key"], forms=tuple(LexiconForm._of(form) for form in entry["forms"]))
                for entry in raw["entries"]
            ),
        )


@dataclass(frozen=True)
class LookupCandidate:
    """A member a span may name, with the forms the span met."""

    key: str
    """The catalogue key."""

    via: Tuple[LexiconForm, ...]
    """The forms whose fold the span's is."""


@dataclass(frozen=True)
class LookupMatch:
    """One span of a text that may name a member."""

    start: int
    """Where the span begins, counted in code points."""

    end: int
    """Where it ends, exclusive, in the same count."""

    text: str
    """The span's text."""

    candidates: Tuple[LookupCandidate, ...]
    """Every member it may name, in key order."""


@dataclass(frozen=True)
class Lookup:
    """The spans of a text that may name a member, as `intl.lookup` gives
    them."""

    matches: Tuple[LookupMatch, ...]
    """The spans, in the text's order."""

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "Lookup":
        return Lookup(
            matches=tuple(
                LookupMatch(
                    start=found["start"],
                    end=found["end"],
                    text=found["text"],
                    candidates=tuple(
                        LookupCandidate(
                            key=candidate["key"],
                            via=tuple(LexiconForm._of(form) for form in candidate["via"]),
                        )
                        for candidate in found["candidates"]
                    ),
                )
                for found in raw["matches"]
            )
        )


@dataclass(frozen=True)
class DateReading:
    """One way a date in a text may be read."""

    date: CalendarDay
    """The date in the calendar it is read in."""

    order: str
    """How its figures were ordered: `YMD`, `DMY` or `MDY`."""

    gregorian: Optional[CalendarDay]
    """The Gregorian day it is, on a Bikram Sambat reading."""


@dataclass(frozen=True)
class FoundDate:
    """One span of a text that names a date, with every reading of it."""

    start: int
    """Where the span begins, counted in code points."""

    end: int
    """Where it ends, exclusive, in the same count."""

    text: str
    """The span's text."""

    readings: Tuple[DateReading, ...]
    """Every reading, Bikram Sambat first: more than one is an
    ambiguity, not a guess."""


@dataclass(frozen=True)
class FoundDates:
    """The dates a text names, as `intl.dates` gives them."""

    dates: Tuple[FoundDate, ...]
    """The spans, in the text's order."""

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "FoundDates":
        return FoundDates(
            dates=tuple(
                FoundDate(
                    start=found["start"],
                    end=found["end"],
                    text=found["text"],
                    readings=tuple(
                        DateReading(date=reading["date"], order=reading["order"], gregorian=reading["gregorian"])
                        for reading in found["readings"]
                    ),
                )
                for found in raw["dates"]
            )
        )


@dataclass(frozen=True)
class CivilText:
    """A date or a time as text and parts, as `intl.time` and `intl.date`
    give it."""

    text: str
    """The whole."""

    parts: Tuple[CivilPart, ...]
    """The parts, in the locale's order; joined, they are `text`."""

    locale: str
    """The locale asked for."""

    resolved_from: str
    """The locale whose pattern answered."""

    is_fallback: bool
    """Whether a fallback locale answered."""

    is_draft: bool
    """Whether any of it is text no reviewer has signed off."""

    warnings: Tuple[str, ...]
    """Every problem met on the way."""

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "CivilText":
        return CivilText(
            text=raw["text"],
            parts=tuple(CivilPart(kind=part["kind"], text=part["text"]) for part in raw["parts"]),
            locale=raw["locale"],
            resolved_from=raw["resolvedFrom"],
            is_fallback=raw["isFallback"],
            is_draft=raw["isDraft"],
            warnings=tuple(raw["warnings"]),
        )


@dataclass(frozen=True)
class InWords:
    """A number or an amount in words and in figures, as `intl.in_words`
    gives it."""

    text: str
    """The whole, in words."""

    figure: str
    """The figures, grouped, in the digits asked for."""

    rules: str
    """Where the words came from: `cldr-<release>/<file>/<rule set>`, or
    `draft/<file>/<rule set>` (with `/iast` in a Latin-script locale) for
    the SDK's own unreviewed rules."""

    locale: str
    """The locale the words and units are in."""

    amount: Optional[AmountInWords]
    """An amount's parts; None for a number."""

    is_draft: bool
    """Whether any of the text is unreviewed: words from the SDK's drafted
    rules (Sanskrit), or a unit word from a namespace its locale marks
    draft."""

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "InWords":
        amount = raw["amount"]
        return InWords(
            text=raw["text"],
            figure=raw["figure"],
            rules=raw["rules"],
            locale=raw["locale"],
            amount=None
            if amount is None
            else AmountInWords(
                currency=amount["currency"],
                major=amount["major"],
                minor=amount["minor"],
                major_words=amount["majorWords"],
                major_unit=amount["majorUnit"],
                minor_words=amount["minorWords"],
                minor_unit=amount["minorUnit"],
                rounded=amount["rounded"],
            ),
            is_draft=raw["isDraft"],
        )


SpecialStar = Literal["JANMA", "KARMA", "SANGHATIKA", "SAMUDAYA", "VAINASHIKA", "MANASA"]
"""A star the navatara chakra names besides its tara, by its count from
the birth star: the 1st, 10th, 16th, 18th, 23rd and 25th (*Muhurta
Chintamani*, Nakshatra-prakarana v. 43)."""


@dataclass(frozen=True)
class NavataraRow:
    """A star of the navatara chakra (`03-design/navatara-chakra.md`)."""

    nakshatra: Nakshatra
    count: int
    """Its count from the birth star, 1 (the birth star itself) to 27."""

    tara: Tara
    """The count reduced by nine."""

    cycle: int
    """Which round of nine the count is in, 1 (janma) to 3 (trijanma)."""

    special: Optional[SpecialStar]
    """The special star the count names, or `None`."""

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "NavataraRow":
        return NavataraRow(
            nakshatra=_member(Nakshatra, raw["nakshatra"]),
            count=raw["count"],
            tara=raw["tara"],
            cycle=raw["cycle"],
            special=raw["special"],
        )


AayadiQuantity = Literal["AAYA", "VYAYA", "YONI", "NAKSHATRA", "VARA", "TITHI", "AMSHA", "DHANA", "RINA", "YOGA", "AYU"]
"""What an aayadi reckoning's remainder names (`03-design/aayadi.md`)."""

AayadiMeasure = Literal["SUM", "LENGTH", "BREADTH", "PERIMETER", "AREA", "HOUSE_STAR"]
"""The measure a reckoning starts from: the sum of the sides, a side, the
perimeter, the area, or the house's nakshatra count (the vyaya of
*Samarangana* and *Muhurta Chintamani*)."""

AayadiClauseKey = Literal[
    "YONI_GOOD",
    "AAYA_EXCEEDS_VYAYA",
    "VARA_GOOD",
    "VYAYA_LESS_THAN_AAYA",
    "VYAYA_PRESENT",
    "TARA_NOT_AVOIDED",
    "GANA_SAME",
    "AAYA_ODD",
    "DHANA_EXCEEDS_RINA",
    "TITHI_NOT_RIKTA",
    "OWNER_STAR_DIFFERS",
]
"""A condition a vastu text judges a measure by."""

AayadiUnjudged = Literal[
    "OWNER_STARS", "NAKSHATRA_AGAINST_OWNER", "AMSHA", "HOUSE_NAME", "SIGNS", "LIFE", "KARANAS", "NEW_MOON", "YOGAS"
]
"""What a text asks of a measure that the reckoning is not given."""


@dataclass(frozen=True)
class AayadiReckoned:
    """One reckoning: a measure times a multiplier, divided by the size of
    a series, and the member its remainder names."""

    quantity: AayadiQuantity
    measure: AayadiMeasure
    value: int
    multiplier: int
    divisor: int
    quotient: int
    """The quotient: *Mayamata* IX v. 22 reads the nakshatra's as the
    building's age."""

    remainder: int
    count: int
    """The member's place, 1 to the divisor: a remainder of 0 counts as
    the last (crux C1192)."""

    yoni: Optional[VastuYoni]
    nakshatra: Optional[Nakshatra]
    vara: Optional[Vara]
    tithi: Optional[Tithi]
    yoga: Optional[Yoga]
    source: str

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "AayadiReckoned":
        def maybe(kind: Any, key: Optional[str]) -> Any:
            return None if key is None else _member(kind, key)

        return AayadiReckoned(
            quantity=raw["quantity"],
            measure=raw["measure"],
            value=raw["value"],
            multiplier=raw["multiplier"],
            divisor=raw["divisor"],
            quotient=raw["quotient"],
            remainder=raw["remainder"],
            count=raw["count"],
            yoni=maybe(VastuYoni, raw["yoni"]),
            nakshatra=maybe(Nakshatra, raw["nakshatra"]),
            vara=maybe(Vara, raw["vara"]),
            tithi=maybe(Tithi, raw["tithi"]),
            yoga=maybe(Yoga, raw["yoga"]),
            source=raw["source"],
        )


@dataclass(frozen=True)
class AayadiClause:
    """A clause a text judges, and whether it holds (the good reading)."""

    clause: AayadiClauseKey
    holds: bool
    source: str


@dataclass(frozen=True)
class Aayadi:
    """A measure read by one system (`03-design/aayadi.md`)."""

    system: "AayadiSystem"
    quantities: Tuple[AayadiReckoned, ...]
    vyaya: Optional[VyayaKind]
    """*Samarangana*'s vyaya by its size beside the aaya, for that system
    alone."""

    tara: Optional[Tara]
    """The tara from the owner's star to the house's, where read."""

    clauses: Tuple[AayadiClause, ...]
    unjudged: Tuple[AayadiUnjudged, ...]

    def get(self, quantity: AayadiQuantity) -> Optional[AayadiReckoned]:
        """The reckoning of a quantity, if the system names it."""
        return next((reckoned for reckoned in self.quantities if reckoned.quantity == quantity), None)

    def holds(self, clause: AayadiClauseKey) -> Optional[bool]:
        """Whether a clause holds, if the system judged it."""
        return next((judged.holds for judged in self.clauses if judged.clause == clause), None)

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "Aayadi":
        return Aayadi(
            system=raw["system"],
            quantities=tuple(AayadiReckoned._of(reckoned) for reckoned in raw["quantities"]),
            vyaya=None if raw["vyaya"] is None else _member(VyayaKind, raw["vyaya"]),
            tara=raw["tara"],
            clauses=tuple(
                AayadiClause(clause=judged["clause"], holds=judged["holds"], source=judged["source"])
                for judged in raw["clauses"]
            ),
            unjudged=tuple(raw["unjudged"]),
        )


@dataclass(frozen=True)
class NumerologyProfile:
    """Everything numerology says of a name and a birth date."""

    pythagorean_name: NameNumber
    pythagorean_birth: BirthNumber
    chaldean_name: NameNumber
    chaldean_birth: ChaldeanDate
    baseline: Optional[BaselineNumerology]
    """The baseline engine's own numbers, present only under every
    baseline reading, so they are never mistaken for the texts'."""

    @staticmethod
    def _of(raw: Mapping[str, Any]) -> "NumerologyProfile":
        birth = raw["pythagoreanBirth"]
        chaldean = raw["chaldeanBirth"]
        own = raw["baseline"]
        return NumerologyProfile(
            pythagorean_name=NameNumber._of(raw["pythagoreanName"]),
            pythagorean_birth=BirthNumber(
                month=Reduction._of(birth["month"]),
                day=Reduction._of(birth["day"]),
                year=Reduction._of(birth["year"]),
                sum=None if birth["sum"] is None else Reduction._of(birth["sum"]),
                apart=tuple(birth["apart"]),
            ),
            chaldean_name=NameNumber._of(raw["chaldeanName"]),
            chaldean_birth=ChaldeanDate(birth=Reduction._of(chaldean["birth"]), year=Reduction._of(chaldean["year"])),
            baseline=None
            if own is None
            else BaselineNumerology(
                soul=Reduction._of(own["soul"]),
                personality=Reduction._of(own["personality"]),
                chaldean_destiny=Reduction._of(own["chaldeanDestiny"]),
            ),
        )


@dataclass(frozen=True)
class WesternHouses:
    """A chart's Western houses (`03-design/western-houses.md`), in the
    chart's own zodiac."""

    system: HouseSystem
    """The division the cusps are of: the one asked, or the one a polar
    policy fell back to."""

    cusps_deg: Tuple[float, ...]
    """The twelve cusps, first to twelfth, degrees."""

    ascendant_deg: float
    reach_deg: float
    """The degree that rose one sidereal hour before the birth (C250)."""

    planets: Tuple[WesternHousePlacement, ...]


@dataclass(frozen=True)
class MidpointRow:
    """A planet equally distant from two others (Leo, *How to Judge a
    Nativity*, pp. 47–48), within the orb of the axis through their
    midpoint: the pair in catalogue order, and the planet between."""

    first: Graha
    second: Graha
    middle: Graha
    far: bool
    """Whether it stands opposite the midpoint of the pair's shorter arc,
    on the longer arc's midpoint (C246)."""

    distance_deg: float
    """How far it stands from each of the two, the mean of the two arcs,
    degrees."""

    from_axis_deg: float
    """How far it stands from the nearer point of the axis, degrees."""

    orb_deg: float
    """The orb the request allowed, degrees."""


@dataclass(frozen=True)
class SynastryMidpointRow(MidpointRow):
    """An equal distance across a synastry
    (`03-design/western-midpoints.md`, decision 9): a planet of one chart
    on the axis through two of the other's. `partners_pair` is true when
    the pair is the partner's and `middle` the chart's planet."""

    partners_pair: bool


@dataclass(frozen=True)
class Declined:
    """A planet's distance from the equator."""

    graha: Graha
    declination_deg: float
    """Degrees north of the equator."""


@dataclass(frozen=True)
class Declinations:
    """A chart's distances from the equator, degrees north
    (`03-design/western-declinations.md`)."""

    obliquity_deg: float
    """The true obliquity at the chart's instant, which turned every one."""

    grahas: Tuple[Declined, ...]
    """The planets, in the catalogue's order."""

    lagna_deg: float
    """The lagna's: the Sun's at that degree (Leo, p. 141)."""

    midheaven_deg: float
    """The midheaven's, read the same way."""

    def graha(self, graha: Graha) -> Optional[float]:
        """One planet's declination, when the chart placed it."""
        return next((one.declination_deg for one in self.grahas if one.graha == graha), None)


@dataclass(frozen=True)
class ParallelRow:
    """One pair of planets the same distance from the equator within the
    orb, the pair in catalogue order."""

    first: Graha
    second: Graha
    contrary: bool
    """Whether the two stand on opposite sides of the equator (C243)."""

    apart_deg: float
    """How far apart their distances from the equator are, degrees."""

    orb_deg: float
    """The orb the request allowed, degrees."""


class SynastryPartner(TypedDict, total=False):
    """The partner every chart is read against: a birth's instant, its
    observer, and its clock, an offset or a zone, UTC when left out.

    >>> mary: SynastryPartner = {"instant": 2403113.4993, "observer": Observer(
    ...     latitude_deg=Latitude(51.5058), longitude_deg=Longitude(-0.1878), altitude_m=Altitude(0))}
    """

    instant: Required[float]
    observer: Required[Observer]
    utc_offset_seconds: int
    zone: ZoneSpec
    """The zone the birth is read on, at its offset then; or
    `utc_offset_seconds`, never both."""


class SynastryRequest(WesternAspectRequest, total=False):
    """A synastry: every chart read against one partner's birth
    (`03-design/western-synastry.md`). `aspects` and `orbs` ask what
    `WesternAspectRequest` does; `lagna`, true by default, keeps each
    chart's lagna beside its planets (it stands as a planet in Leo's orbs,
    C242, and Lilly's moieties need it left out); `zodiac` is `"TROPICAL"`,
    the default, or `"CHARTS"`, each chart's own (C241); `parallels` asks
    for the parallels across the two charts too
    (`Chart.synastry_parallels`, `03-design/western-declinations.md`), the
    lagna joining as `lagna` says; `antiscia` for the antiscia across them
    (`Chart.synastry_antiscia`, `03-design/western-antiscia.md`), Lilly's
    moieties when `{}` (C244); `midpoints`, the equal distances across
    them (`Chart.synastry_midpoints`, `03-design/western-midpoints.md`),
    0.5° when `{}`; `composite`, the composite of the two
    charts (`Chart.synastry_composite`, C247); and `davison`, each chart's
    Davison birth with the partner (`Chart.synastry_davison`, C248), both
    false when left out (`03-design/western-composites.md`).

    >>> asked: SynastryRequest = {"partner": mary, "aspects": [WesternAspect.TRINE], "lagna": False}
    >>> level: SynastryRequest = {"partner": mary, "parallels": {}}
    >>> mirrored: SynastryRequest = {"partner": mary, "antiscia": {"orbs": {"model": "LEO"}}}
    >>> one_chart: SynastryRequest = {"partner": mary, "composite": True, "davison": True}
    """

    partner: Required[SynastryPartner]
    lagna: bool
    zodiac: Literal["TROPICAL", "CHARTS"]
    parallels: ParallelRequest
    antiscia: AntisciaRequest
    midpoints: MidpointRequest
    composite: bool
    davison: bool


@dataclass(frozen=True)
class CompositePlanet:
    """A planet of a composite chart: the near midpoint of its two places,
    degrees in the synastry's zodiac, moving at the mean of its two
    speeds, degrees a day, negative when retrograde."""

    graha: Graha
    longitude_deg: float
    speed_deg_per_day: float


@dataclass(frozen=True)
class Composite:
    """The composite of a chart and a synastry's partner
    (`03-design/western-composites.md`, C247): its planets in the chart's
    order, the midheaven at the near midpoint of the two, and the lagna at
    the near midpoint of the two lagnas, turned by 180° when that stood
    before the midheaven, as `lagna_turned` says."""

    planets: Tuple[CompositePlanet, ...]
    lagna_deg: float
    midheaven_deg: float
    lagna_turned: bool
    cusps_deg: Optional[Tuple[float, ...]]
    """The twelve composite cusps, each the near midpoint of the two
    charts' same cusp, turned when more than 90° from where the midheaven
    puts it (C247); `None` when either chart's cusps could not be
    read, as at a polar place."""


@dataclass(frozen=True)
class DavisonBirth:
    """The Davison birth of a chart and a synastry's partner (C248): the
    mean instant, the mean place, its longitude the shorter way round, and
    the mean of the two clocks, which names only the civil day. Its fields
    are the ones `found` takes, so it founds a chart as a birth does:

    >>> between = ctx.chart.found(  # doctest: +SKIP
    ...     instant=davison.instant, place=davison.place, utc_offset_seconds=davison.utc_offset_seconds)
    """

    instant: float
    place: Observer
    utc_offset_seconds: int


@dataclass(frozen=True)
class SynastryRow:
    """One point of a chart and one of the partner's within an aspect's orb
    (`03-design/western-synastry.md`): `first` is the chart's, `second`
    the partner's."""

    first: NatalPoint
    second: NatalPoint
    aspect: WesternAspect
    apart_deg: float
    """The shorter arc between them, degrees 0 to 180."""

    from_exact_deg: float
    """How far that arc is from the aspect's exact angle, degrees."""

    orb_deg: float
    """The orb the model allowed the pair at this aspect, degrees."""


@dataclass(frozen=True)
class SynastryParallelRow:
    """One point of a chart and one of the partner's the same distance from
    the equator within the orb (`03-design/western-declinations.md`):
    `first` is the chart's, `second` the partner's."""

    first: NatalPoint
    second: NatalPoint
    contrary: bool
    """Whether the two stand on opposite sides of the equator (C243)."""

    apart_deg: float
    """How far apart their distances from the equator are, degrees."""

    orb_deg: float
    """The orb the request allowed, degrees."""


MuhurtaActivity = Literal[
    "RAMAN_MARRIAGE",
    "BASELINE_MARRIAGE",
    "RAMAN_NAMAKARANA",
    "RAMAN_ANNAPRASANA",
    "RAMAN_UPANAYANA",
    "RAMAN_GRIHA_PRAVESHA",
    "RAMAN_KARNAVEDHA",
    "RAMAN_CHUDAKARANA",
    "RAMAN_VIDYARAMBHA",
    "RAMAN_YATRA",
    "RAMAN_TRADE_PURCHASE",
    "RAMAN_SELLING",
    "RAMAN_NEW_CLOTHES",
    "RAMAN_VEHICLE",
    "CHINTAMANI_GRIHARAMBHA",
    "CHINTAMANI_BHUMI_PUJA",
    "CHINTAMANI_VASTU_SHANTI",
    "CHINTAMANI_VIPANI",
    "CHINTAMANI_VIVAHA",
    "CHINTAMANI_UPANAYANA",
]
"""A set of rules the SDK ships, which a muhurta request names as `rules`."""


@dataclass(frozen=True)
class MuhurtaPada:
    """A nakshatra's quarter."""

    nakshatra: Nakshatra
    pada: int
    """1 to 4."""


@dataclass(frozen=True)
class TaraReading:
    """The birth star's count to the day's, and the tara it gives: one of
    `JANMA`, `SAMPAT`, `VIPAT`, `KSHEMA`, `PRATYAK`, `SADHANA`, `NAIDHANA`,
    `MITRA` and `PARAMA_MITRA`."""

    count: int
    tara: str
    cycle: int


@dataclass(frozen=True)
class MuhurtaClauseKind:
    """One named condition from a source, without when it held. Each kind is
    a subclass named for its tag (`CLAUSE`), holding that kind's fields; a
    `match` on the subclass reads it, and one handed back in a request's
    `bars` bars exactly that clause. A `grade` is `BEST`, `MIDDLING` or
    `REJECTED`."""

    CLAUSE: ClassVar[str] = ""


@dataclass(frozen=True)
class TithiClause(MuhurtaClauseKind):
    """The day's tithi, as the rules grade it."""

    CLAUSE: ClassVar[str] = "TITHI"
    tithi: Tithi
    grade: str


@dataclass(frozen=True)
class NakshatraClause(MuhurtaClauseKind):
    """The Moon's nakshatra, as the rules grade it."""

    CLAUSE: ClassVar[str] = "NAKSHATRA"
    nakshatra: Nakshatra
    grade: str


@dataclass(frozen=True)
class YogaClause(MuhurtaClauseKind):
    """The nitya yoga, as the rules grade it."""

    CLAUSE: ClassVar[str] = "YOGA"
    yoga: Yoga
    grade: str


@dataclass(frozen=True)
class KaranaClause(MuhurtaClauseKind):
    """The karana, as the rules grade it."""

    CLAUSE: ClassVar[str] = "KARANA"
    karana: Karana
    grade: str


@dataclass(frozen=True)
class VaraClause(MuhurtaClauseKind):
    """The weekday, as the rules grade it."""

    CLAUSE: ClassVar[str] = "VARA"
    vara: Vara
    grade: str


@dataclass(frozen=True)
class MonthClause(MuhurtaClauseKind):
    """The lunar month, as the rules grade it (C161)."""

    CLAUSE: ClassVar[str] = "MONTH"
    masa: Masa
    grade: str


@dataclass(frozen=True)
class SolarMonthClause(MuhurtaClauseKind):
    """The Sun's sign, as the rules grade it (C161)."""

    CLAUSE: ClassVar[str] = "SOLAR_MONTH"
    sign: Rashi
    grade: str


@dataclass(frozen=True)
class LagnaClause(MuhurtaClauseKind):
    """The rising sign, as the rules grade it."""

    CLAUSE: ClassVar[str] = "LAGNA"
    sign: Rashi
    grade: str


@dataclass(frozen=True)
class PadaClause(MuhurtaClauseKind):
    """A quarter of the Moon's star the rules reject."""

    CLAUSE: ClassVar[str] = "PADA"
    pada: MuhurtaPada


@dataclass(frozen=True)
class KaalaClause(MuhurtaClauseKind):
    """Rahu kaala, Yamaghanda or Gulika kaala."""

    CLAUSE: ClassVar[str] = "KAALA"
    kaala: Kaala


@dataclass(frozen=True)
class ChoghadiyaClause(MuhurtaClauseKind):
    """The choghadiya."""

    CLAUSE: ClassVar[str] = "CHOGHADIYA"
    choghadiya: Choghadiya


@dataclass(frozen=True)
class AbhijitClause(MuhurtaClauseKind):
    """Abhijit muhurta."""

    CLAUSE: ClassVar[str] = "ABHIJIT"


@dataclass(frozen=True)
class MuhurtaYogaClause(MuhurtaClauseKind):
    """A special yoga of vara, tithi and nakshatra (Raman ch. VI)."""

    CLAUSE: ClassVar[str] = "MUHURTA_YOGA"
    yoga: MuhurtaYoga


@dataclass(frozen=True)
class TarabalaClause(MuhurtaClauseKind):
    """The native's tarabala."""

    CLAUSE: ClassVar[str] = "TARABALA"
    reading: TaraReading


@dataclass(frozen=True)
class ChandrabalaClause(MuhurtaClauseKind):
    """The native's chandrabala: the Moon's house from the birth sign."""

    CLAUSE: ClassVar[str] = "CHANDRABALA"
    house: int
    holds: bool


@dataclass(frozen=True)
class KartariClause(MuhurtaClauseKind):
    """Malefics either side of the lagna."""

    CLAUSE: ClassVar[str] = "KARTARI"
    second: Tuple[Graha, ...]
    twelfth: Tuple[Graha, ...]


@dataclass(frozen=True)
class MoonInDusthanaClause(MuhurtaClauseKind):
    """The Moon in the 6th, 8th or 12th from the lagna."""

    CLAUSE: ClassVar[str] = "MOON_IN_DUSTHANA"
    house: int


@dataclass(frozen=True)
class MoonJoinedClause(MuhurtaClauseKind):
    """The Moon with another graha."""

    CLAUSE: ClassVar[str] = "MOON_JOINED"
    with_: Tuple[Graha, ...]
    """Who, which JSON writes as `with`."""


@dataclass(frozen=True)
class VenusInSixthClause(MuhurtaClauseKind):
    """Venus in the 6th (Bhrigu shatka)."""

    CLAUSE: ClassVar[str] = "VENUS_IN_SIXTH"


@dataclass(frozen=True)
class MarsInEighthClause(MuhurtaClauseKind):
    """Mars in the 8th (Kujashtama)."""

    CLAUSE: ClassVar[str] = "MARS_IN_EIGHTH"


@dataclass(frozen=True)
class AshtamaLagnaClause(MuhurtaClauseKind):
    """The lagna eighth from the native's birth lagna."""

    CLAUSE: ClassVar[str] = "ASHTAMA_LAGNA"


@dataclass(frozen=True)
class KunavamsaClause(MuhurtaClauseKind):
    """The lagna in a malefic's navamsa."""

    CLAUSE: ClassVar[str] = "KUNAVAMSA"
    navamsa: Rashi
    lord: Graha


@dataclass(frozen=True)
class PanchakaRemainderClause(MuhurtaClauseKind):
    """The panchaka the remainder by nine names (C159)."""

    CLAUSE: ClassVar[str] = "PANCHAKA_REMAINDER"
    panchaka: Panchaka


@dataclass(frozen=True)
class LagnaTyajyaClause(MuhurtaClauseKind):
    """The lagna in its rasi visha ghatika."""

    CLAUSE: ClassVar[str] = "LAGNA_TYAJYA"
    sign: Rashi


@dataclass(frozen=True)
class SeventhOccupiedClause(MuhurtaClauseKind):
    """A graha in the 7th."""

    CLAUSE: ClassVar[str] = "SEVENTH_OCCUPIED"
    by: Tuple[Graha, ...]


@dataclass(frozen=True)
class MaleficInLagnaClause(MuhurtaClauseKind):
    """A malefic in the lagna."""

    CLAUSE: ClassVar[str] = "MALEFIC_IN_LAGNA"
    grahas: Tuple[Graha, ...]


@dataclass(frozen=True)
class BeneficInLagnaClause(MuhurtaClauseKind):
    """Venus, Mercury or Jupiter in the lagna (neutralisation 6)."""

    CLAUSE: ClassVar[str] = "BENEFIC_IN_LAGNA"
    grahas: Tuple[Graha, ...]


@dataclass(frozen=True)
class ExaltedInLagnaClause(MuhurtaClauseKind):
    """An exalted graha in the lagna (neutralisation 10)."""

    CLAUSE: ClassVar[str] = "EXALTED_IN_LAGNA"
    grahas: Tuple[Graha, ...]


@dataclass(frozen=True)
class LuminaryInEleventhClause(MuhurtaClauseKind):
    """The Sun or the Moon in the 11th (neutralisation 8)."""

    CLAUSE: ClassVar[str] = "LUMINARY_IN_ELEVENTH"
    grahas: Tuple[Graha, ...]


@dataclass(frozen=True)
class KendraBeneficsClause(MuhurtaClauseKind):
    """Jupiter or Venus in a kendra with the Sun, Mars and Saturn in the
    3rd, 6th or 11th (neutralisation 11, C167)."""

    CLAUSE: ClassVar[str] = "KENDRA_BENEFICS"
    grahas: Tuple[Graha, ...]


@dataclass(frozen=True)
class UnwantedPlacementClause(MuhurtaClauseKind):
    """Grahas standing in a house the rite's rules want them out of, as
    their `unwanted` list names them: one clause a house."""

    CLAUSE: ClassVar[str] = "UNWANTED_PLACEMENT"
    house: int
    by: Tuple[Graha, ...]


@dataclass(frozen=True)
class VarjyamClause(MuhurtaClauseKind):
    """A nakshatra's varjyam, its four ghatis of poison, placed by
    `panchanga.varjyam` (C165)."""

    CLAUSE: ClassVar[str] = "VARJYAM"
    nakshatra: Nakshatra


@dataclass(frozen=True)
class GhataClause(MuhurtaClauseKind):
    """A ghata of the native's: the day's Moon sign, tithi, weekday or
    nakshatra that strikes one born under the native's Moon sign (Muhurta
    Chintamani XI vv. 27–30, C758)."""

    CLAUSE: ClassVar[str] = "GHATA"
    row: Literal["CHANDRA", "TITHI", "VARA", "NAKSHATRA"]


@dataclass(frozen=True)
class AshubhaYogaClause(MuhurtaClauseKind):
    """An inauspicious yoga of the day's vara with a tithi or nakshatra:
    dagdha, visha, hutashana or yamaghanta (Muhurta Chintamani,
    Shubhashubha-prakarana vv. 8-9, C760). Against the time; no shipped
    rite bars it."""

    CLAUSE: ClassVar[str] = "ASHUBHA_YOGA"
    yoga: AshubhaYoga


@dataclass(frozen=True)
class VrishaVastuClause(MuhurtaClauseKind):
    """The bull of the house (vrisha vastu chakra): the day's star counted
    from the Sun's over the twenty-eight with Abhijit (Muhurta Chintamani,
    Vastu-prakarana XII vv. 13-14). Best on counts 8 to 18, rejected on
    the rest."""

    CLAUSE: ClassVar[str] = "VRISHA_VASTU"
    count: int
    grade: str


@dataclass(frozen=True)
class PradoshaClause(MuhurtaClauseKind):
    """A day of pradosha (Muhurta Chintamani, Samskara-prakarana V v. 55):
    its 12th, 6th or 3rd gives way to the next tithi before half the
    night, a prahara and a half, or a prahara. Against the time, over the
    whole day."""

    CLAUSE: ClassVar[str] = "PRADOSHA"
    tithi: Tithi


MUHURTA_CLAUSES: Mapping[str, type] = MappingProxyType(
    {kind.CLAUSE: kind for kind in MuhurtaClauseKind.__subclasses__()}
)
"""Every clause kind by its tag, so a tag an answer or a caller names reads
as its class."""


@dataclass(frozen=True)
class MuhurtaClause:
    """A clause and the interval it held over."""

    kind: MuhurtaClauseKind
    at: Interval


@dataclass(frozen=True)
class MuhurtaFactor:
    """One of the baseline engine's weights: what it measured (a dimension
    such as `TARA_BALA`), by how much, and the graha it read, if one."""

    dimension: str
    weight: int
    graha: Optional[Graha]


@dataclass(frozen=True)
class MuhurtaScore:
    """The baseline engine's score for a window, under its ranking."""

    value: int
    factors: Tuple[MuhurtaFactor, ...]
    capped_at: Optional[int]
    """The cap a Mahadosha put on it, if one did."""


@dataclass(frozen=True)
class MuhurtaWindow:
    """A window judged: when, by which clauses, what barred it, and the
    baseline's score under that ranking."""

    at: Interval
    clauses: Tuple[MuhurtaClause, ...]
    barred_by: Tuple[Union[str, MuhurtaClauseKind], ...]
    """The bars that struck it — a clause's tag, which bars every clause of
    that kind, or one clause — empty when the rite may be held in it."""

    score: Optional[MuhurtaScore]
    """`None` under the texts' ranking."""


@dataclass(frozen=True)
class ClosedDay:
    """A day the season closed, and the blackouts that closed it."""

    date: CalendarDate
    by: Tuple[BlackoutKind, ...]


@dataclass(frozen=True)
class MuhurtaUnjudged:
    """Something the rules ask that the SDK does not judge yet, and why."""

    what: str
    why: str


@dataclass(frozen=True)
class MuhurtaReasonLine:
    """The "why this date" line: `sdk.intl.render(line.intent, line.params)`
    says it. Its slots are the qualifying `limbs`, their `count`, how many
    doshas were `avoided`, how many cautions remain (`despite`) and the
    `variant`."""

    intent: str
    params: Dict[str, Any]


@dataclass(frozen=True)
class MuhurtaReason:
    """One reason a window is good, or a caution against it."""

    intent: str
    """A message key of the voice pack, as
    `sdk.voice.muhurta.avoided.MARS_IN_EIGHTH`."""

    params: Dict[str, Any]
    """Its slots: the clause's members and a `variant`."""

    side: Literal["FOR", "DESPITE", "AVOIDED"]
    key: str
    """The clause's key, as `MARS_IN_EIGHTH`."""

    clause: Optional[int]
    """For `FOR` and `DESPITE`, the clause's index in the window's
    `clauses`; `None` for `AVOIDED`, which says an absence."""


@dataclass(frozen=True)
class MuhurtaReasons:
    """Why a window is good, in words (`03-design/muhurta-reasons.md`): a
    short line and the list, `FOR`, then `DESPITE`, then `AVOIDED`."""

    line: MuhurtaReasonLine
    reasons: Tuple[MuhurtaReason, ...]


@dataclass(frozen=True)
class MuhurtaAnswer:
    """A muhurta search's answer (`03-design/muhurta-at-the-boundary.md`
    §4): the windows judged, best first under the ranking, the days the
    season closed, and what computed it.

    >>> # almanac = ctx.almanac.of(..., muhurta={"rules": "RAMAN_MARRIAGE"})
    >>> # best = almanac.muhurta.windows[0]
    """

    windows: Tuple[MuhurtaWindow, ...]
    closed: Tuple[ClosedDay, ...]
    days_judged: int
    days_cut: int
    """How many of the days judged were cut into windows."""

    windows_blacked_out: int
    """How many windows fell in a blackout that did not cover their whole
    day, and were left out."""

    ranking: str
    """`TEXTS` or `BASELINE`."""

    unjudged: Tuple[MuhurtaUnjudged, ...]
    reasons: Tuple[MuhurtaReasons, ...]
    """Why each window is good, in its order, when the request set
    `reasons`; empty otherwise."""

    provenance: Provenance
    """What computed it and under what: the asta criterion and the zodiac's
    instant among the applied conventions, and the hash of the value."""


FestivalPack = Literal["DHARMASINDHU", "NEPAL", "NEPAL_PANCHANGA", "PITRI_PAKSHA", "GAUDIYA", "INDIA_CENTRAL", "JAIN", "MITHILA", "INDIA_MAHARASHTRA", "INDIA_WEST_BENGAL", "INDIA_KERALA", "INDIA_TAMIL_NADU", "INDIA_ASSAM", "INDIA_KARNATAKA"]
"""A pack of festival rules the SDK ships: *Dharmasindhu*'s; those as
Nepal's national panchanga keeps them (a rite of the daylight on the day
whose sunrise holds its tithi) with the days it counts from them
(`03-design/festival-rules.md` §9.4–9.5); or those with the further days
the panchanga prints, each rule fitted to the committee's editions and
citing its page (§10); India's central holidays, the Jain festivals,
Maharashtra's public holidays (`03-design/maharashtra-holidays.md`),
West Bengal's (`03-design/west-bengal-holidays.md`), Kerala's
(`03-design/kerala-holidays.md`), Tamil Nadu's
(`03-design/tamil-nadu-holidays.md`), Assam's
(`03-design/assam-holidays.md`), or Karnataka's
(`03-design/karnataka-holidays.md`)."""


@dataclass(frozen=True)
class FestivalExtent:
    """One of an observance's two days: its window for the rite, and the
    fraction of it the tithi held (0 to 1; an instant's is 0 or 1)."""

    day: CalendarDate
    window: Interval
    held: float


@dataclass(frozen=True)
class FestivalDecided:
    """What decided an observance's day: a guard, by its index in the
    rule's list, or the rule's `otherwise`; or, for a following rule, the
    rule it counts from and how many days."""

    by: Literal["GUARD", "OTHERWISE", "AFTER", "EKADASHI"]
    index: Optional[int]
    """The guard's index; `None` unless a guard decided."""

    rule: Optional[str] = None
    """The rule counted from; `None` unless `by` is `AFTER`."""

    days: Optional[int] = None
    """The days counted; `None` unless `by` is `AFTER`."""

    pierced: Optional[bool] = None
    """Whether the 10th pierces the 11th's day by the rule's vedha; `None`
    unless `by` is `EKADASHI`."""

    excess: Optional[Literal["ELEVENTH", "TWELFTH", "BOTH", "NEITHER"]] = None
    """Which of the 11th and the 12th stand in excess; `None` unless `by`
    is `EKADASHI`."""


@dataclass(frozen=True)
class FestivalObservance:
    """The day a rule falls on, and why."""

    rule: str
    """The rule's key."""

    day: CalendarDate
    tithi: Interval
    """The occurrence judged: the tithi's, or the nakshatra's for a rule
    kept on a nakshatra in a paksha."""

    month: Masa
    """Its amanta month, as an Ekadashi fast's is: which month's
    occurrence a rule kept every month decided."""

    adhika: bool
    """Whether that month is adhika."""

    case: str
    """How the tithi held the rite's time on its two days: `EARLIER_ONLY`,
    `LATER_ONLY`, `BOTH`, `NEITHER`, `EQUAL_PARTS` or `UNEQUAL_PARTS`."""

    extents: Tuple[FestivalExtent, FestivalExtent]
    """The earlier day's extent and the later's."""

    decided_by: FestivalDecided
    choice: str
    """The choice that decided, `EARLIER`, `LATER` or `BY_YUGMA`, which
    `day` resolves."""

    margin_seconds: float
    """How far the place can move: the seconds of time every instant the
    day was decided from (its sunrises and the windows the rule draws) may
    move, as another place moves them, before the day can change; 0 for
    two equal parts."""

    parana: Tuple["VrataParanaTime", ...] = ()
    """When the fast kept on the day is broken, under each of the rule's
    readings in order (`03-design/festival-rules.md` §8.7); empty when
    the rule has none."""

    published: Optional["Published"] = None
    """What a published entry did to the day; None when none touched it,
    so the day is the rule's (`03-design/published-overrides.md`)."""

    sait: Optional["FestivalSait"] = None
    """The rite's time on the day, elected by the rule's sait
    (`03-design/festival-sait.md`); None for a rule with none."""

    moonrise: Optional["FestivalMoonrise"] = None
    """The day's moonrise and its place, for a rule whose rite is at
    moonrise or whose fast is broken then (SR-60); None otherwise."""

    malamasa: Optional["Malamasa"] = None
    """The month rule that placed the day in a year with an adhika or a
    kshaya month (SR-93, `03-design/festival-malamasa.md`); None in an
    ordinary month."""

    begins_after_sunrise: bool = False
    """Whether the occurrence begins after the day's sunrise, so the tithi
    the sunrise holds changes to it during the day: the day a printed
    calendar marks with a `*` (SR-145); False for a day counted to one of
    its own or moved by a published entry."""


MalamasaClause = Literal["NIJA", "ADHIKA", "KSHAYA_FIRST", "KSHAYA_SECOND"]
"""Which month rule placed an observance (SR-93): kept in the nija month
of a doubled name, in the adhika month by the rule's own ``inAdhika``, or
in a kshaya lunation under its first or its second name."""


@dataclass(frozen=True)
class Malamasa:
    """The month rule an observance was placed by, and where the texts say
    it (SR-93)."""

    clause: MalamasaClause
    """Which clause."""

    source: str
    """Where the texts say it."""


@dataclass(frozen=True)
class FestivalMoonrise:
    """A moonrise an observance was kept or broken at, and where."""

    at: float
    """The instant the Moon rose, a Julian day in UTC."""

    place: Observer
    """The place the days were reckoned at."""


@dataclass(frozen=True)
class FestivalWindow:
    """A rite's window as a rule spells it: `SUNRISE`, `SUNSET`,
    `PRADOSHA`, `NISHITHA`, `MOONRISE`, `PART` with its `part`,
    `NIGHT_MUHURTA` with its `muhurta`, or `DAY_MUHURTA` with the
    muhurtas `from_muhurta` to `to_muhurta`."""

    window: str
    part: Optional[str] = None
    muhurta: Optional[int] = None
    from_muhurta: Optional[int] = None
    to_muhurta: Optional[int] = None


@dataclass(frozen=True)
class VrataReading:
    """One reading of when a vrata's fast is broken (§8.7): `TITHI_END`
    (after the tithi's end, and the `nakshatra`'s when it joins it; in
    the morning past `yamas`), `WITHIN` (inside the tithi, within `yamas`
    of the daylight), `SUNRISE`, `AFTER_WINDOW` (after `at` on the
    fast day), `NEXT_TITHI` (the first daylight of the tithi after the
    fast's), or `AFTER_RITE` (after the rule `rite`'s closing rite; with
    `remnant` ghatis, inside the fast's tithi left at the next sunrise
    when the rite falls a day later)."""

    kind: Literal["TITHI_END", "WITHIN", "SUNRISE", "AFTER_WINDOW", "NEXT_TITHI", "AFTER_RITE"]
    nakshatra: Optional[Nakshatra] = None
    yamas: Optional[int] = None
    at: Optional[FestivalWindow] = None
    rite: Optional[str] = None
    remnant: Optional[int] = None


@dataclass(frozen=True)
class VrataParanaTime:
    """When a vrata's fast is broken under one reading: from `from_jd`,
    set by `from_by` (`SUNRISE`, `TITHI_END`, `NAKSHATRA_END`,
    `WINDOW_END` or `RITE`), to `to_jd` for a reading with a window, set by `to_by`
    (`TITHI_END` or `YAMAS`)."""

    reading: VrataReading
    day: CalendarDate
    """The day the meal falls on: the day after the observance for most
    readings, the fast day for one ending on it, the rite's day after a
    rite."""

    from_jd: float
    """When the meal may begin, a UTC Julian day."""

    from_by: str
    to_jd: Optional[float]
    """When it must be taken by, for a reading with a window."""

    to_by: Optional[str]


@dataclass(frozen=True)
class EkadashiFast:
    """An Ekadashi's fast under one rule: the day, and the facts that gave
    it (`03-design/festival-rules.md` §8)."""

    rule: str
    """The rule's key."""

    tithi: Tithi
    """The bright or the dark 11th."""

    month: Masa
    """Its amanta month."""

    adhika: bool
    """Whether that month is adhika."""

    tithis: Tuple[Interval, Interval, Interval]
    """The 10th, the 11th and the 12th, whole."""

    days: Tuple[CalendarDate, CalendarDate]
    """The 11th's own day and the day after (C181)."""

    pierced_at: Optional[Literal["ARUNODAYA", "SUNRISE"]]
    """Where the 10th pierces the 11th's day, whatever the rule reckons."""

    pierced: bool
    """Whether that pierces by the rule's vedha."""

    excess: Literal["ELEVENTH", "TWELFTH", "BOTH", "NEITHER"]
    """Which of the 11th and the 12th hold the sunrise after their own."""

    choice: Literal["EARLIER", "LATER"]
    """The table's day, which `day` resolves."""

    margin_seconds: float
    """How far the place can move: the seconds of time every instant the fast
    was decided from (the sunsets that give the 11th its own day, that
    day's sunrise and, under a Vaishnava vedha, its arunodaya, and the two
    sunrises after) may move, as another place moves them, before the day
    can change."""

    day: CalendarDate
    """The fast."""

    parana: Optional["Parana"]
    """When it is broken, under the rule's parana; None for a rule without
    one."""

    mahadvadashi: Optional["Mahadvadashi"] = None
    """The mahadvadashi that set `day`, when the rule keeps them and one
    held (`GAUDIYA`'s rule); `choice` stays the table's."""

    published: Optional["Published"] = None
    """What a published entry did to the fast; None when none touched it.
    A fast a `SET` moved has no `parana` unless the entry gave a window."""


@dataclass(frozen=True)
class JoinedNakshatra:
    """The nakshatra a bright 12th is joined with, and its whole stay."""

    nakshatra: Nakshatra
    span: Interval


@dataclass(frozen=True)
class Mahadvadashi:
    """A mahadvadashi that held, and the fast it set."""

    kind: MahadvadashiKind
    """The kind that set the fast: the first of the rule's kinds that held."""

    held: Tuple[MahadvadashiKind, ...]
    """Every kind that held, in the rule's order."""

    clause: str
    """The verse that defines `kind`."""

    joined: Optional[JoinedNakshatra]
    """The joined nakshatra, for Jaya, Vijaya, Jayanti and Papanashini."""


@dataclass(frozen=True)
class ParanaWindow:
    """A daylight window a parana is kept in, as a rule spells it:
    `PART` with its `part` (`PRATAH`, `APARAHNA`, ...), or `DAY_MUHURTA`
    with the muhurtas `from_muhurta` to `to_muhurta`, 1 to 15."""

    window: Literal["PART", "DAY_MUHURTA"]
    part: Optional[str]
    from_muhurta: Optional[int]
    to_muhurta: Optional[int]


@dataclass(frozen=True)
class ParanaKept:
    """The window a parana was kept in, and the clause that set each edge:
    `WINDOW`, `HARI_VASARA` (the 12th's first quarter ends), `TITHI_START`,
    `TITHI_END`, `NAKSHATRA` (an edge of a barred share of a nakshatra,
    C700) or `JOINED_NAKSHATRA` (the end of a mahadvadashi's nakshatra,
    HBV 13.290–291)."""

    span: Interval
    """When the meal may be taken."""

    at: ParanaWindow
    """The rule's window it lies in."""

    from_by: Literal["WINDOW", "HARI_VASARA", "TITHI_START", "TITHI_END", "NAKSHATRA", "JOINED_NAKSHATRA"]
    to_by: Literal["WINDOW", "HARI_VASARA", "TITHI_START", "TITHI_END", "NAKSHATRA", "JOINED_NAKSHATRA"]


@dataclass(frozen=True)
class NakshatraBar:
    """A nakshatra a parana is not kept in (C700): after the fast of the
    11th `tithi` in its nija amanta `month`, the `which`th of `parts`
    equal shares of `nakshatra`'s arc (1 of 1 the whole). A rule's
    `parana` names its bars as `bars`, each
    `{tithi, month, nakshatra, portion: {parts, which}}`."""

    tithi: Tithi
    month: Masa
    nakshatra: Nakshatra
    parts: int
    which: int


@dataclass(frozen=True)
class ParanaBarred:
    """A rule's nakshatra bar met on the parana day, the Moon's stay in
    the barred share, and whether it was set aside because it outlasts
    the tithi the meal is kept in."""

    bar: NakshatraBar
    span: Interval
    set_aside: bool


@dataclass(frozen=True)
class Parana:
    """When an Ekadashi fast is broken (`03-design/festival-rules.md`
    §8.5): the day after the fast, inside the 12th and past its first
    quarter, the hari vasara."""

    day: CalendarDate
    """The day after the fast."""

    tithi: Tithi
    """The tithi the meal is kept in: the 12th when it stands past that
    day's sunrise, and otherwise the tithi at the sunrise."""

    hari_vasara_ends: Optional[float]
    """When the hari vasara ends, a UTC Julian day, if after that day's
    sunrise."""

    kept: Optional[ParanaKept]
    """The window kept; None when none of the rule's leaves time."""

    barred: Optional[ParanaBarred] = None
    """The rule's nakshatra bar, when one met the parana day."""


@dataclass(frozen=True)
class FestivalUnjudged:
    """An occurrence no day could be given to, and why."""

    rule: str
    tithi: Interval
    why: str


@dataclass(frozen=True)
class DatedObservance:
    """A day a dated rule gave (`03-design/festival-rule-language.md`
    §3.6): a sankranti on the first of a Bikram Sambat month, a national
    day."""

    rule: str
    """The rule's key."""

    day: CalendarDate
    """The day."""

    on: CalendarDate
    """The same day in the rule's own calendar."""

    published: Optional["Published"] = None
    """What a published entry did to the day; None when none touched it."""


@dataclass(frozen=True)
class Published:
    """What a published entry did to a day (`03-design/published-overrides.md`)."""

    status: Literal["PUBLISHED", "WITHDRAWN"]
    publisher: str
    """The set's publisher."""

    set: str
    """The set's id."""

    version: int
    source: str
    """Where the publisher says it."""

    computed: Optional[CalendarDate] = None
    """The rule's own day, when the publisher's differs."""

    window: Optional[Interval] = None
    """A published time."""


@dataclass(frozen=True)
class FestivalSaitCandidate:
    """A stretch a sait may be in."""

    span: Interval
    whole: bool
    """Whether its navamsa lies wholly inside the free window; always for
    a rule reading no rising sign."""

    lagna: Optional[Rashi] = None
    """The lagna's sign, when the rule reads a rising sign."""

    navamsa: Optional[Rashi] = None
    """The navamsa's sign, when the rule reads a rising sign."""


@dataclass(frozen=True)
class FestivalSait:
    """A festival day's sait: the window it was found in, every candidate
    there, and the one chosen."""

    window: int
    """Which of the rule's windows gave it, from 0; the last when none
    did."""

    within: Interval
    """That window on the day."""

    candidates: Tuple[FestivalSaitCandidate, ...]
    chosen: Optional[int] = None
    """The chosen candidate's index; None when the window holds none."""

    at: Optional[float] = None
    """The chosen candidate's middle, a UTC Julian day: the instant an
    almanac prints."""


@dataclass(frozen=True)
class PublishedAdded:
    """A day a published set added, which no rule computes."""

    key: str
    day: CalendarDate
    names: Mapping[str, str]
    """Its names, by locale."""

    published: Published


@dataclass(frozen=True)
class PublishedUnplaced:
    """A published entry inside the range that no occurrence took."""

    set: str
    entry: int
    """The entry's index in its set."""

    rule: str
    day: CalendarDate


@dataclass(frozen=True)
class PublishedApplied:
    """A published set laid over the answer."""

    id: str
    version: int
    publisher: str
    hash: str
    """The SHA-256 of its canonical JSON, in hex."""


@dataclass(frozen=True)
class AnniversaryOrigin:
    """An anniversary's origin as found (`03-design/shraddha.md` §2.1): the
    tithi at the moment, the amanta month it names (in a kshaya lunation
    by the tithi's `half`), and that lunation's `kind`."""

    tithi: Tithi
    month: Masa
    kind: Literal["NIJA", "ADHIKA", "KSHAYA"]
    half: Literal["FIRST", "SECOND"]
    nakshatra: Optional[Nakshatra]
    """The nakshatra then; None for a lunar origin."""

    at: Optional[float]
    """The moment the years are counted from, a UTC Julian day."""

    assumed_sunrise: bool
    """Whether the tithi is a date's sunrise tithi, for want of an hour."""

    candidates: Tuple[Tithi, ...]
    """Every tithi the date held when more than one; empty otherwise."""


@dataclass(frozen=True)
class AnniversaryDayRule:
    """The rule applied to an anniversary's day
    (`03-design/anniversary-span.md`).

    >>> # span.anniversaries[0].day_rule.tithi
    """

    tithi: Literal["ORDINARY", "KSHAYA", "VRIDDHI"]
    """How the tithi stood: one sunrise, none or two (C910)."""

    at: FestivalWindow
    """The rite's time it was read at."""

    clause: Literal[
        "ONE_DAY", "BOTH_WHOLE", "NEITHER", "EQUAL_PARTS", "GREATER_SHARE", "BIRTH_NAKSHATRA", "TWO_MUHURTA_FLOOR"
    ]
    """The clause that chose the day."""

    source: str
    """Where the clause is stated, or the convention's name."""


@dataclass(frozen=True)
class AnniversaryDay:
    """An anniversary's day: a yearly shraddha, a barkhi or a janma tithi
    (`03-design/shraddha.md`).

    >>> # asked = {"rules": [{"key": "GRANDFATHER", "origin": {"by": "LUNAR", "month": "KARTIKA", "tithi": "SHUKLA_DASHAMI"}}]}
    >>> # day = ctx.almanac.festivals(..., festivals=asked).anniversaries[0]
    """

    key: str
    count: Optional[int]
    """Which anniversary: 1 for the first recurrence after the origin, a
    janma tithi's the age turned; None for a lunar origin given no moment."""

    kind: Literal["EKODDISHTA", "PARVANA", "JANMA_TITHI", "EVENT"]
    origin: AnniversaryOrigin
    month_by: Literal["NIJA", "FIRST_YEAR_ADHIKA", "ADHIKA_ORIGIN", "KSHAYA_JOINED", "SAMSARPA"]
    """The clause that chose the month (C666, C667, C669)."""

    day_rule: AnniversaryDayRule
    """The rule that chose the day (`03-design/anniversary-span.md`)."""

    observance: FestivalObservance
    """The day as the festival evaluator judged it."""


@dataclass(frozen=True)
class FestivalAnswer:
    """What a set of festival rules gives over an almanac's days
    (`03-design/festival-rules.md` §7.3).

    >>> # almanac = ctx.almanac.of(..., festivals={"rules": "DHARMASINDHU"})
    >>> # first = almanac.festivals.observances[0]
    """

    observances: Tuple[FestivalObservance, ...]
    ekadashis: Tuple[EkadashiFast, ...]
    """Each Ekadashi rule's fasts, in the order of the tithis."""

    unjudged: Tuple[FestivalUnjudged, ...]
    dated: Tuple[DatedObservance, ...]
    """Each dated rule's days, in the order of the days; empty when none
    was asked."""

    anniversaries: Tuple[AnniversaryDay, ...]
    """Each anniversary's days, in the order of the tithis; empty when none
    was asked."""

    provenance: Provenance
    """What computed it: the widened days among the applied conventions as
    `festival.days`, and the hash of the value."""

    added: Tuple[PublishedAdded, ...] = ()
    """The days published sets added; empty when none."""

    unplaced: Tuple[PublishedUnplaced, ...] = ()
    """The published entries in range no occurrence took."""

    applied: Tuple[PublishedApplied, ...] = ()
    """The published sets laid over the answer, in order."""

    groups: Tuple["GroupSpan", ...] = ()
    """Each festival group's spans that reach the range, in the order of
    their first days (`03-design/festival-groups.md`); empty when the
    request names no group."""

    holidays: Tuple["KeptHoliday", ...] = ()
    """The holidays of the set the request names that reach the range, each
    on its days; empty when it names none."""


@dataclass(frozen=True)
class GroupMember:
    """One member of a group's span, in the group's order."""

    rule: str
    """The member rule's key."""

    day: Optional[CalendarDate]
    """Its day in this span; None when it falls on none."""


@dataclass(frozen=True)
class GroupDay:
    """One day of a group's span."""

    day: CalendarDate
    """The day."""

    members: Tuple[str, ...]
    """The members that fall on it, in the group's order; empty on a gap."""

    gap: bool
    """Whether no member falls on it: a day of the span all the same."""


@dataclass(frozen=True)
class GroupSpan:
    """A festival group's occurrence (`03-design/festival-groups.md`,
    SR-125): the days from its first member's to its last, each member's
    day, and every day between.

    >>> # tihar = ctx.almanac.festivals(..., festivals={"rules": "NEPAL_PANCHANGA"}).groups[0]
    >>> # [d.gap for d in tihar.days]
    """

    group: str
    """The group's key, as ``TIHAR``."""

    main: str
    """The main member's key, as ``LAKSHMI_PUJA``."""

    first: CalendarDate
    """The span's first day."""

    last: CalendarDate
    """The span's last day, inclusive."""

    members: Tuple[GroupMember, ...]
    """Each member and its day, in the group's order."""

    days: Tuple[GroupDay, ...]
    """Every day from `first` to `last`, in order."""


@dataclass(frozen=True)
class HolidayNotice:
    """A holiday clause's words, as printed and in English."""

    ne: str
    en: str


@dataclass(frozen=True)
class HolidayDocument:
    """A notice or a decision as it was read: where, when, and the file."""

    citation: str
    """Its citation, as a holiday's `source` writes it."""

    url: Optional[str] = None
    """The address it was read at."""

    sha256: Optional[str] = None
    """The SHA-256 of the file read, lowercase hex; None for a page."""

    retrieved: Optional[str] = None
    """The civil day it was retrieved, ISO 8601."""

    decided: Optional[CalendarDay] = None
    """The Bikram Sambat day it was decided or published."""


@dataclass(frozen=True)
class HolidayChange:
    """A later decision's change to one holiday, with the decision."""

    kind: str
    """``ADDED``, ``DATED``, ``CANCELLED`` or ``RESCOPED``."""

    document: HolidayDocument
    """The decision."""

    scope_before: Optional[HolidayScope] = None
    """For a holiday rescoped, the scope its clause gave."""


@dataclass(frozen=True)
class Holiday:
    """One holiday of a government's notice."""

    set: str
    """The set it is of, as ``NEPAL_GAZETTE``."""

    year: int
    """The Bikram Sambat year whose notice lists it."""

    notice: HolidayNotice
    """Its clause's words."""

    clause: Optional[str]
    """The notice's clause; None for a holiday a later decision added."""

    festivals: Tuple[str, ...]
    """The festivals the clause names, by key, in its order."""

    group: Optional[str]
    """The festival group a holiday of several days is the break of, as
    ``DASHAIN``."""

    scope: HolidayScope
    """Whom it is for."""

    regions: Tuple[str, ...]
    """Where it is kept, for one limited to a part of the country no ISO
    code names."""

    districts: Tuple[str, ...]
    """The districts the clause names, as ``NP_JHAPA``."""

    communities: Tuple[str, ...]
    """The community the clause names, as ``NEWAR``."""

    first: Optional[CalendarDay]
    """The first day the notice prints; None when it gives the day as the
    festival's own."""

    last: Optional[CalendarDay]
    """The last day printed, for a holiday of several days."""

    source: str
    """The notice and its clause, and the later notice that dated or added
    it."""

    changes: Tuple[HolidayChange, ...]
    """What later decisions did to it, in their order."""


@dataclass(frozen=True)
class HolidayRun:
    """Days in a row of one holiday."""

    first: CalendarDate
    last: CalendarDate
    """The last, `first` for a single day."""


@dataclass(frozen=True)
class KeptHoliday:
    """A government's holiday on its days in one year
    (`03-design/nepal-gazette-holidays.md` §7).

    >>> # asked = {"rules": "NEPAL_PANCHANGA", "holidays": "NEPAL_GAZETTE"}
    >>> # ctx.almanac.festivals(..., festivals=asked).holidays[0].basis
    """

    basis: str
    """What its days rest on: ``PUBLISHED``, the year's own notice;
    ``EXPECTED``, the nearest notice's clause on the year's own days; or
    ``UNATTESTED``, that clause in a year before the notices, for which no
    source read says whether it was yet kept."""

    follows: Optional[int]
    """The Bikram Sambat year whose notice's clause it follows, for one no
    notice of its own year lists."""

    holiday: Holiday
    """The holiday: of an expected one, the followed clause with `year` the
    year asked and no printed days."""

    runs: Tuple[HolidayRun, ...]
    """Its days, in order: one run, or two where a leap month parts a
    break."""

    parted: bool
    """Whether a leap month parts it. No notice read lists such a year, so
    how the days between are granted is not known."""


@dataclass(frozen=True)
class ChangePoint:
    """One instant at which something changes (`03-design/change-points.md`)."""

    at: float
    """The instant, as a UTC Julian day."""

    kind: str
    """What changes: `TITHI`, `NAKSHATRA`, `YOGA`, `KARANA`, `MOON_SIGN`,
    `SUN_SIGN` or `VARA`."""

    from_key: str
    """The catalogue key of the member that ended."""

    to_key: str
    """The catalogue key of the member that began."""


@dataclass(frozen=True)
class TithiEnd:
    """A tithi that ends after a cell's sunrise and at or before the next
    (`03-design/month-cells.md`)."""

    tithi: Tithi
    """The tithi."""

    at: float
    """The instant it ends, a UTC Julian day."""

    kshaya: bool
    """Whether it also began after the cell's sunrise: a kshaya tithi,
    which names no date."""


@dataclass(frozen=True)
class DayCell:
    """What a month grid prints of one date (`03-design/month-cells.md`)."""

    date: CalendarDate
    """The civil date, in the calendar asked."""

    vara: Vara
    """Its weekday, from this sunrise to the next."""

    sunrise: float
    """Its sunrise, a UTC Julian day: the full day's, to the bit."""

    next_sunrise: float
    """The next sunrise, a UTC Julian day."""

    normal: bool
    """Whether the Sun rose and set; a polar day is read under the
    profile's policy."""

    tithi: Tithi
    """The tithi at the sunrise: the date's name."""

    paksha: Paksha
    """That tithi's paksha."""

    month: "Month"
    """The lunar month at the sunrise, with its kind."""

    ends: Tuple[TithiEnd, ...]
    """Every tithi ending after the sunrise and at or before the next, in
    order."""

    kind: str
    """Whether a tithi is skipped or repeated here: `PLAIN`, `KSHAYA`,
    `VRIDDHI` or `VRIDDHI_AND_KSHAYA`."""

    festivals: Tuple[str, ...]
    """The keys of what is kept on this date; empty unless festivals were
    asked."""


@dataclass(frozen=True)
class DayCells:
    """A range's calendar cells (`03-design/month-cells.md`)."""

    cells: Tuple[DayCell, ...]
    """One cell a date, in order."""

    observances: Optional["FestivalAnswer"]
    """The observances the cells' `festivals` name; None when none were
    asked."""

    provenance: Provenance
    """What computed it, and the clock it was asked on."""


@dataclass(frozen=True)
class ChangePoints:
    """A range's change points, sorted, with the window they were read over."""

    points: Tuple[ChangePoint, ...]
    """Every point at or after the window's start and before its end."""

    window: Interval
    """The instants the range covers."""

    provenance: Provenance
    """What computed it, and the clock it was asked on."""


@dataclass(frozen=True)
class DaySentence:
    """One sentence of `almanac.sentences`."""

    key: str
    """The template, as `sdk.day.tithi`."""

    params: Mapping[str, Any]
    """Its slots, as `intl.render` takes them."""

    text: str
    """The sentence."""


@dataclass(frozen=True)
class DaySentences:
    """A day said in a locale (`03-design/day-in-sentences.md`)."""

    locale: str
    """The locale the sentences are in."""

    draft: bool
    """Whether its templates still wait for a native reviewer (Q42)."""

    sentences: Tuple[DaySentence, ...]
    """The sentences, in the order a printed day runs."""

    withheld: Tuple[str, ...]
    """The facts a polar day holds elsewhere and so does not say here."""


@dataclass(frozen=True)
class NextOccurrence:
    """The next day `almanac.next` found (`03-design/next-occurrence.md`)."""

    day: CalendarDate
    """The day, in the request's calendar."""

    keys: Tuple[str, ...]
    """The keys of the rules that fall on it."""

    festivals: FestivalAnswer
    """The festival reckoning's entries for those keys on that day, with
    the provenance."""

    from_date: CalendarDate
    """The first day searched: the civil day holding the instant."""

    limit_days: int
    """The look-ahead limit, in days."""

    searched_days: int
    """The days reckoned until it was found."""

    group: Optional[GroupSpan] = None
    """For a `group`, its span: `day` is its first day; None for a rule
    or a kind."""


@dataclass(frozen=True)
class OccurrenceDay:
    """A day of an `OccurrenceYear` and the keys that fall on it
    (`03-design/rule-years.md`)."""

    day: CalendarDate
    """The day, in the request's calendar."""

    keys: Tuple[str, ...]
    """The keys looked for that fall on it, in the order they were looked
    for."""


@dataclass(frozen=True)
class OccurrenceYear:
    """One year of an `almanac.occurrences` answer."""

    year: int
    """The year, in the request's calendar."""

    first: CalendarDate
    """Its first day: month 1, day 1."""

    last: CalendarDate
    """Its last day: the day before the next year's first."""

    days: Tuple[OccurrenceDay, ...]
    """Each day the target falls on, in order: none, one or several."""

    festivals: FestivalAnswer
    """The reckoning's entries for the keys in the year, a withdrawn day
    marked so, with the provenance."""


@dataclass(frozen=True)
class Occurrences:
    """Every day a target falls on, year by year, as
    `almanac.occurrences` answers it (`03-design/rule-years.md`)."""

    keys: Tuple[str, ...]
    """The keys looked for: the rule's, each of a kind's rules, or each of a group's members."""

    years: Tuple[OccurrenceYear, ...]
    """Each year of the span, in order."""

    provenance: Provenance
    """What computed it."""


@dataclass(frozen=True)
class LimbChange:
    """The instant one reckoning's member gives way to the other's, under
    one sky (`03-design/setup-disagreements.md` §1)."""

    at: float
    """The instant, a Julian day (UT)."""

    minutes_from_sunrise: float
    """Minutes from that sky's sunrise to it, negative before sunrise."""


@dataclass(frozen=True)
class ReckonedLimb:
    """One limb of one day as one reckoning names it at its sunrise."""

    member: Any
    """The member standing at this reckoning's sunrise: a `Tithi`,
    `Nakshatra`, `Yoga` or `Karana`, as the limb is."""

    span: Interval
    """That member's whole span under this reckoning's sky."""

    sunrise: float
    """This reckoning's sunrise, a Julian day (UT)."""

    change: Optional[LimbChange]
    """Where the two members meet under this sky, or `None` when they are
    not neighbours."""


DisagreementReason = Literal["MONTH_DECISION", "LIMB_AT_SUNRISE", "SUNRISE", "MODEL", "RULE"]
"""Why two reckonings disagree on a row, from a closed set
(`03-design/setup-disagreements.md` §7): a month decided otherwise, a
limb's end moved across one sunrise, the sunrise moved across one end,
the skies differing in a way no instant names, or one sky read by
another rule. Each has a label and a note in the settings messages,
`sdk.settings.reason.<reason>.label` and `.note`."""


@dataclass(frozen=True)
class LimbDisagreement:
    """One limb both reckonings name differently at sunrise."""

    official: ReckonedLimb
    """As this context reckons it: the day the app shows."""

    other: ReckonedLimb
    """As the context compared with reckons it."""

    reason: DisagreementReason
    """Why: `LIMB_AT_SUNRISE`, `SUNRISE`, `MODEL` for members that do not
    follow each other, or `RULE` under one sky."""

    margin_minutes: float
    """The minutes it turned on, signed as `minutes_from_sunrise`: the
    nearer side's change, or with none the nearer span edge."""


@dataclass(frozen=True)
class ReckonedMonth:
    """One lunar month as one reckoning decides it."""

    amanta: Masa
    """Its amanta name."""

    kind: MonthKind
    """Whether it is ordinary, adhika or kshaya."""

    margin: "MonthMargin"
    """How near its decision came to another kind (SR-92)."""


@dataclass(frozen=True)
class MonthDisagreement:
    """A lunation the two reckonings name or decide apart, over the run of
    compared days it holds."""

    first: CalendarDate
    last: CalendarDate
    official: ReckonedMonth
    """As this context decides it."""

    other: ReckonedMonth
    """As the context compared with decides it."""

    reason: DisagreementReason
    """Always `MONTH_DECISION`."""

    margin_minutes: float
    """Of the four new moons, the one nearest its sankranti, minutes,
    negative when the sankranti came after it."""


@dataclass(frozen=True)
class DayDisagreement:
    """A day on which some limb's member at sunrise differs; a limb both
    name alike is `None`."""

    date: CalendarDate
    tithi: Optional[LimbDisagreement]
    nakshatra: Optional[LimbDisagreement]
    yoga: Optional[LimbDisagreement]
    karana: Optional[LimbDisagreement]


@dataclass(frozen=True)
class DayDisagreements:
    """The days two reckonings disagree on, and what the other one was.

    >>> # found = official.almanac.disagreements(modern, ...).days
    >>> # first = found.days[0].tithi.official.change.minutes_from_sunrise
    """

    other_profile: str
    """The profile the other context resolved."""

    other_settings_hash: str
    """The other context's settings hash, so a stored comparison is known
    stale when either side's settings change."""

    compared: int
    """How many days were compared."""

    months: Tuple[MonthDisagreement, ...]
    """The lunations named or decided apart, in order."""

    days: Tuple[DayDisagreement, ...]
    """The days that differ, in order."""

    provenance: Provenance
    """This context's, which sealed the record."""


@dataclass(frozen=True)
class FestivalDisagreement:
    """One rule's occurrence the two reckonings give differently, or one
    alone gives."""

    rule: str
    """The rule's key."""

    month: Masa
    """Its amanta month as this context names it, or as the other does
    when only it gives one."""

    adhika: bool
    """Whether that month is adhika, the same way."""

    official: Optional[FestivalObservance]
    """This context's observance, with each day's extent of the rite's
    window, which is the reason."""

    other: Optional[FestivalObservance]
    """The other's."""

    reason: DisagreementReason
    """Why: `RULE` under one sky; `MONTH_DECISION` in a month row; else the
    tithi row's between the two days; else `MODEL`."""

    margin_minutes: float
    """The minutes it turned on: that row's, or the lesser side's
    `margin_seconds` in minutes."""


@dataclass(frozen=True)
class EkadashiDisagreement:
    """One Ekadashi the two reckonings fast on differently, or one alone
    fasts."""

    rule: str
    tithi: Tithi
    month: Masa
    adhika: bool
    official: Optional[EkadashiFast]
    """This context's fast, with the vedha and excess that decided."""

    other: Optional[EkadashiFast]
    reason: DisagreementReason
    """Why, as a festival row's."""

    margin_minutes: float
    """The minutes it turned on, as a festival row's."""


@dataclass(frozen=True)
class FestivalDisagreements:
    """The festivals two reckonings disagree on."""

    other_profile: str
    other_settings_hash: str
    compared: int
    """How many observances and fasts this context gave."""

    observances: Tuple[FestivalDisagreement, ...]
    ekadashis: Tuple[EkadashiDisagreement, ...]
    provenance: Provenance


@dataclass(frozen=True)
class ReckonedPlace:
    """A place a publisher may have reckoned its days at, for
    `almanac.published_reasons`."""

    name: str
    """What the answer calls it."""

    place: "Observer"
    utc_offset_seconds: Optional[int] = None
    """The clock its civil days run on: this offset, or `zone`, not both."""

    zone: Optional["ZoneSpec"] = None
    """The zone its civil days are read on, at the offset it had then."""


@dataclass(frozen=True)
class PublishedCause:
    """One change a published day was tried under, or the reason it
    differs: `PLACE` (with `name`), `SKY` (another context, with `profile`
    and `settings_hash`), `RULE` (a shipped pack's rule of the key, with
    `pack`), or `PUBLISHER`, the publisher's own choice, which is never a
    change tried."""

    by: Literal["PLACE", "SKY", "RULE", "PUBLISHER"]
    name: Optional[str] = None
    profile: Optional[str] = None
    settings_hash: Optional[str] = None
    pack: Optional[str] = None


@dataclass(frozen=True)
class PublishedChangeTried:
    """One change tried, and the rule's day under it."""

    change: PublishedCause
    day: Optional[CalendarDate]
    """The rule's day under it; None when it gives no occurrence within
    seven days of the published one."""

    reproduces: bool
    """Whether that is the published day."""


@dataclass(frozen=True)
class PublishedReason:
    """Why one published day differs from the rule's here."""

    rule: str
    set: str
    """The set that published it."""

    day: CalendarDate
    """The published day."""

    computed: CalendarDate
    """The rule's own day, here and under this context."""

    reason: PublishedCause
    """The first change that gives the published day; `PUBLISHER` when
    none does."""

    tried: Tuple[PublishedChangeTried, ...]
    """Every change tried, in order, with the day each gave."""


@dataclass(frozen=True)
class PublishedReasons:
    """What `almanac.published_reasons` answers: one reason per occurrence
    a `SET` moved."""

    reasons: Tuple[PublishedReason, ...]
    provenance: Provenance


@dataclass(frozen=True)
class Disagreements:
    """What `almanac.disagreements` answers: each comparison asked, `None`
    when not."""

    days: Optional[DayDisagreements]
    festivals: Optional[FestivalDisagreements]


@dataclass(frozen=True)
class ComparedBirth:
    """One birth of a chart comparison (`chart.disagreements`): the fields
    of a chart request a comparison reads."""

    instant: float
    """The instant, a Julian day (UTC)."""

    place: Observer
    """Where."""

    utc_offset_seconds: int
    """The local clock's offset from UTC, east positive."""

    kind: Optional[ChartKind] = None
    """A chart kind; natal when left out."""

    dashas: Sequence[Union[DashaSystem, str]] = ()
    """The dasha systems compared; Vimshottari when none is named."""

    rules: Optional[RuleRequest] = None
    """The rules compared, when either side names some."""

    def _asked(self) -> Dict[str, Any]:
        asked: Dict[str, Any] = {
            "instant": self.instant,
            "latitudeDeg": self.place.latitude_deg,
            "longitudeDeg": self.place.longitude_deg,
            "altitudeM": self.place.altitude_m,
            "utcOffsetSeconds": self.utc_offset_seconds,
        }
        if self.kind is not None:
            asked["kind"] = self.kind.key
        if self.dashas:
            asked["dashas"] = [system.full_key if isinstance(system, DashaSystem) else system for system in self.dashas]
        rules = _rules_json(self.rules)
        if rules is not None:
            asked["rules"] = json.loads(rules)
        return asked


@dataclass(frozen=True)
class SignPlacement:
    """A placement as one side reads it: the sign, and where in the circle
    and the sign it stands, which is the reason when two signs differ."""

    sign: Rashi
    longitude_deg: float
    """The longitude in that side's zodiac, degrees."""

    degrees_in_sign: float
    """Degrees into the sign, 0 to 30."""


@dataclass(frozen=True)
class LagnaDisagreement:
    """The lagna in two signs."""

    first: SignPlacement
    second: SignPlacement


@dataclass(frozen=True)
class GrahaDisagreement:
    """A graha in two signs."""

    graha: Graha
    first: SignPlacement
    second: SignPlacement


@dataclass(frozen=True)
class MoonStar:
    """The Moon's star and pada as one side reads it."""

    nakshatra: Nakshatra
    pada: int
    """1 to 4."""

    longitude_deg: float
    """The Moon's longitude in that side's zodiac, degrees."""


@dataclass(frozen=True)
class NakshatraDisagreement:
    """The Moon's nakshatra or pada, differing."""

    first: MoonStar
    second: MoonStar


@dataclass(frozen=True)
class RunningLord:
    """The period of one dasha level running at the instant compared."""

    lord: Graha
    sign: Optional[Rashi]
    """The sign, for a sign dasha; `None` for a graha's."""

    interval: Interval


@dataclass(frozen=True)
class DashaDisagreement:
    """One dasha level whose running lord differs; a side whose periods do
    not reach the instant is `None`."""

    system: str
    """The system's full key (`dasha_system.VIMSHOTTARI`), registered or catalogued."""

    level: int
    """1 for the mahadasha, 2 for the antardasha, and on."""

    first: Optional[RunningLord]
    second: Optional[RunningLord]


@dataclass(frozen=True)
class YogaDisagreement:
    """A rule one side holds and the other does not, or with another net
    status: `active`, `partially-cancelled` or `fully-cancelled`, `None`
    where it does not hold."""

    rule: str
    category: str
    first: Optional[str]
    second: Optional[str]


@dataclass(frozen=True)
class ChartDisagreements:
    """What `chart.disagreements` answers: only the facts that differ."""

    other_profile: str
    """The profile the other context resolved."""

    other_settings_hash: str
    """The other context's settings hash, so a stored comparison is known
    stale when either side changes."""

    at: Optional[float]
    """The instant the dasha lords were compared at; `None` for each
    birth's own."""

    compared: int
    """How many facts were compared."""

    lagna: Optional[LagnaDisagreement]
    grahas: Tuple[GrahaDisagreement, ...]
    nakshatra: Optional[NakshatraDisagreement]
    dashas: Tuple[DashaDisagreement, ...]
    yogas: Tuple[YogaDisagreement, ...]
    provenance: Provenance
    """The first chart's, which sealed the record; its `input_hash` is the request's."""


@dataclass(frozen=True)
class JovianYear:
    """One Jovian year of the Surya Siddhanta's count (I.55)."""

    member: Samvatsara
    """The year's name."""

    count: int
    """The signs mean Jupiter had crossed since the Kali age began, from 0."""

    from_: float
    """When mean Jupiter entered the sign, a UTC Julian day; `from_`
    because `from` is a keyword."""

    to: float
    """When it entered the next, a UTC Julian day."""


@dataclass(frozen=True)
class RulerReading:
    """An office's weekday and its lord under one rule."""

    rule: RulerDayRule
    """The rule: `SUNRISE`, `NEW_MOON` or `GARGA` for the raja, `DAYLIGHT`
    or `VARA` for an ingress."""

    vara: Vara
    """The weekday the rule reads."""

    lord: Graha
    """Its lord, who holds the office."""

    day: float
    """The sunrise that opened that weekday, a UTC Julian day."""


@dataclass(frozen=True)
class YearRuler:
    """One office of the year and who holds it
    (`03-design/year-rulers.md`)."""

    office: YearOffice
    """The office."""

    event: float
    """The new moon that opened the year for the raja, the Sun's ingress
    for the rest, a UTC Julian day."""

    texts: Tuple[RulerText, ...]
    """The texts that name the office."""

    readings: Tuple[RulerReading, ...]
    """Its weekday and lord under each rule its texts give, the plainest
    first."""

    @property
    def lord(self) -> Graha:
        """The lord under the first rule, the plainest reading."""
        return self.readings[0].lord


@dataclass(frozen=True)
class LunarYear:
    """One lunar year: the name it carries, its numbers and bounds, and the
    Jovian years that ran in it (`03-design/calendar-indian-lunisolar.md`
    §10)."""

    samvatsara: Samvatsara
    """The name the year carries under `calendars.samvatsara`."""

    count: Literal["BARHASPATYA", "BARHASPATYA_RUNNING", "CHANDRAMANA"]
    """Which count named it."""

    vikrama: int
    """The Vikrama year."""

    shaka: int
    """The Shaka year, whose number the southern count reads."""

    kali: int
    """The Kali year elapsed: the Shaka year plus 3179."""

    vira_nirvana: int
    """The Vira Nirvana year that opens at this year's Kartika Shukla Pratipada: the Vikrama year plus 470."""

    opened: float
    """The new moon that opened the year's first Chaitra, a UTC Julian day."""

    began: float
    """The sunrise of Chaitra Shukla Pratipada, where the name is read, a
    UTC Julian day."""

    ended: float
    """The next year's first sunrise, which ends this one, a UTC Julian day."""

    jovian: Tuple[JovianYear, ...]
    """The Jovian years running between `began` and `ended`, in order."""

    lupta: Optional[Samvatsara]
    """The Jovian year that began and ended inside this one and so names no
    year, or `None`."""

    rulers: Tuple[YearRuler, ...]
    """The year's office-bearers, the raja first, each read under every
    rule its texts give (`03-design/year-rulers.md`)."""

    clipped: Optional[Literal["START", "END", "BOTH"]] = None
    """Which end of the year the ephemeris's coverage cut: ``START`` (it
    began before the coverage, numbered from the next year, with no
    office-bearers), ``END`` or ``BOTH``; None for a year the coverage
    holds whole (SR-136)."""


@dataclass(frozen=True)
class LunarYears:
    """The lunar years an almanac's days fall in, in order and abutting.

    >>> # almanac = ctx.almanac.of(..., years=True)
    >>> # name = almanac.years.value[0].samvatsara
    """

    value: Tuple[LunarYear, ...]
    provenance: Provenance
    """What computed them, and the hash of `value`."""


@dataclass(frozen=True)
class TibetanYear:
    """A Tibetan year's names (`calendars/tibetan.md`, Janson §4): 2026 is
    the 40th year of the 17th rabjung, Parabhava, Fire–male–Horse."""

    year: int
    """The year, the Gregorian year the Tibetan year begins in."""

    rabjung: int
    """The rabjung cycle, the first beginning in 1027."""

    year_in_rabjung: int
    """The year's place in its cycle, 1 to 60."""

    samvatsara: Samvatsara
    """The Indian cycle's name for that place, read in order with none
    expunged."""

    element: TibetanElement
    """The element, held for two years."""

    gender: Gender
    """Male or female, alternating; the animal decides it too."""

    animal: TibetanAnimal
    """The animal."""


@dataclass(frozen=True)
class Sankalpa:
    """The time a sankalpa recites (`03-design/sankalpa.md`): the year,
    ayana, ritu, month and vara at the sunrise of the day holding the
    instant, and the limbs and three signs at the instant itself."""

    at: float
    """The instant of the rite, a UTC Julian day."""

    date: CalendarDate
    """The civil day whose sunrise the instant follows: a rite before dawn
    is the day before's."""

    vara: Vara
    """That day's weekday, which runs from its sunrise."""

    sunrise: float
    """That day's sunrise, a UTC Julian day."""

    next_sunrise: float
    """The next day's sunrise, where the day ends, a UTC Julian day."""

    year: LunarYear
    """The lunar year the day's sunrise falls in."""

    ayana: Ayana
    """The half of the year at the day's sunrise."""

    ayana_reckoning: Literal["SIDEREAL", "TROPICAL"]
    """How `ayana` was reckoned: the request's."""

    ritu: Ritu
    """The season at the day's sunrise."""

    ritu_reckoning: Literal["SOLAR", "LUNAR", "TROPICAL"]
    """How `ritu` was reckoned: `panchanga.ritu`."""

    month: "Month"
    """The lunar month at the day's sunrise, under both conventions."""

    paksha: Paksha
    """The fortnight of the tithi at the rite."""

    tithi: Tithi
    """The tithi at the rite."""

    nakshatra: Nakshatra
    """The nakshatra at the rite."""

    yoga: Yoga
    """The yoga at the rite."""

    karana: Karana
    """The karana at the rite."""

    sun: Rashi
    """The Sun's sidereal sign at the rite."""

    moon: Rashi
    """The Moon's sidereal sign at the rite."""

    jupiter: Rashi
    """Jupiter's sidereal sign at the rite."""


@dataclass(frozen=True)
class SankalpaWords:
    """A sankalpa said by a tradition's template (`03-design/sankalpa.md` §5)."""

    tradition: str
    """The tradition: the template's message key."""

    locale: str
    """The locale it was said in."""

    params: Mapping[str, Any]
    """The slots the template was given, as `intl.render` takes them, to
    say it again in another locale."""

    text: str
    """The words."""


@dataclass(frozen=True)
class SankalpaWordsAnswer:
    """What `almanac.sankalpa_words` answers."""

    value: SankalpaWords
    provenance: Provenance
    """What computed the time, and the hash of `value`."""


@dataclass(frozen=True)
class BandWords:
    """What `matching.band` answers: a total's band and the words for it."""

    total: float
    """The total, out of 36."""

    dushkuta: bool
    """Whether the signs were taken to stand 2/12, 6/8 or 9/5."""

    band: GunaBand
    """The band."""

    bands: str
    """The table's name."""

    row: int
    """The row of the table that gave the band, from 0."""

    locale: str
    """The locale the words are in."""

    words: str
    """The band in words: the `sdk.matching.band` message."""

    text: str
    """The total with its band: the `sdk.matching.graded` message."""


@dataclass(frozen=True)
class SankalpaAnswer:
    """What `almanac.sankalpa` answers.

    >>> # found = ctx.almanac.sankalpa(at=2461055.59375, place=kathmandu, utc_offset_seconds=20700)
    >>> # name = found.value.year.samvatsara
    """

    value: Sankalpa
    provenance: Provenance
    """What computed it, and the hash of `value`."""


class AshauchDayOneBy(TypedDict, total=False):
    """Why the first day is the day it is, by its `by`: `"DAYLIGHT"`, or
    `"NIGHT"` with the `rule` that gave the day."""

    by: Required[Literal["DAYLIGHT", "NIGHT"]]
    rule: NightRule


class AshauchClause(TypedDict, total=False):
    """The clause that set the span, by its `clause`: a table row's
    (`"RELATION"`, `"BAND"`, `"LOSS"`, `"ROW_HEARD_LATE"`) with its `row`
    index and the text it `said`; `"LATE"` with `within_days` and whether
    the `abroad` table answered; or a rule alone (`"BIRTH_PERIOD_RUNS"`,
    `"REMAINDER"`, `"LATE_BATH"`, `"SHORT_HEARD_LATE"`,
    `"BIRTH_HEARD_LATE"`)."""

    clause: Required[
        Literal[
            "RELATION",
            "BAND",
            "LOSS",
            "BIRTH_PERIOD_RUNS",
            "REMAINDER",
            "LATE",
            "LATE_BATH",
            "ROW_HEARD_LATE",
            "SHORT_HEARD_LATE",
            "BIRTH_HEARD_LATE",
        ]
    ]
    row: int
    said: str
    within_days: int
    abroad: bool


# What an overlap did, by its `overlap`, `earlier` the earlier answer's
# key: `"ENDS_WITH_EARLIER"`, `"LAST_NIGHT"` with the `days` added from
# `from`, the earlier period's own end (a UTC Julian day), or
# `"MOTHER_AFTER_FATHER"`. Spelt as a call, since `from` is a keyword.
AshauchOverlapped = TypedDict(
    "AshauchOverlapped",
    {
        "overlap": Required[Literal["ENDS_WITH_EARLIER", "LAST_NIGHT", "MOTHER_AFTER_FATHER"]],
        "earlier": Required[str],
        "days": int,
        "from": float,
    },
    total=False,
)


@dataclass(frozen=True)
class Ashauch:
    """The period of impurity after a birth or a death, and the clause
    that set it (`03-design/ashauch.md`). The tagged parts (`length`,
    `clause`, `day_one_by`, `overlap`) are as the SDK writes them."""

    key: str
    """The request's key."""

    kind: AshauchKind
    """A birth's or a death's."""

    relation: AshauchRelation
    """The request's relation."""

    sex: Optional[AshauchSex]
    """The deceased's sex, or the child's, as the request gave it."""

    start: float
    """When it began: the event, the cremation, or the hearing, a UTC
    Julian day."""

    day_one: CalendarDate
    """The day it counts from."""

    day_one_by: AshauchDayOneBy
    """Why that day."""

    end: float
    """When it ends: a sunrise, a nightfall, or `start` itself for a bath,
    a UTC Julian day."""

    last_day: Optional[CalendarDate]
    """The last day it touches, for a calendar to shade; `None` for a
    bath."""

    length: AshauchLength
    """The length its clause named."""

    days: Optional[int]
    """The days, when the length is a count."""

    clause: AshauchClause
    """The clause."""

    overlap: Optional[AshauchOverlapped]
    """What an overlap did, when it did."""

    rites_from: Optional[float]
    """When the mother of a birth may take part in rites again, a UTC
    Julian day, under a table that reports it."""

    table: str
    """The table's name."""

    def running(self) -> AshauchRunning:
        """This period as one already running, for a later request's
        `during`: the parts the overlap rules read, and nothing else,
        since the record refuses a key it does not read.

        >>> # later = {**uncle, "during": [first.value.running()]}
        """
        found: AshauchRunning = {
            "key": self.key,
            "kind": self.kind,
            "relation": self.relation,
            "start": self.start,
            "end": self.end,
            "length": self.length,
        }
        if self.sex is not None:
            found["sex"] = self.sex
        if self.days is not None:
            found["days"] = self.days
        # The days a last night added take in less than the period did
        # (DS p. 306).
        if self.overlap is not None and self.overlap["overlap"] == "LAST_NIGHT":
            found["extendedFrom"] = self.overlap["from"]
            found["extendedDays"] = self.overlap["days"]
        return found


@dataclass(frozen=True)
class AshauchAnswer:
    """What `almanac.ashauch` answers.

    >>> # found = ctx.almanac.ashauch(place=kathmandu, utc_offset_seconds=20700, request=asked)
    >>> # ends = found.value.end
    """

    value: Ashauch
    provenance: Provenance
    """What computed it, and the hash of `value`."""


@dataclass(frozen=True)
class HouseholdPeriods:
    """One observer's periods in a household (`03-design/ashauch.md`
    §11), in the order the news reached the observer."""

    key: str
    """The observer's key."""

    periods: Tuple[Ashauch, ...]
    """A period for each tie, each overlap resolved against those before
    it."""

    pure_at: float
    """When the last ends, a UTC Julian day."""


@dataclass(frozen=True)
class HouseholdAshauch:
    """A household's periods: each observer's."""

    observers: Tuple[HouseholdPeriods, ...]
    """Each observer, in the request's order."""


@dataclass(frozen=True)
class HouseholdAnswer:
    """What `almanac.household` answers.

    >>> # found = ctx.almanac.household(place=kathmandu, utc_offset_seconds=20700, household=asked)
    >>> # found.value.observers[0].pure_at
    """

    value: HouseholdAshauch
    provenance: Provenance
    """What computed it, and the hash of `value`."""


@dataclass(frozen=True)
class KinDegree:
    """The degree of a line counted out, the common forebear first
    (*Dharmasindhu* p. 299)."""

    observer: int
    """The observer's number from the common forebear, who is 1."""

    person: int
    """The person's number."""

    reach: int
    """The last person who is a sapinda here, the living forebears
    added."""


@dataclass(frozen=True)
class Kin:
    """What `almanac.ashauch_kin` answers: the relation an ashauch asks
    for, what is kept and why (`03-design/ashauch.md` §10)."""

    relation: Optional[AshauchRelation]
    """The relation to ask an ashauch with, when a period is kept."""

    keeps: str
    """`PERIOD`, `BATH` or `NOTHING`."""

    degree: Optional[KinDegree]
    """The degree, when the path is one line."""

    within_girls_reach: Optional[bool]
    """For an unmarried daughter of the line, whether the observer stands
    within the persons her bands name."""

    clause: str
    """The text and page."""

    table: str
    """The table's name."""


@dataclass(frozen=True)
class AshauchRiteAnswer:
    """What `almanac.ashauch_rite` answers (`03-design/ashauch.md`
    §12)."""

    rite: str
    """The rite, as asked."""

    verdict: str
    """`GOES_ON`, `IN_PART` or `BARRED`."""

    beginning: Optional[str]
    """What opens the rite, when the texts name it: `NANDI_SHRADDHA`,
    `SANKALPA`, `CHOOSING_PRIESTS` or `COOKING`."""

    row: int
    """The row's index in the table."""

    clause: str
    """The text and page."""

    table: str
    """The table's name."""


@dataclass(frozen=True)
class DeathInstant:
    """What stood at a death or a burning (`03-design/death-time.md`)."""

    at: float
    """The instant, a UTC Julian day."""

    nakshatra: Nakshatra
    """The nakshatra at it."""

    tithi: Tithi
    """The tithi at it."""

    vara: Vara
    """The vara of the sunrise day holding it."""

    moon: Rashi
    """The Moon's sidereal sign at it."""

    panchaka: bool
    """Whether it is in the panchaka: the Moon in Aquarius or Pisces."""

    feet: Optional[str]
    """`TRIPADA` or `DVIPADA`, when the nakshatra straddles a sign so."""

    pushkara: Optional[str]
    """`TRIPUSHKARA` or `DVIPUSHKARA`, when one holds."""


@dataclass(frozen=True)
class DeathRite:
    """A rite the texts tie to the readings, with its clause."""

    rite: str
    """`PANCHAKA_FIGURES`, `CLOSING_SHANTI` or `PUSHKARA_FIGURES`."""

    clause: str
    """The text and page."""


@dataclass(frozen=True)
class DeathTime:
    """The death-time check: the readings and the rites owed."""

    death: DeathInstant
    """The death's reading."""

    cremation: Optional[DeathInstant]
    """The burning's reading, when its instant was given."""

    rites: Tuple[DeathRite, ...]
    """The rites owed; with no burning given, it is taken to fall as the
    death did."""

    table: str
    """The table's name."""


@dataclass(frozen=True)
class GrahaSky:
    """A graha in the local sky (`03-design/sky-view.md`): topocentric,
    apparent and of date, the azimuth from north through east."""

    graha: Graha
    ra_deg: float
    dec_deg: float
    altitude_deg: float
    """Airless, of the centre."""

    refracted_altitude_deg: float
    """Under the air's refraction; airless below the horizon (C973)."""

    azimuth_deg: float


@dataclass(frozen=True)
class StarSky:
    """A star in the local sky, as a graha's."""

    star: Star
    nakshatra: Optional[Nakshatra]
    """The nakshatra it is the yogatara of, or `None`."""

    magnitude: Optional[float]
    ra_deg: float
    dec_deg: float
    altitude_deg: float
    refracted_altitude_deg: float
    azimuth_deg: float


@dataclass(frozen=True)
class EclipticPoint:
    """A point of the ecliptic in the local sky: `SAMPLE`, `ASCENDANT`
    or `DESCENDANT`, by tropical longitude of date."""

    kind: str
    longitude_deg: float
    altitude_deg: float
    refracted_altitude_deg: float
    azimuth_deg: float


@dataclass(frozen=True)
class HorizonPoint:
    """A point of the airless horizon, and where it lies on the sphere of
    date."""

    azimuth_deg: float
    ra_deg: float
    dec_deg: float
    longitude_deg: float
    latitude_deg: float


@dataclass(frozen=True)
class SkyView:
    """The sky at a place and an instant (`03-design/sky-view.md`)."""

    at: float
    """UT1 read as UTC, a Julian day."""

    sidereal_time_deg: float
    obliquity_deg: float
    pressure_hpa: float
    temperature_c: float
    ecliptic_step_deg: float
    horizon_step_deg: float
    grahas: Tuple[GrahaSky, ...]
    stars: Tuple[StarSky, ...]
    ecliptic: Tuple[EclipticPoint, ...]
    """Every step of longitude and the two crossings, in longitude order."""

    horizon: Tuple[HorizonPoint, ...]
    """Every step of azimuth from north."""

    def graha(self, graha: Graha) -> Optional[GrahaSky]:
        """A graha's place, if it was asked."""
        return next((placed for placed in self.grahas if placed.graha == graha), None)


@dataclass(frozen=True)
class SkyViewAnswer:
    """What `almanac.sky_view` answers.

    >>> # view = ctx.almanac.sky_view(place=kathmandu, at=2461345.25)
    >>> # view.value.graha(Graha.MOON).azimuth_deg
    """

    value: SkyView
    provenance: Provenance
    """What computed it, and the hash of `value`."""


@dataclass(frozen=True)
class ScreenPlacement:
    """A point of the sky placed in a camera's picture
    (`03-design/sky-pose.md`)."""

    in_view: bool
    """In front of the camera and inside the frame, edges included."""

    x: Optional[float]
    """Across the picture, 0 at its left edge and 1 at its right; outside
    [0, 1] beyond them, `None` behind the camera."""

    y: Optional[float]
    """Down the picture, 0 at its top edge and 1 at its bottom; outside
    [0, 1] beyond them, `None` behind the camera."""

    off_axis_deg: float
    """The angle from the line of sight, 0 to 180 degrees."""


@dataclass(frozen=True)
class SkyScreen:
    """One placement for each point of the sky's list of the same name, in
    its order."""

    grahas: Tuple[ScreenPlacement, ...]
    stars: Tuple[ScreenPlacement, ...]
    ecliptic: Tuple[ScreenPlacement, ...]
    horizon: Tuple[ScreenPlacement, ...]
    """At altitude nought."""


@dataclass(frozen=True)
class SkyPose:
    """A sky view seen through a device's camera (`03-design/sky-pose.md`)."""

    sky: SkyView
    """`almanac.sky_view`'s value for the same request, unchanged."""

    pose: "DevicePose"
    """The pose asked, its azimuth in [0, 360)."""

    vertical_fov_deg: float
    """The field of view top to bottom, degrees."""

    screen: SkyScreen

    def ascendant(self) -> Optional[Tuple[EclipticPoint, ScreenPlacement]]:
        """The rising lagna point, the ecliptic's `ASCENDANT`, with its
        placement; `None` at the one instant the ecliptic lies in the
        horizon."""
        return next(
            ((point, placed) for point, placed in zip(self.sky.ecliptic, self.screen.ecliptic) if point.kind == "ASCENDANT"),
            None,
        )


@dataclass(frozen=True)
class SkyPoseAnswer:
    """What `almanac.sky_pose` answers.

    >>> # seen = ctx.almanac.sky_pose(place=kathmandu, at=2461345.25, pose=pose)
    >>> # [star for star, placed in zip(seen.value.sky.stars, seen.value.screen.stars) if placed.in_view]
    """

    value: SkyPose
    provenance: Provenance
    """What computed it, and the hash of `value`."""


@dataclass(frozen=True)
class LimbAngles:
    """The Sun's and the Moon's sidereal longitudes at an instant as the
    panchanga reads them (`03-design/panchanga-reach.md` §3)."""

    at: float
    """The instant, a UTC Julian day."""

    sun_deg: float
    """The Sun's sidereal longitude."""

    moon_deg: float
    """The Moon's."""

    elongation_deg: float
    """The Moon less the Sun: the tithi's and the karana's angle."""

    yoga_deg: float
    """The Moon plus the Sun: the yoga's sum."""

    def tithi(self) -> Tithi:
        """The tithi running, read off the elongation."""
        return Tithi(_limb_index(self.elongation_deg, 30))

    def nakshatra(self) -> Nakshatra:
        """The Moon's nakshatra, read off her longitude."""
        return Nakshatra(_limb_index(self.moon_deg, 27))

    def yoga(self) -> Yoga:
        """The yoga running, read off the sum."""
        return Yoga(_limb_index(self.yoga_deg, 27))


@dataclass(frozen=True)
class LimbAnglesAnswer:
    """What `almanac.limb_angles` answers: one `LimbAngles` for each
    instant asked, in its order.

    >>> # angles = ctx.almanac.limb_angles(place=kathmandu, instants=[2461345.25])
    >>> # angles.value[0].moon_deg
    """

    value: Tuple[LimbAngles, ...]
    provenance: Provenance
    """What computed it, and the hash of `value`."""


@dataclass(frozen=True)
class Blackout:
    """A stretch the Sun and the Moon close to a rite
    (`03-design/panchanga-reach.md` §2)."""

    kind: BlackoutKind
    at: Interval
    """When it holds, clipped to the range asked."""


@dataclass(frozen=True)
class BlackoutsAnswer:
    """What `almanac.blackouts` answers, in order of each blackout's start.

    >>> # year = ctx.almanac.blackouts(from_date=date(Calendar.GREGORIAN, 2026, 1, 1), utc_offset_seconds=20700)
    >>> # [one.kind for one in year.value]
    """

    value: Tuple[Blackout, ...]
    provenance: Provenance
    """What computed it, the range's bounds and the zodiac's instant among
    the applied conventions, and the hash of `value`."""


@dataclass(frozen=True)
class DeathTimeAnswer:
    """What `almanac.death_time` answers.

    >>> # found = ctx.almanac.death_time(place=kathmandu, utc_offset_seconds=20700, at=2461051.677083)
    >>> # found.value.death.panchaka
    """

    value: DeathTime
    provenance: Provenance
    """What computed it, and the hash of `value`."""


Rite = Literal[
    "ADYA_MASIKA",
    "UNA_MASIKA",
    "MASIKA",
    "TRAIPAKSHIKA",
    "UNA_SHANMASIKA",
    "UNA_ABDIKA",
    "ABDIKA",
    "SAPINDANA",
]
"""Which rite of the first year: the first monthly on the eleventh day,
one short of the first month, a monthly, at three fortnights, one short of
the sixth month, one short of the year, a yearly shraddha, or the joining
with the ancestors."""

RiteForm = Literal["EKODDISHTA", "PARVANA"]
"""How a rite is performed: for the one dead, at kutapa to rauhina, before
the sapindana; for three generations, at aparahna, after it."""

UnaBar = Literal["NANDA", "FRIDAY", "CHATURDASHI", "KRITTIKA"]
"""What the *Dharmasindhu* bars an *ūna* rite's day for, found at its
sunrise: a nandā tithi (the 1st, 6th or 11th of either half), Friday, the
14th of either half, or Krittika."""


@dataclass(frozen=True)
class FirstYearRite:
    """One rite of the first year, on its own day."""

    rite: Rite
    """Which rite."""

    place: Optional[int]
    """Its place in the *Dharmasindhu*'s sixteen, 1 for the first monthly
    to 16 for the ūnābdika, a doubled month's two monthlies sharing it;
    `None` for the abdika and the sapindana, which are not among them."""

    month: Optional[int]
    """The month a monthly closes, 1 for the first to 12; `None` for every
    other rite."""

    year: Optional[int]
    """Which yearly shraddha, 1 for the first; `None` for every other
    rite."""

    adhika: bool
    """Whether it is kept in an adhika lunation: the first of a doubled
    month's two monthlies."""

    day: CalendarDate
    """Its own day."""

    form: Optional[RiteForm]
    """How it is performed on that day; `None` for the sapindana."""

    drawn_to: Optional[CalendarDate]
    """The sapindana's day, when the rite is first done there by the
    ekoddishta and again on its own day by the parvana."""

    bars: Tuple[UnaBar, ...]
    """What the text bars an *ūna* rite's day for; empty for every other
    rite."""

    observance: Optional[FestivalObservance]
    """The festival evaluator's judgement of a day kept on a tithi; `None`
    for one counted in days."""

    clause: str
    """Where the rule is stated."""


@dataclass(frozen=True)
class FirstYearSchedule:
    """A death's first year (`03-design/shraddha.md` §3.3): the death's
    lunar date, the ashauch's first day, and every rite on its day."""

    key: str
    """The request's key."""

    origin: AnniversaryOrigin
    """The death's lunar date."""

    day_one: CalendarDate
    """The first day of the count, as the ashauch's."""

    day_one_by: AshauchDayOneBy
    """Why it is that day."""

    eleventh_day: CalendarDate
    """The eleventh day."""

    sapindana: CalendarDate
    """The sapindana's day."""

    rites: Tuple[FirstYearRite, ...]
    """Every rite, in the order of their own days, then of the
    *Dharmasindhu*'s sixteen."""


@dataclass(frozen=True)
class FirstYearAnswer:
    """What `almanac.first_year` answers.

    >>> # found = ctx.almanac.first_year(place=kathmandu, utc_offset_seconds=20700, request=asked)
    >>> # joined = found.value.sapindana
    """

    value: FirstYearSchedule
    provenance: Provenance
    """What computed it, and the hash of `value`."""


@dataclass(frozen=True)
class NepalSambatDate:
    """A day's Nepal Sambat date, the committee's "ने.सं. ११४६ (कछलाथ्व)"
    (`03-design/calendar-indian-lunisolar.md` §11).

    `sdk.calendar.nepalSambatDate` says one:

    >>> # ctx.intl.render("sdk.calendar.nepalSambatDate", {"year": date.year,
    >>> #     "month": date.month, "kind": date.kind.key, "paksha": date.paksha.key, "day": date.day})
    """

    year: int
    """The year, which opens at Kachhala's first day: 1146 from 2025-10-22."""

    month: int
    """The month, 1 for Kachhala (amanta Kartika) to 12 for Kaula (amanta
    Ashwina); an adhika month keeps the number of the month it repeats."""

    kind: MonthKind
    """Whether the month is ordinary, intercalary (Anala) or omitted."""

    paksha: Paksha
    """The half: Shukla is thwa and Krishna ga."""

    day: int
    """The day of the half, the number of the tithi at the day's sunrise
    within its half, 1 to 15: thwa 15 is the full moon (punhi), ga 15 the
    new moon (amai)."""


@dataclass(frozen=True)
class NepalSambatDates:
    """Each day of an almanac's Nepal Sambat date, in the days' order.

    >>> # almanac = ctx.almanac.of(..., nepal_sambat=True)
    >>> # year = almanac.nepal_sambat.value[0].year
    """

    value: Tuple[NepalSambatDate, ...]
    provenance: Provenance
    """The days' own provenance, and the hash of `value`."""


@dataclass(frozen=True)
class MoonShape:
    """The Moon's lit shape at an instant, seen from the place
    (`03-design/day-sky.md`). Turn the bright limb from the zenith by
    `bright_limb_deg - parallactic_angle_deg` to draw it."""

    illuminated_fraction: float
    """The fraction of the disc lit, 0 to 1, from the place."""

    phase_angle_deg: float
    """The angle at the Moon between the place and the Sun, degrees: 0 at
    full, 180 at new."""

    waxing: bool
    """Whether the Moon is growing, the Earth's-centre sign of her
    elongation, which agrees with the paksha."""

    bright_limb_deg: float
    """The position angle of the bright limb's midpoint, degrees in
    `[0, 360)`, from the disc's north point through the east."""

    parallactic_angle_deg: float
    """The position angle of the zenith, degrees in `(-180, 180]`, from the
    disc's north point through the east."""


@dataclass(frozen=True)
class SkyPoint:
    """A point on a body's track: a step's reading or an exact event."""

    at: float
    """The instant, Julian day, UT1 read as UTC."""

    kind: str
    """`SAMPLE`, `RISE`, `TRANSIT` or `SET`."""

    altitude_deg: float
    """The airless topocentric altitude of the centre, degrees."""

    refracted_altitude_deg: float
    """The altitude with the standard atmosphere's refraction, degrees; the
    airless altitude where the body stays below the horizon."""

    azimuth_deg: float
    """The topocentric azimuth, degrees in `[0, 360)`, from north through
    east."""

    moon: Optional[MoonShape]
    """The Moon's shape at the instant, on the Moon's track only."""


@dataclass(frozen=True)
class BodySky:
    """One body's day."""

    state: str
    """`CROSSES`, or on a day with no rise or set `ALWAYS_ABOVE` or
    `ALWAYS_BELOW`."""

    track: Tuple[SkyPoint, ...]
    """Every step's reading and every exact event, in time order."""


@dataclass(frozen=True)
class DaySky:
    """The sky of one day at one place (`03-design/day-sky.md`)."""

    start: float
    """The window's start, Julian day, UT1 read as UTC."""

    end: float
    """The window's end; an event here is the next window's."""

    step_minutes: int
    """The step asked, minutes."""

    sun: BodySky
    moon: BodySky


@dataclass(frozen=True)
class DaySkies:
    """Each day's sky, in the days' order.

    >>> # almanac = ctx.almanac.of(..., sky=True, sky_step_minutes=10)
    >>> # noon = [p for p in almanac.sky.value[0].sun.track if p.kind == "TRANSIT"]
    """

    value: Tuple[DaySky, ...]
    provenance: Provenance
    """The days' own provenance with the window's reading named, and the
    hash of `value`."""


@dataclass(frozen=True)
class EclipseMoment:
    """One moment of an eclipse at the place: when, and the body's
    topocentric geometric altitude there."""

    at: float
    """A UT1 Julian day."""

    altitude_deg: float
    """The eclipsed body's centre above the horizon, before refraction."""


@dataclass(frozen=True)
class EclipseSeen:
    """The stretch of an eclipse the place sees, the body above its
    horizon; spelled `from_` because `from` is a keyword."""

    from_: float
    """A UT1 Julian day."""

    to: float
    """A UT1 Julian day."""


SeenAt = Literal["MAXIMUM", "RISING", "SETTING", "RISING_PAST_LIMIT", "SETTING_PAST_LIMIT", "NOT_SEEN"]
"""Where the largest phase a place sees falls: at the maximum, where the
body rises after it or sets before it (the `_PAST_LIMIT` pair against a
custom altitude), or nowhere."""


@dataclass(frozen=True)
class SolarSeenMaximum:
    """The largest phase of a solar eclipse the place sees: the maximum
    when the Sun is up at it, else where it rises or sets. `moment` and
    the magnitudes are `None` exactly when nothing is seen."""

    why: SeenAt
    moment: Optional[EclipseMoment]
    """When, with the Sun's topocentric geometric altitude."""

    magnitude: Optional[float]
    obscuration: Optional[float]


@dataclass(frozen=True)
class LunarSeenMaximum:
    """The largest phase of a lunar eclipse the place sees: the greatest
    eclipse when the Moon is up at it, else where it rises or sets.
    `moment` and the magnitudes are `None` exactly when nothing is seen."""

    why: SeenAt
    moment: Optional[EclipseMoment]
    """When, with the Moon's topocentric geometric altitude."""

    umbral_magnitude: Optional[float]
    """Negative while the Moon is clear of the umbra."""

    penumbral_magnitude: Optional[float]


@dataclass(frozen=True)
class LunarContacts:
    """A lunar eclipse's contacts with the penumbra and umbra, UT1 Julian
    days; an umbral contact the eclipse never reaches is `None`."""

    p1: float
    u1: Optional[float]
    u2: Optional[float]
    u3: Optional[float]
    u4: Optional[float]
    p4: float


@dataclass(frozen=True)
class LunarEclipse:
    """A lunar eclipse: its kind, gamma, magnitudes and contacts under a
    rule for the Earth's shadow."""

    greatest: float
    """The greatest eclipse, a UT1 Julian day."""

    kind: LunarEclipseKind
    gamma: float
    """The Moon's centre from the shadow's axis at the greatest eclipse, in
    Earth radii, positive when the Moon passes north of it."""

    umbral_magnitude: float
    """Negative for a penumbral eclipse, 1 or more for a total one."""

    penumbral_magnitude: float
    contacts: LunarContacts
    shadow: Literal["DANJON", "CHAUVENET"]
    """The rule that sized the shadow, `panchanga.eclipse_shadow`."""


@dataclass(frozen=True)
class EclipsePoint:
    """Where on the Earth a solar eclipse is greatest, in degrees."""

    latitude: float
    longitude: float


@dataclass(frozen=True)
class SolarEclipse:
    """A solar eclipse: its kind at greatest, gamma, magnitude and where on
    the Earth it is greatest."""

    greatest: float
    """The greatest eclipse, a UT1 Julian day."""

    kind: SolarEclipseKind
    gamma: float
    magnitude: float
    point: EclipsePoint


@dataclass(frozen=True)
class LunarEclipseView:
    """A lunar eclipse at the place: each contact with the Moon's altitude,
    and the stretch seen, or `None` when the Moon was down throughout."""

    p1: EclipseMoment
    u1: Optional[EclipseMoment]
    u2: Optional[EclipseMoment]
    greatest: EclipseMoment
    u3: Optional[EclipseMoment]
    u4: Optional[EclipseMoment]
    p4: EclipseMoment
    seen: Optional[EclipseSeen]
    umbral_seen: Optional[EclipseSeen]
    """The stretch of the umbral phase seen, the part the eye sees, or
    `None` (always for a penumbral eclipse)."""

    seen_maximum: LunarSeenMaximum
    """The largest phase the place sees."""


@dataclass(frozen=True)
class SolarEclipseView:
    """A solar eclipse at the place: its own contacts, maximum and
    magnitude, and the stretch seen, or `None` when the Sun was down
    throughout."""

    kind: SolarEclipseKind
    """What the place sees at its maximum: never `HYBRID`."""

    magnitude: float
    """The fraction of the Sun's diameter covered at the maximum, even
    below the horizon."""

    obscuration: float
    """The fraction of the Sun's disc covered at the maximum."""

    first: EclipseMoment
    second: Optional[EclipseMoment]
    third: Optional[EclipseMoment]
    fourth: EclipseMoment
    maximum: EclipseMoment
    seen: Optional[EclipseSeen]
    seen_maximum: SolarSeenMaximum
    """The largest phase the place sees."""


@dataclass(frozen=True)
class LunarEclipseHere:
    """A lunar eclipse and how the place sees it."""

    eclipse: LunarEclipse
    here: LunarEclipseView
    vedha: Optional[EclipseSeen]
    """The vedha, the sutak, under ``panchanga.eclipse_vedha``: from when
    food is given up to the eclipse's end as seen; `None` where the place
    does not see it."""


@dataclass(frozen=True)
class SolarEclipseHere:
    """A solar eclipse and how the place sees it, `None` where the
    penumbra never reaches."""

    eclipse: SolarEclipse
    here: Optional[SolarEclipseView]
    vedha: Optional[EclipseSeen]
    """The vedha, the sutak, as a lunar eclipse's; `None` where the place
    does not see it."""


@dataclass(frozen=True)
class EclipsesFound:
    """The eclipses whose greatest moment falls in an almanac's days, each
    kind in order."""

    lunar: Tuple[LunarEclipseHere, ...]
    solar: Tuple[SolarEclipseHere, ...]


@dataclass(frozen=True)
class Eclipses:
    """The eclipses an almanac's days hold (`03-design/eclipses.md`).

    >>> # almanac = ctx.almanac.of(..., eclipses=True)
    >>> # seen = [e for e in almanac.eclipses.value.lunar if e.here.seen]
    """

    value: EclipsesFound
    provenance: Provenance
    """What computed them, the window searched among its conventions, and
    the hash of `value`."""


@dataclass(frozen=True)
class GocharReference:
    """What a gochar reading counted its houses from, and that point's sign."""

    from_: GocharFrom
    """The natal Moon (v. 1) or, asked, the lagna (C139); `from_` because
    `from` is a keyword."""

    sign: Rashi
    """Its sign."""


@dataclass(frozen=True)
class GocharRules:
    """The readings of the nodes a transit was judged under, the settings'
    `gochar` group."""

    node_vedha: NodeVedha
    """The nodes' vedha (C136)."""

    node_obstruction: NodeObstruction
    """Whom the nodes obstruct (C137, C140)."""

    ashtakavarga_good_from: AshtakavargaGoodFrom
    """How many bindus make a transit good by the Ashtakavarga (C141)."""


@dataclass(frozen=True)
class Kakshya:
    """The eighth of a sign a transit stands in, 3°45' each (Phaladeepika ch.
    23 v. 16), and its lord in the orbits' order (vv. 18 and 19)."""

    index: int
    """Which eighth, 1 to 8."""

    lord: KakshyaLord


@dataclass(frozen=True)
class AshtakavargaTransit:
    """One graha's transit judged by the natal Ashtakavarga."""

    graha: Graha
    bindus: int
    """The bindus its own Ashtakavarga put in the sign it transits, 0 to 8
    (v. 11), unreduced."""

    good: bool
    """Whether they reach `gochar.ashtakavarga_good_from`."""

    kakshya: Kakshya
    kakshya_bindu: bool
    """Whether that eighth's lord gave a bindu there, so that a bindu bears
    its fruit now."""

    sarva: int
    """The sign's sarvashtakavarga."""

    sarva_standing: SarvaStanding
    """Where it stands against 28 (v. 20)."""


@dataclass(frozen=True)
class Transit:
    """A graha in transit: the sign it stands in and its degrees within it."""

    sign: Rashi
    degrees: float
    """Degrees within the sign, 0 to 30."""


@dataclass(frozen=True)
class GrahaGochar:
    """One graha's transit, read from the reference sign."""

    graha: Graha
    transit: Transit
    house: int
    """Its house from the reference sign, 1 to 12."""

    good_house: bool
    """Whether v. 2 makes a transit of this house good."""

    vedha_house: Optional[int]
    """The house whose occupant obstructs it (vv. 3 to 8); `None` where
    nothing can."""

    obstructed_by: Tuple[Graha, ...]
    """The grahas standing in the vedha house that obstruct it, the verses'
    exemptions left out, in id order."""

    verdict: GocharVerdict
    fruition: Fruition
    """The decanate in which its transit bears fruit (v. 25)."""

    fruitful_now: bool
    """Whether it stands in that decanate now."""


@dataclass(frozen=True)
class GocharReading:
    """Every graha's transit at one instant, read from the natal chart.

    >>> # chart = ctx.chart.found(..., gochar={"instants": [2460676.5]})
    >>> # good = [g.graha for g in chart.gochar[0].grahas if g.verdict is GocharVerdict.GOOD]
    """

    instant: float
    """The instant, a UTC Julian day."""

    reference: GocharReference
    rules: GocharRules
    grahas: Tuple[GrahaGochar, ...]
    """Each graha's, the Sun to Ketu."""

    ashtakavarga: Optional[Tuple[AshtakavargaTransit, ...]]
    """The seven judged by the natal Ashtakavarga, Sun to Saturn; `None`
    unless `ashtakavarga` asked."""


RashifalRequest = TypedDict(
    "RashifalRequest",
    {
        "first": Required[CalendarDate],
        "last": CalendarDate,
        "place": Required[Observer],
        "utcOffsetSeconds": int,
        "zone": ZoneSpec,
        "snapshot": Mapping[str, Any],
        "events": Sequence[Union[Graha, str]],
        "spells": Sequence[int],
    },
    total=False,
)
"""A period of civil days at a place, to read for each of the twelve signs
(`03-design/rashifal.md`): `first` and `last` (the first when left out) in
the first's calendar, `place`, `utcOffsetSeconds` or a `zone` (each day
on the zone's offset then); optionally `snapshot`,
`{"at": "SUNRISE"}` by default or `{"at": "CLOCK", "hour": 6, "minute": 0}`
(C358), `events`, the grahas whose ingresses and stations are reported
(every one but the Moon by default, C360), and `spells`, Saturn's smaller
spells (the 4th and 8th by default, C149).

>>> # week: RashifalRequest = {"first": first, "place": place, "utcOffsetSeconds": 20700}
"""


@dataclass(frozen=True)
class SaturnStanding:
    """Saturn's house from a sign, its Sade Sati phase there, and whether the
    house is one of the smaller spells."""

    house: int
    sade_sati: Optional[str]
    """`"RISING"` (the 12th), `"PEAK"` (the 1st) or `"SETTING"` (the 2nd);
    `None` outside Sade Sati."""

    spell: bool


@dataclass(frozen=True)
class RashifalEvent:
    """One event of a period, counted from a sign."""

    hit: Hit
    sign: Rashi
    """The sign it happened in: the one entered, or the one a station stood
    in."""

    house: int
    """That sign's house from the reading's sign, 1 to 12."""

    good_house: bool
    """Whether v. 2 makes the graha's transit of that house good."""


@dataclass(frozen=True)
class PeriodEvent:
    """One event of a period, the sign it happened in uncounted."""

    hit: Hit
    sign: Rashi
    """The sign it happened in: the one entered, or the one a station stood
    in."""


@dataclass(frozen=True)
class RashiReading:
    """One sign's reading of a period, the sign taken as a reader's janma
    rashi."""

    rashi: Rashi
    gochar: GocharReading
    """Phaladeepika ch. 26's gochar from it at the period's instant."""

    saturn: SaturnStanding
    events: Tuple[RashifalEvent, ...]
    """Every event of the period, in time order, counted from it."""

    holds: Tuple[bool, ...]
    """Whether each graha, the Sun to Ketu, keeps its sign through the whole
    period, so its verdict is the period's; false when it changes sign
    within it, or may, and the verdict is the snapshot's alone."""


@dataclass(frozen=True)
class RashifalPanchanga:
    """What the baseline's score reads of the reference day's panchanga at
    sunrise."""

    tithi: Tithi
    yoga: Yoga
    muhurta_yogas: int


@dataclass(frozen=True)
class RashifalPeriod:
    """One period read for each of the twelve signs."""

    first: CalendarDate
    last: CalendarDate
    reference: CalendarDate
    """The day it is read at, the middle one (C359)."""

    instant: float
    """The instant it is read at, a UTC Julian day (C358)."""

    transits: Tuple[Transit, ...]
    """Each graha's sign and degrees then, the Sun to Ketu."""

    retrograde: Tuple[bool, ...]
    """Whether each was moving backwards then, the Sun to Ketu."""

    panchanga: RashifalPanchanga
    readings: Tuple[RashiReading, ...]
    """Each sign's reading, Aries to Pisces, its events those the request
    asked to be reported."""

    scored: Tuple[PeriodEvent, ...] = ()
    """The period's events a score counts: every graha's but the Moon's,
    whatever the request asked to be reported, so that asking to hear of an
    event never moves a score (C2331)."""


@dataclass(frozen=True)
class KeyInfluence:
    """A graha the baseline's score names, with its house and verdict."""

    graha: Graha
    house: int
    verdict: GocharVerdict


@dataclass(frozen=True)
class LuckyElements:
    """A sign lord's lucky elements, as the baseline engine gives them."""

    colour: Colour
    number: int
    day: Vara
    direction: Direction


@dataclass(frozen=True)
class BaselineScore:
    """The baseline engine's score of one sign's reading, `BASELINE` and
    unsourced (C361)."""

    overall: int
    """0 to 100."""

    band: ScoreBand
    """The band `overall` falls in under the context's
    `rashifal.score_bands`, 75, 50 and 30 by default (SR-124)."""

    areas: Tuple[Tuple[LifeArea, int], ...]
    """The eight life areas and their scores, each 0 to 100, in the
    baseline's order (`LifeArea.OVERALL` first)."""

    key_influences: Tuple[KeyInfluence, ...]
    lucky: LuckyElements


ReadingHedge = Literal["FIRM", "LIKELY", "POSSIBLE", "MAY"]
"""How firmly a reading item is said, from its facts; nothing is certain."""

ReadingArea = Literal["WORK", "MONEY", "LOVE_FAMILY", "HEALTH"]
"""The four areas a reader sees, read from the baseline's life areas."""

ReadingFrame = Literal[
    "WHOLE", "BEFORE_MOON", "AFTER_MOON", "START", "MIDDLE", "END", "FIRST_HALF", "SECOND_HALF",
    "SLOW", "QUARTER1", "QUARTER2", "QUARTER3", "QUARTER4",
]
"""Where in the period a part of the reading falls."""


@dataclass(frozen=True)
class ReadingFact:
    """A fact a reading item rests on, as an index into the answer that
    carries it (`03-design/rashifal-reading.md`)."""

    fact: Literal["TRANSIT", "SATURN", "EVENT", "INFLUENCE", "BAND", "AREA_BAND", "DAY", "MOON_TURN", "LUCKY", "SYLLABLES"]
    graha: Optional[Graha] = None
    """A `TRANSIT`'s graha."""
    index: Optional[int] = None
    """An `EVENT`'s, an `INFLUENCE`'s or a `DAY`'s index."""
    area: Optional[ReadingArea] = None
    """An `AREA_BAND`'s area."""


@dataclass(frozen=True)
class ReadingItem:
    """One thing a reading says: an intent a reading pack words, its slots,
    how firmly, and the facts it rests on. `sdk.intl.render(item.intent,
    item.params)` says it: the params carry the item's `hedge` and its
    `variant`, the seeded number a pack reads as one of its wordings."""

    intent: str
    params: Dict[str, Any]
    hedge: ReadingHedge
    caution: bool
    rests_on: Tuple[ReadingFact, ...]


@dataclass(frozen=True)
class ReadingPart:
    """A part of the reading: where it falls and what it says, in order."""

    frame: ReadingFrame
    items: Tuple[ReadingItem, ...]


@dataclass(frozen=True)
class AreaReading:
    """One area as a page shows it: its score, band and note."""

    area: ReadingArea
    score: int
    band: ScoreBand
    note: ReadingItem


@dataclass(frozen=True)
class ReadingPlan:
    """A sign's period in the reading voice (SR-152): a headline, the
    reading part by part, the why, the four areas, the week's best day, the
    lucky items and the sign's nine name syllables in IAST."""

    rashi: Rashi
    period: Literal["DAILY", "WEEKLY", "MONTHLY", "YEARLY"]
    headline: ReadingItem
    parts: Tuple[ReadingPart, ...]
    why: Tuple[ReadingItem, ...]
    areas: Tuple[AreaReading, ...]
    best_day: Optional[int]
    """A week's best day as an index into its days, when one day leads."""
    lucky: LuckyElements
    syllables: Tuple[str, ...]


@dataclass(frozen=True)
class RashifalAnswer:
    """One period's answer: the reading, the baseline's twelve scores and
    the twelve plans and readings when asked."""

    period: RashifalPeriod
    baseline: Optional[Tuple[BaselineScore, ...]]
    """Aries to Pisces; `None` unless a baseline period was asked."""
    plans: "Optional[Tuple[List[PlanItem], ...]]"
    """Each sign's reading in words, Aries to Pisces; `None` unless `plans`
    was asked."""
    readings: Optional[Tuple[ReadingPlan, ...]]
    """Each sign in the reading voice, Aries to Pisces; `None` unless
    `readings` was asked."""


@dataclass(frozen=True)
class RashifalSealed(RashifalAnswer):
    """One period's answer as `rashifal` hands it out, with what sealed it."""

    provenance: Provenance
    """What computed it, and under what; `input_hash` seals the request."""


@dataclass(frozen=True)
class RashifalAnswers:
    """Many periods' answers, in the requests' order, under one provenance."""

    value: Tuple[RashifalAnswer, ...]
    provenance: Provenance
    """What computed them, and under what; `input_hash` seals the request."""


@dataclass(frozen=True)
class MundaneIngress:
    """The ingress a lunation precedes."""

    kind: MundaneKind
    instant: float


@dataclass(frozen=True)
class MundaneChart:
    """A mundane moment and the chart cast for it."""

    kind: MundaneKind
    instant: float
    """The moment, a Julian day (UTC)."""
    ingress: Optional[MundaneIngress]
    solar_eclipse: Optional[SolarEclipseKind]
    lunar_eclipse: Optional[LunarEclipseKind]
    name: Optional[str]
    source: Optional[str]
    chart: "Chart"
    provenance: Provenance


@dataclass(frozen=True)
class RelocatedChart:
    """One place's angles and houses at the chart's instant."""

    latitude_deg: float
    longitude_deg: float
    altitude_m: float
    ascendant_deg: float
    midheaven_deg: float
    cusps_deg: Tuple[float, ...]
    house_system: HouseSystem


@dataclass(frozen=True)
class Relocation:
    """A chart's instant recast at each place asked."""

    instant: float
    obliquity_deg: float
    places: Tuple[RelocatedChart, ...]
    provenance: Provenance


@dataclass(frozen=True)
class AstroLine:
    """One body's line on one angle (`MC`, `IC`, `ASC` or `DSC`)."""

    body: Graha
    angle: str
    points: Tuple[Tuple[float, float], ...]
    """`(longitude_deg, latitude_deg)`, south to north."""
    polar_limit_deg: Optional[float]


@dataclass(frozen=True)
class Astrocartography:
    """The lines at an instant, and what they were drawn under."""

    instant: float
    projection: str
    step_deg: float
    latitude_limit_deg: float
    tolerance_deg: float
    greenwich_ramc_deg: float
    obliquity_deg: float
    lines: Tuple[AstroLine, ...]
    provenance: Provenance


@dataclass(frozen=True)
class Karakamsha:
    """A chart's karakamsha: the Atmakaraka's navamsha sign (BPHS ch. 33 v. 1)."""

    atmakaraka: Graha
    """The Atmakaraka, under `jaimini.chara_karakas`."""

    sign: Rashi
    """The karakamsha, the Atmakaraka's navamsha sign."""

    in_rasi: Tuple[int, ...]
    """Each graha's house from it in the rasi chart, 1 to 12, the Sun to Ketu."""

    in_navamsha: Tuple[int, ...]
    """Each graha's house from it in the navamsha, 1 to 12, the Sun to Ketu
    (C130)."""


@dataclass(frozen=True)
class Brahma:
    """A chart's Brahma graha, and how it was found (BPHS ch. 46 vv. 170 to 173)."""

    rule: BrahmaRule
    """The rule it was sought under, `jaimini.brahma`."""

    counted_from: Rashi
    """The stronger of the lagna and the 7th, which the rule counts from."""

    qualified: Tuple[Graha, ...]
    """The planets that met the rule's marks, in id order."""

    graha: Optional[Graha]
    """The Brahma graha; `None` where the rule finds none."""

    passed_from: Optional[Graha]
    """Saturn or the node that passed Brahma-hood to the planet in the 6th
    from it (C127)."""

    none: Optional[BrahmaOutcome]
    """Why there is none; `None` when there is one, and never `FOUND`."""


@dataclass(frozen=True)
class SthiraKaraka:
    """One sthira karaka of a chart (BPHS ch. 32 vv. 18 to 20;
    `03-design/jaimini-significators.md` §7)."""

    signification: Signification
    """What it signifies."""

    candidates: Tuple[Graha, ...]
    """The grahas the verse names for it, in id order: one, or the pair the
    stronger is taken of."""

    graha: Graha
    """The karaka."""

    chosen_by: ChosenBy
    """How it was chosen (C408, C409)."""


@dataclass(frozen=True)
class KarakaBhava:
    """One karaka bhava of a chart (BPHS ch. 32 vv. 22 to 24): a house
    counted from a graha's sign, whole signs in the rasi chart."""

    graha: Graha
    """The graha counted from."""

    house: int
    """The house counted from its sign, 1 to 12."""

    signification: Signification
    """What that house shows."""

    sign: Rashi
    """The sign it falls in."""


@dataclass(frozen=True)
class JaiminiReading:
    """A chart's Jaimini significators, read under the settings' `jaimini` group.

    >>> # chart = ctx.chart.found(..., jaimini=True)
    >>> # brahma = chart.jaimini.brahma
    >>> # reason = brahma.none if brahma.graha is None else None
    """

    karakamsha: Karakamsha
    """The karakamsha, with every graha's house from it in both charts."""

    brahma: Brahma
    """The Brahma graha, or why there is none."""

    graha_arudhas: Tuple[Optional[Rashi], ...]
    """Each graha's arudha, the Sun to Ketu (BPHS ch. 29 vv. 6 and 7), under
    `jaimini.graha_arudha_exception`; `None` for a node that owns no sign
    under `jaimini.node_co_lordship`."""

    sthira_karakas: Tuple[SthiraKaraka, ...]
    """The sthira karakas, ten in the table's order: the father's and the
    mother's the stronger of their pair, and `chosen_by` says how.

    >>> # father = next(k for k in chart.jaimini.sthira_karakas if k.signification is Signification.FATHER)
    """

    karaka_bhavas: Tuple[KarakaBhava, ...]
    """The karaka bhavas, seven: each house counted from its graha and the
    sign it falls in."""


@dataclass(frozen=True)
class DashaPhalaReading:
    """A chart's dasha phala, read under `dasha.shanta_sign`.

    >>> # chart = ctx.chart.found(..., dasha_phala=True)
    >>> # saturn = next(g for g in chart.dasha_phala.grahas if g.graha is Graha.SATURN)
    """

    grahas: Tuple[GrahaDashaPhala, ...]
    """Each graha's, Sun to Ketu."""


@dataclass(frozen=True)
class VaiseshikamsaStanding:
    """A graha's standing in one scheme of vargas."""

    good_vargas: int
    """How many of the scheme's vargas are good for it."""

    name: Optional[Vaiseshikamsa]
    """The name that count earns, from two good vargas; None below."""


@dataclass(frozen=True)
class GrahaVaiseshikamsa:
    """One graha's Vaiseshikamsa (BPHS ch. 6 vv. 42 to 53)."""

    graha: Graha
    """Which graha, Sun to Saturn."""

    shadvarga: VaiseshikamsaStanding
    """Over the six vargas."""

    saptavarga: VaiseshikamsaStanding
    """Over the seven."""

    dashavarga: VaiseshikamsaStanding
    """Over the ten."""

    shodashavarga: VaiseshikamsaStanding
    """Over the sixteen."""

    impaired: bool
    """Whether it is combust, defeated in war or in Shayana, its names then not auspicious."""


@dataclass(frozen=True)
class VaiseshikamsaReading:
    """A chart's Vaiseshikamsa."""

    grahas: Tuple[GrahaVaiseshikamsa, ...]
    """Each graha's, Sun to Saturn."""


@dataclass(frozen=True)
class GrahaVimshopaka:
    """One graha's Vimshopaka, each score out of 20."""

    graha: Graha
    """Which graha, Sun to Saturn."""

    shadvarga: float
    """Over the six vargas."""

    saptavarga: float
    """Over the seven."""

    dashavarga: float
    """Over the ten."""

    shodashavarga: float
    """Over the sixteen."""


@dataclass(frozen=True)
class Vimshopaka:
    """A chart's Vimshopaka: each graha's strength across the divisional
    charts under the four schemes (`03-design/vimshopaka-measured.md`)."""

    scoring: VimshopakaScoring
    """How each varga was scored."""

    grahas: Tuple[GrahaVimshopaka, ...]
    """Each graha's, Sun to Saturn."""


@dataclass(frozen=True)
class Ashtakavarga:
    """A chart's Ashtakavarga: each graha's, the sarvashtakavarga, and their
    reductions and pindas (`03-design/ashtakavarga-measured.md`)."""

    shodhana: Shodhana
    """Where the reductions and pindas were made."""

    ekadhipatya: Ekadhipatya
    """How a co-ruled sign beside an occupied one was reduced."""

    grahas: Tuple[GrahaAshtakavarga, ...]
    """Each graha's, Sun to Saturn."""

    sarva: Tuple[int, ...]
    """The seven grahas' bindus by sign, 337 in all."""

    trikona: Tuple[int, ...]
    """The sum after the trine reduction."""

    reduced: Tuple[int, ...]
    """The sum after both reductions."""


@dataclass(frozen=True)
class DashaPeriod:
    """One period of a dasha."""

    path: str
    """Its place at each level from the mahadasha down, joined by `/`:
    `2/5/3`."""

    level: int
    """How deep: 1 for a mahadasha."""

    sign: Optional[Rashi]
    """The sign it is the period of, in a sign-based dasha; None otherwise."""

    lord: Graha
    """Its lord."""

    span: Interval
    """When it runs."""


@dataclass(frozen=True)
class WrittenBalance:
    """A balance written as a reader writes it."""

    years: int
    """Whole years of the year length."""

    months: int
    """Whole months of a twelfth of it."""

    days: int
    """Whole days."""

    hours: int
    """Hours."""

    minutes: int
    """Minutes, rounded."""


@dataclass(frozen=True)
class DashaBalance:
    """What remained of a dasha's first period at birth."""

    method: Balance
    """How it was measured."""

    remaining: float
    """The fraction still to run, 0 to 1."""

    days: float
    """That fraction of the first lord's years, in days."""

    written: WrittenBalance
    """The same in years, months, days, hours and minutes."""


@dataclass(frozen=True)
class Dasha:
    """A dasha of a founded chart: its periods, and for a nakshatra-seeded one
    its seed and balance at birth. A sign-based dasha has neither, and its
    periods name their signs."""

    system: Union[DashaSystem, str]
    """Which system: a `DashaSystem`, or a registered one by its full key
    (`"dasha_system.ACME_SAPTAKA"`)."""

    seed: Optional[Nakshatra]
    """The nakshatra the Moon stood in, which seeds it; None for a sign-based
    dasha."""

    first_lord: Graha
    """The lord it starts with."""

    overflow: bool
    """Whether the seed lay outside a conditional system's nakshatras."""

    balance: Optional[DashaBalance]
    """What remained of the first period at birth; None for a sign-based
    dasha, whose first period runs whole from birth."""

    moon_span: Optional[Interval]
    """The Moon's stay in its nakshatra, when the balance read one."""

    depth: int
    """How many levels the periods go down."""

    periods: Tuple[DashaPeriod, ...]
    """Every period of the birth cycle to `depth`, depth first in time
    order: a mahadasha, then its antardashas and theirs, then the next."""

    def at(self, jd: float) -> list[DashaPeriod]:
        """The periods running at a Julian day (UTC), from the mahadasha
        down to `depth`; empty before birth and past the end of the cycle."""
        return _chain_at(self.periods, jd)


def _chain_at(periods: Sequence[DashaPeriod], jd: float) -> list[DashaPeriod]:
    """The periods running at a Julian day (UTC), from the mahadasha down.

    Depth first order means a period's children follow it, so one walk
    that takes the next level's running period finds the chain.
    """
    chain: list[DashaPeriod] = []
    for period in periods:
        if period.level == len(chain) + 1 and period.span.from_jd <= jd < period.span.to_jd:
            chain.append(period)
    return chain


def _periods(cells: Any, start: int, count: int, signed: Callable[[int], bool]) -> Tuple[DashaPeriod, ...]:
    """A dasha's periods from a period section — the births'
    `dasha_periods` or the years' `year_dasha_periods`, which share a
    layout — so a period is decoded in one place.

    A period's path is its index below the nearest earlier period one level
    up, so it is rebuilt by truncating the path to the level before it.
    """
    periods: list[DashaPeriod] = []
    path: list[str] = []
    for i in range(start, start + count):
        level = cells.level[i]
        del path[level - 1 :]
        path.append(str(cells.index[i]))
        periods.append(
            DashaPeriod(
                path="/".join(path),
                level=level,
                sign=Rashi(cells.sign[i]) if signed(i) else None,
                lord=Graha(cells.lord[i]),
                span=Interval(from_jd=cells.from_jd[i], to_jd=cells.to_jd[i]),
            )
        )
    return tuple(periods)


@dataclass(frozen=True)
class AnnualDashaShare:
    """One lord of the ring a year's dasha runs round."""

    lord: Graha
    """Its lord: the graha, or the sign's lord when the share is a sign's."""

    sign: Optional[Rashi]
    """The sign, when the share is one's: the Patyayini's lagna; None for a
    planet's."""

    weight: float
    """Its weight, of which a lord's share of the year is its weight over
    the ring's: a nakshatra year's lord's natal years, or a Patyayini
    share's patyamsha in nanoarcseconds. 0 for a lord that runs for no
    time."""


@dataclass(frozen=True)
class DashaRing:
    """The lords a year's dasha runs round, and where it opens."""

    shares: Tuple[AnnualDashaShare, ...]
    """In the order the ring runs."""

    first: int
    """The place in `shares` the year opens with, from 0."""

    remaining: Optional[float]
    """How much of the first lord's share was still to run at the return, 0
    to 1, the rest closing the year; None when it runs whole from the
    return: the Patyayini, and a `"WHOLE"` balance."""


@dataclass(frozen=True)
class AnnualDasha:
    """One annual dasha of a year: its ring, the year it divides, and its
    periods (`03-design/annual-dashas.md`)."""

    system: DashaSystem
    """Which of the three: `PATYAYINI`, `MUDDA` or `VARSHA_YOGINI`."""

    seed: Optional[Nakshatra]
    """The birth Moon's nakshatra, which seeds a nakshatra year; None for
    the Patyayini."""

    ring: DashaRing
    """The lords the year runs round."""

    year: Interval
    """The year: from its return to where the clock closes it, under the
    default clock the next return."""

    periods: Tuple[DashaPeriod, ...]
    """Every period to the rules' depth, depth first in time order; a
    period that runs for no time is not listed."""

    @property
    def first_lord(self) -> Graha:
        """The lord the year opens with."""
        return self.ring.shares[self.ring.first].lord

    def at(self, jd: float) -> list[DashaPeriod]:
        """The periods running at a Julian day (UTC), from the mahadasha
        down; empty outside the year."""
        return _chain_at(self.periods, jd)


@dataclass(frozen=True)
class VargaPlacement:
    """Where one body stands in a divisional chart."""

    rashi: Rashi
    """The sign the body stands in, in the rashi chart."""

    part: int
    """Which part of that sign it falls in, counted from zero."""

    sign: Rashi
    """The sign the divisional chart puts it in."""

    @property
    def keeps_its_sign(self) -> bool:
        """Whether the divisional chart leaves the body where it was.

        In the navamsha this is **vargottama**, the term the texts use;
        in another chart it is the same fact without the name.
        """
        return self.sign == self.rashi


@dataclass(frozen=True)
class PlacedInVarga:
    """Where one graha stands in a divisional chart."""

    graha: Graha
    """Which graha."""

    at: VargaPlacement
    """Where it stands."""


@dataclass(frozen=True)
class VargaChart:
    """One divisional chart of one founded moment."""

    varga: Varga
    """Which divisional chart."""

    lagna: VargaPlacement
    """Where the lagna falls in it."""

    grahas: list[PlacedInVarga]
    """Every graha, in the order the foundation carries them."""


@dataclass(frozen=True)
class PlacedGraha:
    """One graha of a chart, read out of the batch's columns."""

    graha: Graha
    """Which graha."""

    longitude_deg: float
    """Its longitude in the chart's zodiac, degrees."""

    tropical_deg: float
    """Its tropical longitude, degrees."""

    latitude_deg: float
    """Its ecliptic latitude, degrees."""

    distance_au: float
    """Its distance, astronomical units."""

    speed_deg_per_day: float
    """Its longitude speed, degrees per day."""

    house: Placement
    """The bhava for "which house is it in"."""

    placement: Placement
    """The bhava of the chart's chalit, which is a different question."""

    @property
    def retrograde(self) -> bool:
        """Whether its longitude speed is negative."""
        return self.speed_deg_per_day < 0


@dataclass(frozen=True)
class LilithPosition:
    """The Black Moon Lilith of a chart, placed as the grahas are
    (`03-design/lilith.md`): the mean apogee is a direction on the
    ecliptic, its latitude zero to rounding and its distance zero, and the
    osculating one's are the osculating orbit's.
    """

    apogee: Lilith
    """Which lunar apogee the request named: never `Lilith.NONE`."""

    longitude_deg: float
    """Its longitude in the chart's zodiac, degrees."""

    tropical_deg: float
    """Its tropical longitude, degrees."""

    latitude_deg: float
    """Its ecliptic latitude, degrees."""

    distance_au: float
    """Its distance, astronomical units."""

    speed_deg_per_day: float
    """Its longitude speed, degrees per day."""

    house: Placement
    """The bhava for "which house is it in"."""

    placement: Placement
    """The bhava of the chart's chalit, which is a different question."""

    @property
    def retrograde(self) -> bool:
        """Whether its longitude speed is negative."""
        return self.speed_deg_per_day < 0


@dataclass(frozen=True)
class Bhava:
    """One of the twelve bhavas."""

    madhya_deg: float
    """The bhava's centre, degrees."""

    sandhi_deg: float
    """The bhava's opening cusp, degrees."""


@dataclass(frozen=True)
class UnitPoint:
    """A point in a drawing's unit square, y downwards."""

    x: float
    """From the left edge, 0 to 1."""

    y: float
    """From the top edge, 0 to 1."""


@dataclass(frozen=True)
class LineSegment:
    """A straight line to a point."""

    to: UnitPoint
    """Where the line ends."""


@dataclass(frozen=True)
class QuadSegment:
    """A quadratic curve to a point, pulled towards its control."""

    control: UnitPoint
    """The control point."""

    to: UnitPoint
    """Where the curve ends."""


@dataclass(frozen=True)
class ArcSegment:
    """A circular arc about a centre to a point the same distance from it."""

    centre: UnitPoint
    """The circle's centre."""

    clockwise: bool
    """Which way the arc runs, as a reader sees it."""

    to: UnitPoint
    """Where the arc ends."""


Segment = Union[LineSegment, QuadSegment, ArcSegment]
"""One step of an outline, from wherever the previous step ended."""


@dataclass(frozen=True)
class Outline:
    """A closed outline: a start and the steps back to it."""

    start: UnitPoint
    """Where the outline starts."""

    segments: list[Segment]
    """The steps around it."""


@dataclass(frozen=True)
class DrawnCell:
    """One region of a drawn chart."""

    outline: Outline
    """The region's outline in the unit square."""

    sign: Rashi
    """The sign the cell shows; for a house between cusps, its cusp's sign."""

    house: int
    """The house the cell shows, 1 to 12."""

    lagna: bool
    """Whether the lagna stands in this cell."""

    ring: int
    """The ring, innermost 0; a grid's cells are all 0."""

    label: UnitPoint
    """Where the sign or house number is drawn."""

    anchor: UnitPoint
    """Where the cell's bodies are stacked about."""

    bodies: list[str]
    """The bodies in the cell, as catalogue keys (`graha.SUN`)."""


@dataclass(frozen=True)
class LayoutHub:
    """A circle no cell holds, where the chart's name is written."""

    centre: UnitPoint
    """The circle's centre."""

    radius: float
    """Its radius, a fraction of the square's side."""


@dataclass(frozen=True)
class DrawnMark:
    """A body drawn at its own degree on a wheel."""

    body: str
    """The body, as a catalogue key."""

    ring: int
    """The ring it is drawn in."""

    at: UnitPoint
    """Where it is drawn."""

    longitude_deg: float
    """The longitude that put it there, degrees."""


class UnitPointRow(TypedDict):
    """A point in the unit square, as a row spells it."""

    x: float
    y: float


class LayoutHubRow(TypedDict):
    """A grid's hub, as a row spells it: the circle where the chart's name
    is written."""

    centre: UnitPointRow
    radius: float


class SegmentRow(TypedDict, total=False):
    """One step of an outline: `kind` is `LINE`, `QUAD` or `ARC`, with
    `to`, and a `QUAD`'s `control` or an `ARC`'s `centre` and `clockwise`."""

    kind: Literal["LINE", "QUAD", "ARC"]
    to: UnitPointRow
    control: UnitPointRow
    centre: UnitPointRow
    clockwise: bool


class OutlineRow(TypedDict):
    """A closed outline: its start and the steps back to it."""

    start: UnitPointRow
    segments: List[SegmentRow]


class HoldsRow(TypedDict):
    """What a grid cell always carries: `{"kind": "SIGN", "value": "ARIES"}`
    or `{"kind": "HOUSE", "value": 1}`."""

    kind: Literal["SIGN", "HOUSE"]
    value: Union[str, int]


class LayoutCellRow(TypedDict):
    """One region of a grid layout."""

    outline: OutlineRow
    holds: HoldsRow
    label: UnitPointRow
    bodies: UnitPointRow


class LayoutRingRow(TypedDict):
    """One ring of a radial layout."""

    inner: float
    outer: float
    counts_from: Literal["LAGNA", "MOON", "SUN", "CUSPS", "ZODIAC"]


class LayoutShapeRow(TypedDict, total=False):
    """Twelve cells fixed in the row (`kind` `GRID`: `cells`, `frame`, and
    `hub` where the chart's name is written), or rings computed per chart
    (`kind` `RADIAL`: `rings`, `starts_at`); both carry `direction`."""

    kind: Literal["GRID", "RADIAL"]
    cells: List[LayoutCellRow]
    frame: List[OutlineRow]
    hub: LayoutHubRow
    rings: List[LayoutRingRow]
    starts_at: int
    direction: Literal["CLOCKWISE", "ANTICLOCKWISE"]


class _VarshaRequestRequired(TypedDict):
    through: int


class VarshaRequest(_VarshaRequestRequired, total=False):
    """The annual charts a request asks for: how many years, and which
    longitude the Sun returns to (`03-design/annual-chart.md`).

    `reading` is `"SIDEREAL"` (the tradition's, and the default),
    `"TROPICAL"` (the Western solar return, most of a circle of lagna away
    at forty years, so a choice and never a fallback) or `"MEAN"` (a whole
    sidereal year each time, the older arithmetic).

    >>> asked: VarshaRequest = {"reading": "SIDEREAL", "through": 40}
    """

    reading: Literal["SIDEREAL", "TROPICAL", "MEAN"]

    muntha: Literal["SIGN_START", "NATAL_DEGREE"]
    """Where the Muntha stands inside the sign it has reached (crux C107).
    `"SIGN_START"` (the default, and the source's own reading) enters each
    year at the sign's first degree; `"NATAL_DEGREE"` carries the natal
    lagna's degree across. Both give the same sign."""

    place: Union[Literal["birth"], "VarshaPlace"]
    """Where each year's own chart is cast, when you want the charts and not
    only their instants: `"birth"`, or a residence in the parts `found`
    takes. **Absent, none is founded** — the SDK does not choose between the
    birthplace and a residence for you, because the schools differ."""

    varshesha: "VarsheshaRules"
    """The readings the year lord's chain parts on, where authorities
    differ; the source's own by default."""

    matters: Union[Literal["all"], List[int]]
    """The matters each year's sixteen Tajika yogas are judged for:
    `"all"`, or house numbers 1 to 12 in the order you want them answered.
    Fourteen of the sixteen are judgements about the lagnesha and the lord
    of the house asked about, so they answer a matter and not a chart.
    **Needs `place`**; absent, none is judged."""

    yogas: "YogaRules"
    """The readings the sixteen part on, where the source leaves a choice;
    its own by default."""

    sahams: Union[Literal["all"], List[Union["Saham", str]]]
    """The sahams each year's chart is read for: `"all"`, the forty-one in
    the source's order, or `Saham` members (or their keys, `"PUNYA"`) in
    the order you want them answered. **Needs `place`**; absent, none is
    read."""

    saham_rules: "SahamRules"
    """The readings the sahams part on, where the sources differ; the
    source's own by default."""

    saham_strength: "SahamStrengthReadings"
    """The readings a saham's strength parts on; the chapter's by
    default."""

    harsha_rules: "HarshaRules"
    """The Harsha bala's reading of Venus's house of joy."""

    dashas: Union[Literal["all"], List[Union["DashaSystem", str]]]
    """The annual dashas each year is divided by: `"all"`, the three in the
    catalogue's order, or `DashaSystem.PATYAYINI`, `MUDDA` and
    `VARSHA_YOGINI` (or their keys) in the order you want them answered.
    The Sun is read over a year once however many are asked for. **Needs
    `place`**; absent, none is read."""

    dasha_rules: "AnnualDashaRules"
    """The readings the annual dashas part on, where the sources differ;
    theirs by default."""


BalanceMeasure = Literal["SPATIAL", "TEMPORAL"]
"""How a dasha's balance is measured: by the elapsed arc of the seed span,
or by the elapsed time."""


class YearOfDays(TypedDict):
    """A year of so many civil days from the return, keyed as every
    variant is: `{"DAYS": 360}`."""

    DAYS: float


class VarshaPlace(TypedDict):
    """A residence to cast each year's chart for: the observer and clock
    `found` itself takes.

    >>> home: VarshaPlace = {"observer": Observer(latitude_deg=Latitude(28.6139),
    ...     longitude_deg=Longitude(77.209), altitude_m=Altitude(216)),
    ...     "utc_offset_seconds": 19800}
    """

    observer: Observer
    utc_offset_seconds: int


@dataclass(frozen=True)
class OfficeBearers:
    """The annual chart's five office-bearers, one of whom becomes the lord
    of the year."""

    muntha: Graha
    """The lord of the Muntha's sign."""

    janma_lagna: Graha
    """The lord of the birth lagna."""

    varsha_lagna: Graha
    """The lord of the annual lagna."""

    tri_rashi: Graha
    """The annual lagna's triplicity lord for the part of the day."""

    dina_ratri: Graha
    """The lord of the Sun's sign by day, of the Moon's by night."""


@dataclass(frozen=True)
class Bala:
    """A Tajika strength, exact. The boundary carries it as an integer
    count of **sub-sub units**, 3600 to a unit, because two office-bearers
    a sub-sub unit apart decide a year between them."""

    units: int
    """Whole units, at most twenty: the figure a reader compares."""

    sub_units: int
    """The sub-units after those, 0 to 59."""

    sub_sub: int
    """The sub-sub units after those, 0 to 59."""

    total: int
    """The whole of it in sub-sub units: what to compare and sum."""

    def __str__(self) -> str:
        """`14:20:15`, as the sources write one."""
        return f"{self.units:02}:{self.sub_units:02}:{self.sub_sub:02}"


@dataclass(frozen=True)
class YearClaim:
    """One office-bearer's claim on the year's lordship."""

    graha: Graha
    """Whose claim it is."""

    vishwa: Bala
    """Its five-fold strength."""

    portfolios: int
    """How many of the five offices it holds, 1 to 5: the tie-break."""

    aspects_lagna: bool
    """Whether it gives the Tajika aspect to the annual lagna, which it must
    to hold the year."""


@dataclass(frozen=True)
class YearLord:
    """The lord of the year, and the reckoning it came out of."""

    graha: Graha
    """The lord of the year."""

    chosen: VarsheshaChosen
    """Which step of the chain decided it."""

    vishwa: Bala
    """Its five-fold strength."""

    moon_passed_over: bool
    """Whether the Moon led on strength and stepped aside, being "unable to
    govern"."""

    claims: List[YearClaim]
    """Every claimant, strongest first, so the decision can be read rather
    than trusted."""


@dataclass(frozen=True)
class TajikaPair:
    """Two planets of an annual chart, and what they make."""

    faster: Graha
    """The faster of the two by the tradition's ranking."""

    slower: Graha
    """The slower."""

    drishti: TajikaDrishti
    """The aspect between the signs they stand in."""

    yoga: TajikaYoga
    """What they are doing: coming together or drawing apart."""

    orb_deg: float
    """The orb governing them, degrees: the mean of their deeptamshas."""

    apart_deg: float
    """How far apart within their signs, degrees; positive when the faster
    is behind the slower and coming to it."""


@dataclass(frozen=True)
class TajikaBetween:
    """Two planets of an annual chart, and what they make — which may be
    nothing."""

    faster: Graha
    """The faster of the two by the tradition's ranking."""

    slower: Graha
    """The slower."""

    drishti: TajikaDrishti
    """The aspect between the signs they stand in."""

    yoga: Optional[TajikaYoga]
    """What they are doing; `None` when they make neither an Ithasala nor an
    Ishrafa."""

    orb_deg: float
    """The orb governing them, degrees: the mean of their deeptamshas."""

    apart_deg: float
    """How far apart within their signs, degrees; positive when the faster
    is behind the slower and coming to it."""


@dataclass(frozen=True)
class Afflictions:
    """The two lords' afflictions, clause by clause: what made a Rudda or a
    Durapha."""

    lagnesha: List[Affliction]
    """The lagnesha's."""

    karyesha: List[Affliction]
    """The karyesha's."""


@dataclass(frozen=True)
class HeldYearYoga:
    """One of the sixteen holding, with what made it hold."""

    yoga: YearYoga
    """Which of the sixteen."""

    between: Optional[TajikaBetween]
    """The lords' own relation, where that is what made it."""

    through: Optional[Graha]
    """The third planet it turns on, where one does."""

    entering: Optional[Graha]
    """The planet judged on entering the next sign: Gairi-Kamboola's Moon,
    Tambira's lord."""

    legs: Optional[Tuple[TajikaBetween, TajikaBetween]]
    """How the third planet stands to each of the pair, read from the next
    sign for `entering`."""

    afflictions: Optional[Afflictions]
    """The lords' afflictions, where those made it: Rudda and Durapha."""


@dataclass(frozen=True)
class TajikaMatter:
    """The sixteen Tajika yogas for one matter of a year: the question it
    asked as well as the answer, because a list of yogas whose pair a reader
    cannot see is not checkable."""

    house: int
    """The house asked about, 1 to 12, counted from the annual lagna."""

    sign: Rashi
    """The sign that house falls in."""

    lagnesha: Graha
    """The lord of the annual lagna."""

    karyesha: Graha
    """The lord of the house asked about."""

    same_lord: bool
    """One planet is both — always so of the first house — so there is no
    pair to judge."""

    between: Optional[TajikaBetween]
    """How the two lords stand to each other; `None` when they are one."""

    held: List[HeldYearYoga]
    """Every yoga that holds, once for each third planet that makes it."""

    unanswered: List[YearYoga]
    """The yogas this call could not answer for. A yoga absent from `held`
    did not hold **only** if it is not listed here."""

    def holds(self, yoga: YearYoga) -> Optional[bool]:
        """Whether `yoga` holds: `None` where this call could not say, which
        is not the same answer as `False`."""
        if yoga in self.unanswered:
            return None
        return any(one.yoga == yoga for one in self.held)


class PrashnaMoonRules(TypedDict, total=False):
    """How the Moon's weaknesses are read (Samjna Tantra vv. 73–74, C352):
    `kshina`, `DARK_EIGHTH_TO_BRIGHT_EIGHTH` (the gloss's, the default) or
    `DARK_ELEVENTH_TO_NEW_MOON` (its "some say")."""

    kshina: KshinaRule


@dataclass(frozen=True)
class PrashnaClause:
    """One clause of the verdict, naming its verse by `kind` (`LAGNA_RISING`,
    `IN_LAGNA`, `RISING_NAVAMSHA`, `RISING_SHADVARGA`, `ASPECTS_LAGNA`,
    `ASPECTS_MOON` or `KARYA_HOUSE`) and telling `FOR`, `AGAINST` or `BOTH`."""

    kind: str
    graha: Optional[Graha]
    """The graha it is about; `None` for how the lagna rises."""
    favour: str


@dataclass(frozen=True)
class PrashnaVerdict:
    """Whether the matter succeeds: every clause that holds, and
    *Shatpanchashika* I.4's outcome over them (`SUCCEEDS`,
    `WITH_DIFFICULTY` or `FAILS`), never a score (C337)."""

    clauses: Tuple[PrashnaClause, ...]
    outcome: str


@dataclass(frozen=True)
class PrashnaTiming:
    """When the matter comes to pass, and the rule and graha that timed it."""

    rule: str
    graha: Graha
    tie: bool
    """Whether that graha won a tie in strength (C338)."""
    count: int
    multiplier: int
    amount: Optional[int]
    """The time; `None` where the rule gives none."""
    unit: str
    between: Tuple[Graha, ...]
    """The grahas between the lagna and the Moon, under `MOON_DAYS`."""


@dataclass(frozen=True)
class PrashnaMook:
    """What an unspoken question is about: the graha whose house was read,
    the person under `SHATPANCHASHIKA` (`None` otherwise), and the class of
    the thing thought of (`MINERAL`, `ROOT` or `LIVING`)."""

    rule: str
    graha: Graha
    tie: bool
    house: int
    person: Optional[str]
    thought: str


@dataclass(frozen=True)
class AnnualStatesRead:
    """Which of the seven are retrograde and which combust: what Tajika's
    yogas were judged on."""

    retrograde: Tuple[Graha, ...]
    combust: Tuple[Graha, ...]


@dataclass(frozen=True)
class PrashnaLinks(TajikaMatter):
    """A prashna's Tajika links: a year's matter between the lagna lord and
    the asked house's lord, with the states it was judged on."""

    states: Optional[AnnualStatesRead] = None


@dataclass(frozen=True)
class MoonWeakness:
    """The clauses of the Samjna Tantra vv. 73–74 that hold for the Moon, in
    the verses' order, none weighed (C352)."""

    rules: PrashnaMoonRules
    clauses: Tuple[str, ...]


@dataclass(frozen=True)
class TajikaOffices:
    """The offices one graha holds: every clause of the gloss's definition
    it meets (`OWN_SIGN`, `EXALTED`, `OWN_HUDDA`, `OWN_DREKKANA`,
    `OWN_NAVAMSHA`, `DEBILITATED`, `ENEMY_SIGN`), and the office that
    counts (`UTTAMA`, `MADHYAMA`, `SAMA` or `ADHAMA`)."""

    graha: Graha
    held: Tuple[str, ...]
    adhikara: str


@dataclass(frozen=True)
class KamboolaGrade:
    """A Kamboola's grade: the Moon's offices and the pair's (Samjna Tantra
    vv. 36–46). `pair` is the lords' office when they hold the same one,
    `None` when they differ (C372)."""

    rules: OfficeRules
    moon: TajikaOffices
    lagnesha: TajikaOffices
    karyesha: TajikaOffices
    pair: Optional[str]

    def cell(self) -> Optional[Tuple[str, str]]:
        """The cell the gloss names, the Moon's office first and the pair's
        second, when the pair has one."""
        return None if self.pair is None else (self.moon.adhikara, self.pair)


@dataclass(frozen=True)
class PrashnaLink:
    """What the Tajika links say of the matter (Prashna Tantra vv. 14–21):
    `kind` (`DIRECT`, `THROUGH`, `DESTROYED`, `SEPARATED`, `SAME_LORD` or
    `UNLINKED`) and `meaning` under the question's tense (`PROMISED`,
    `FAILS`, `PAST`, `FAILS_OR_PAST` or `UNREAD`)."""

    kind: str
    meaning: str
    yoga: Optional[YearYoga]
    """The yoga that made it: Ithasala, Nakta, Yamaya, Manau or Ishrafa."""
    through: Optional[Graha]
    """The third graha carrying or gathering the light, or the malefic."""
    kamboola: Optional[KamboolaGrade]
    """The Kamboola's grade, when the Moon joins the Ithasala."""
    moonless: Optional[bool]
    """v. 96: whether the Moon looks at neither lord; `None` where the
    rules' `moonScope` does not reach the question."""
    samarasimha: Tuple[str, ...]
    """Samarasimha's conditions that hold, in his order
    (`LORDS_SEE_THEIR_HOUSES`, `KARYESHA_IN_LAGNA_SEES_LAGNESHA`,
    `KARYESHA_ELSEWHERE_SEES_LAGNESHA`, `MOON_SEES_LAGNESHA`)."""


@dataclass(frozen=True)
class GrahaWeakness:
    """The clauses of the Samjna Tantra v. 72 that hold for one graha
    (`UNSEEN_LAGNA`, `SETTING_PART`, `OFFICELESS`, `MALEFIC_ISHRAFA`): a
    graha "unable to bring about the matter", none weighed."""

    graha: Graha
    clauses: Tuple[str, ...]


@dataclass(frozen=True)
class PrashnaGraded:
    """The Bhuvanapradipa's graded yogas (n178, C373): every clause the
    grades are built from, and the grades whose clauses hold, by name
    (`PARIPURNA`, `PADA`, `ARDHA`, `PADONA`, `TRIBHAGONA`, `PURNA`), never
    ranked."""

    rule: GradedRule
    """The aspect the clauses were read by, `PARASHARI` or `TAJIKA`."""
    lords: Tuple[str, ...]
    """The lords' configurations that hold (`OWN_HOUSES`,
    `EACH_OTHERS_HOUSES`, `EACH_OTHER`); empty when no house was asked."""
    moon_sees_lagna: bool
    lagnesha_sees_lagna: bool
    on_lagna: Tuple[Graha, ...]
    """The benefics, the lagnesha left out, looking at the lagna."""
    on_lagnesha: Tuple[Graha, ...]
    """The benefics looking at the lagnesha."""
    moon_free: bool
    """Whether no malefic looks at the Moon."""
    grades: Tuple[str, ...]
    ill: Tuple[Graha, ...]
    """The grahas that give ill: sharing a sign with a malefic, looked at
    by one, or burnt by the Sun."""


@dataclass(frozen=True)
class TriKala:
    """The lagnesha's own yogas read as time (n179, C375): those it is
    separating from, joined with, and coming to."""

    lagnesha: Graha
    past: Tuple[Graha, ...]
    present: Tuple[Graha, ...]
    future: Tuple[Graha, ...]


@dataclass(frozen=True)
class PrashnaFactor:
    """One factor of the baseline's points, and what it gave."""

    kind: str
    points: int


@dataclass(frozen=True)
class PrashnaScore:
    """The baseline engine's points for a query chart. Unsourced (C337)."""

    points: int
    answer: str
    """`YES` over 1, `NO` under −1, `UNCERTAIN` between."""
    factors: Tuple[PrashnaFactor, ...]
    void: bool
    """The baseline's void Moon, over grahas held still."""
    applying_to: Optional[Graha]
    """The graha nearest ahead of the Moon by conjunction distance."""


@dataclass(frozen=True)
class Prashna:
    """A chart read as a prashna (`03-design/prashna.md`)."""

    rules: PrashnaRules
    """The readings it was given under, every member filled."""
    verdict: PrashnaVerdict
    change: str
    """`STAYS` or `CHANGES` (II.1–2)."""
    timing: PrashnaTiming
    mook: PrashnaMook
    links: Optional[PrashnaLinks]
    """The Tajika links; `None` when no house was asked."""
    link: Optional[PrashnaLink]
    """What the links say of the matter; `None` when no house was asked."""
    tri_kala: TriKala
    weak: Tuple[GrahaWeakness, ...]
    """Each of the seven's weaknesses of v. 72, the Sun first."""
    graded: Optional[PrashnaGraded]
    """The Bhuvanapradipa's grades; `None` unless `rules.graded` asks."""
    moon: MoonWeakness
    score: Optional[PrashnaScore]
    """The baseline's points; `None` unless `rules.score` is `BASELINE`."""
    number_sign: Optional[Rashi]
    """The sign of the querent's number; `None` unless one was given."""


@dataclass(frozen=True)
class FunctionalClause:
    """A Laghu Parashari clause that made a graha's nature, by `kind`
    (`LAGNESHA`, `TRIKONA_LORD`, `MARAKA`, …), and the house it read."""

    kind: str
    house: int


@dataclass(frozen=True)
class FunctionalRow:
    """What the lagna's lordships make of one graha."""

    graha: Graha
    houses: Tuple[int, ...]
    """The houses it lords, counted from the lagna."""
    clauses: Tuple[FunctionalClause, ...]
    nature: str
    """`YOGAKARAKA`, `BENEFIC`, `NEUTRAL` or `MALEFIC`."""


@dataclass(frozen=True)
class Badhaka:
    """The bādhaka house, the 11th from a movable lagna, the 9th from a
    fixed and the 7th from a dual, and its lord."""

    house: int
    lord: Graha


@dataclass(frozen=True)
class Functional:
    """What a lagna's lordships make of the seven grahas (Laghu Parashari)."""

    lagna: Rashi
    scheme: str
    rows: Tuple[FunctionalRow, ...]
    """The seven grahas that own signs, Sun to Saturn."""
    yogakarakas: Tuple[Graha, ...]
    marakas: Tuple[Graha, ...]
    """The lords of the 2nd and the 7th (LP v. 23)."""
    badhaka: Badhaka


@dataclass(frozen=True)
class RemedySubject:
    """A graha a remedy is for, and every reason (`FUNCTIONAL_MALEFIC`,
    `DEBILITATED`, `DUSTHANA`, `MARAKA`, `MAHADASHA`, `ANTARDASHA`,
    `COMBUST` or `BADHAKESHA`)."""

    graha: Graha
    reasons: Tuple[str, ...]


@dataclass(frozen=True)
class DashaShanti:
    """What BPHS prints for one antardaśā: where, the conditions any of
    which brings the evil, and the rites, all of which are prescribed."""

    mahadasha: Graha
    antardasha: Graha
    chapter: int
    verses: str
    page: int
    conditions: Tuple[str, ...]
    remedies: Tuple[str, ...]


@dataclass(frozen=True)
class AntardashaShanti:
    """The running antardaśā's śānti and whether each condition holds, in
    the printed order: `None` where the verse leaves it open."""

    shanti: DashaShanti
    holds: Tuple[Optional[bool], ...]


@dataclass(frozen=True)
class RemedySubjects:
    """Whom a remedy is for, in catalogue order and unranked, and the
    running antardaśā's śānti; `None` without `at`."""

    subjects: Tuple[RemedySubject, ...]
    antardasha: Optional[AntardashaShanti]


@dataclass(frozen=True)
class Shanti:
    """A graha's śānti (BPHS ch. 84): its image, ṛk, japa in thousands,
    fuel, food, fee and gem, the substance it rules (`None` for the
    nodes), its direction (`None` for Ketu, C345) and its maṇḍala place."""

    graha: Graha
    image: str
    rik: str
    japa_thousands: int
    samidh: str
    food: str
    dakshina: str
    gem: str
    substance: Optional[str]
    direction: Optional[Direction]
    mandala: str


@dataclass(frozen=True)
class Devotion:
    """A graha in the 12th from the kārakāṁśa or the amātya, or joined to
    the amātya, the deities its verse names (in the 1923 print's ch. 9),
    and whether Ketu stands with it (C355)."""

    graha: Graha
    deities: Tuple[str, ...]
    verse: int
    with_ketu: bool


@dataclass(frozen=True)
class IshtaDevata:
    """The 12th from the kārakāṁśa in one chart, read as BPHS vv. 70–76
    read it: its devotions in catalogue order (empty when the sign is
    empty), and the grahas there that make a devotee of minor deities in a
    malefic's sign: Saturn or Venus from the kārakāṁśa (vv. 75–76), every
    natural malefic too from the amātya (v. 78)."""

    rules: DevataRules
    sign: Rashi
    devotions: Tuple[Devotion, ...]
    minor: Tuple[Graha, ...]


@dataclass(frozen=True)
class AmatyaDevata:
    """The amātya's devotions in one chart, read as BPHS vv. 77–79 read
    them: the 12th from its navāṁśa, read as the kārakāṁśa's (vv. 77–78);
    its own sign and its house from that chart's lagna, 1 to 12; and each
    graha joined to it there with its devotion (v. 79)."""

    twelfth: IshtaDevata
    sign: Rashi
    house: int
    joined: Tuple[Devotion, ...]


@dataclass(frozen=True)
class AmatyaDevatas:
    """The ishṭa-devatā read from the amātyakāraka (vv. 76–79): the graha
    under the chart's chara kāraka scheme, its navāṁśa sign the 12th is
    counted from (C357), and the reading in both charts."""

    graha: Graha
    amsha: Rashi
    in_rasi: AmatyaDevata
    in_navamsha: AmatyaDevata


@dataclass(frozen=True)
class IshtaDevatas:
    """The ishṭa-devatā, in the rāśi chart and in the navāṁśa, and the
    same read from the amātya."""

    atmakaraka: Graha
    karakamsha: Rashi
    in_rasi: IshtaDevata
    in_navamsha: IshtaDevata
    amatya: AmatyaDevatas


@dataclass(frozen=True)
class Remedies:
    """A chart's remedies (`03-design/remedies.md`)."""

    rules: RemedyRules
    """The readings it was given under, every member filled."""
    functional: Functional
    subjects: RemedySubjects
    shantis: Tuple[Shanti, ...]
    """The graha-śānti of each subject, in their order."""
    ishta_devata: IshtaDevatas


PakshiActivity = Literal["EATING", "WALKING", "RULING", "SLEEPING", "DYING"]
"""What a bird does in a yama or a sub-period."""

PakshiRelation = Literal["FRIEND", "ENEMY", "NEUTRAL", "OWN"]
"""How a native regards a sub-period's owner; `OWN` for its own (P12)."""


class PakshiBirdNative(TypedDict):
    """A native named by the bird itself."""

    bird: PakshiBird


class PakshiStarNative(TypedDict, total=False):
    """A native by birth star and paksha (each a member or its key, such as
    `"nakshatra.BHARANI"`), the bird under `rule`: `"BY_PAKSHA"` (the dark
    half reverses the birds, the default) or `"SINGLE"` (P1)."""

    nakshatra: Union[Nakshatra, str]
    paksha: Union[Paksha, str]
    rule: Literal["BY_PAKSHA", "SINGLE"]


@dataclass(frozen=True)
class PakshiSpan:
    """A span of time, Julian days (UTC)."""

    from_: float
    to: float


@dataclass(frozen=True)
class PakshiSub:
    """A sub-period: its activity, the bird whose main activity it is, its
    share of the yama in 144ths, how the native regards that bird, and
    when."""

    activity: PakshiActivity
    owner: PakshiBird
    share: int
    owner_is: PakshiRelation
    span: PakshiSpan


@dataclass(frozen=True)
class PakshiYama:
    """One yama: its half, its place in the half (1 to 5), when, the native
    bird's activity and how it is judged, and its sub-periods in order."""

    half: Literal["DAY", "NIGHT"]
    yama: int
    span: PakshiSpan
    activity: PakshiActivity
    quality: Literal["GOOD", "MIDDLING", "BAD"]
    subs: Tuple[PakshiSub, ...]


@dataclass(frozen=True)
class PakshiDayBounds:
    """A day as Pancha Pakshi reads it: its sunrise, sunset and next
    sunrise, the weekday of its sunrise (P9) and the paksha then (P2)."""

    sunrise: float
    sunset: float
    next_sunrise: float
    vara: Vara
    paksha: Paksha


@dataclass(frozen=True)
class PakshiReading:
    """A native's bird over one day: the day, the bird, the bird dead the
    whole day and night beside the yamas (P10), whether that is the
    native's, the first eaters of the day and the night, and the ten
    yamas."""

    day: PakshiDayBounds
    bird: PakshiBird
    death_bird: PakshiBird
    dead_today: bool
    eaters: Tuple[PakshiBird, PakshiBird]
    yamas: Tuple[PakshiYama, ...]


@dataclass(frozen=True)
class PakshiDays:
    """A native's bird over a range of days.

    >>> # days = ctx.almanac.pakshi(...)
    >>> # second = days.value[0].reading.yamas[1].activity
    """

    value: Tuple["PakshiDay", ...]
    provenance: Provenance
    """What computed them, and under what; `input_hash` seals the request."""


@dataclass(frozen=True)
class PakshiDay:
    """One civil day and its reading; `reading` is `None` on a day the Sun
    does not both rise and set."""

    date: CalendarDate
    reading: Optional[PakshiReading]


@dataclass(frozen=True)
class LalKitabOwner:
    """An owner of a planet's house and how the planet regards it (1952
    p. 31): `FRIEND`, `EQUAL` or `ENEMY`."""

    owner: Graha
    regard: str


@dataclass(frozen=True)
class LalKitabCast:
    """An aspect a planet casts, forward only: the house, its strength
    (`QUARTER`, `HALF` or `FULL`) and the planets it falls on."""

    to: int
    strength: str
    onto: Tuple[Graha, ...]


@dataclass(frozen=True)
class LalKitabPlanet:
    """One planet of a teva."""

    graha: Graha
    house: int
    """Its whole-sign house from the lagna, 1 to 12."""
    dignities: Tuple[str, ...]
    """Among `PAKKA`, `EXALTED`, `DEBILITATED` and `OWN`."""
    owners: Tuple[LalKitabOwner, ...]
    awake: bool
    kayam: bool
    """In a dignity, alone in its house, and looked at from no occupied
    house."""
    casts: Tuple[LalKitabCast, ...]


@dataclass(frozen=True)
class LalKitabLook:
    """An occupied house looking at another, and how hard."""

    from_house: int
    strength: str


@dataclass(frozen=True)
class LalKitabHouse:
    """One house of a teva."""

    house: int
    occupants: Tuple[Graha, ...]
    looked_at_by: Tuple[LalKitabLook, ...]
    awake: bool
    """Occupied, or looked at from an occupied house."""
    waker: Graha
    """The planet whose presence wakes it (1952 p. 98)."""


@dataclass(frozen=True)
class LalKitabMasnui:
    """An artificial planet a pair in one house makes (1952 p. 27), by what
    it counts as (`JUPITER`, `MARS_MALEFIC`, …)."""

    pair: Tuple[Graha, Graha]
    house: int
    counts_as: str


@dataclass(frozen=True)
class LalKitabSeat:
    """An enemy seated in a planet's house."""

    enemy: Graha
    house: int


@dataclass(frozen=True)
class LalKitabDebt:
    """A debt (*rin*, 1952 p. 125): which (`PITRI`, `MATRI`, …), whose, and
    the enemies seated that raise it."""

    rin: str
    of: Graha
    seated: Tuple[LalKitabSeat, ...]


@dataclass(frozen=True)
class PitriState:
    """The ancestors' debt's first state (1952 p. 128): the planet in the
    ninth house and Mercury's house, its root."""

    ninth: Graha
    mercury: int


@dataclass(frozen=True)
class LalKitabFlags:
    """The teva's own conditions."""

    ratandha: bool
    nabalig: bool
    dharmi: Tuple[Graha, ...]
    sathi: Tuple[Tuple[Graha, Graha], ...]


@dataclass(frozen=True)
class LalKitabReading:
    """What a teva says (`03-design/lalkitab.md` §3)."""

    planets: Tuple[LalKitabPlanet, ...]
    houses: Tuple[LalKitabHouse, ...]
    masnui: Tuple[LalKitabMasnui, ...]
    rinas: Tuple[LalKitabDebt, ...]
    pitri: Tuple[PitriState, ...]
    flags: LalKitabFlags


@dataclass(frozen=True)
class LalKitabStart:
    """Where a life's 35-year cycle was started."""

    planet: Graha
    year: int


@dataclass(frozen=True)
class LalKitabPeriod:
    """A planet's period of the cycle, years of life, both ends included."""

    planet: Graha
    from_year: int
    to_year: int


@dataclass(frozen=True)
class LalKitabYear:
    """One year of life: its ruler, the planets of its thirds (1952 p. 34),
    and the annual teva's reading when a list was sent."""

    year: int
    ruler: Graha
    thirds: Tuple[Graha, Graha, Graha]
    annual: Optional[LalKitabReading]


@dataclass(frozen=True)
class LalKitab:
    """A chart read as Lal Kitab reads it (`03-design/lalkitab.md`)."""

    reading: LalKitabReading
    cycle: LalKitabStart
    periods: Tuple[LalKitabPeriod, ...]
    """The cycle's periods over years 1 to 120 of life."""
    year: Optional[LalKitabYear]
    """The year asked for; `None` unless the request named one."""


class MasaPraveshaRequest(TypedDict, total=False):
    """One year's month charts, or one month's day charts, to find for
    every chart (`03-design/annual-chart.md`, "The month's and the day's
    chart").

    >>> asked: MasaPraveshaRequest = {"year": 30, "month": 4}
    """

    year: Required[int]
    """The year divided, 1 to 200, counted as `Pravesha.year` counts it."""
    month: int
    """The month whose thirty days are wanted, 1 to 12; the year's twelve
    months when left out."""
    reading: Literal["SIDEREAL", "TROPICAL"]
    """The zodiac the year divides in; `SIDEREAL` when left out. The mean
    year places no Sun."""
    place: Union[Literal["birth"], "VarshaPlace"]
    """Where each month's chart is founded, as `VarshaRequest.place` is
    written; given, each month carries its `masesha`, its `results` and
    its `dasha`, and beside a `month` each day carries its `dinesha` and
    its `day_results`."""
    masesha: "MaseshaRules"
    """The readings the month's lord, and the day's, part on; the verse's
    own by default."""
    results: "MasaPhalaRules"
    """The floors the month's results judge strong and weak by; the year
    yogas' own by default."""
    dasha: "MasaDashaRules"
    """The readings each month's dasha is computed under; the verse's own
    by default."""


@dataclass(frozen=True)
class MonthBearers:
    """The six office-bearers of one month."""

    masa_lagna: Graha
    muntha: Graha
    """The Muntha's sign's lord, the Muntha moved on 2°30′ a month."""
    janma_lagna: Graha
    tri_rashi: Graha
    """The month lagna's triplicity lord, by day or by night."""
    dina_ratri: Graha
    """The lord of the Sun's sign by day, of the Moon's by night."""
    varsha_lagna: Graha
    by_day: bool
    """Whether the month opened by day, which chose two of them."""


@dataclass(frozen=True)
class Masesha:
    """The lord of one month, and the chain it was read beside."""

    graha: Graha
    """The lord under `reading`."""
    reading: Literal["CHAIN", "LAGNA_LORD"]
    bearers: MonthBearers
    """The six it was chosen among."""
    chain: YearLord
    """The chain over the six, carried under either reading so a reader
    sees where the two part."""


@dataclass(frozen=True)
class MasaPravesha:
    """One month's or one day's chart instant: the annual Sun a sign
    further each month, the month's Sun a degree further each day (*Tajika
    Nilakanthi*, Saṃjñā Tantra, the monthly and daily entry, v. 1). Found
    the chart at `at`, where the native is."""

    year: int
    """The year, as `Pravesha.year` counts it."""
    month: int
    """The month, 1 (the annual chart itself) to 12."""
    day: int
    """The day, 1 (the month's chart itself) to 30; 1 on every row of a
    year's months."""
    at: float
    """The instant, a Julian day (UTC)."""
    sun_deg: float
    """Where the Sun stands then, degrees in the year's zodiac."""
    masesha: Optional[Masesha] = None
    """The month's lord, where the request named a `place`."""
    results: Optional["MasaPhala"] = None
    """The month's results, where the request named a `place`."""
    dasha: Optional["MasaDasha"] = None
    """The month's dasha, where the request named a `place`."""
    dinesha: Optional["Dinesha"] = None
    """The day's lord, where the request named a `month` and a `place`."""
    day_results: Optional["DinaPhala"] = None
    """The day's results, where the request named a `month` and a
    `place`."""


@dataclass(frozen=True)
class DayBearers:
    """The seven office-bearers of one day (*Tajika Nilakanthi*, Varsha
    Tantra, v. 17)."""

    muntha: Graha
    """The Muntha's sign's lord, the Muntha moved on 5′ a day."""
    janma_lagna: Graha
    tri_rashi: Graha
    """The day lagna's triplicity lord, by day or by night."""
    dina_ratri: Graha
    """The lord of the Sun's sign by day, of the Moon's by night."""
    dina_lagna: Graha
    masa_lagna: Graha
    varsha_lagna: Graha
    by_day: bool
    """Whether the day opened by day, which chose two of them."""


@dataclass(frozen=True)
class Dinesha:
    """The lord of one day, and the chain it was read beside
    (`03-design/varshesha.md`, "The day's lord")."""

    graha: Graha
    """The lord under `reading`."""
    reading: Literal["CHAIN", "LAGNA_LORD"]
    bearers: DayBearers
    """The seven it was chosen among."""
    chain: YearLord
    """The chain over the seven, carried under either reading."""


MonthHouseClause = Literal[
    "FRIENDLY",
    "MOON_FRIENDLY",
    "INIMICAL",
    "MOON_INIMICAL",
    "LOW_AND_SET",
    "BOTH_LOW",
    "BOTH_SET",
    "ONE_PLANET",
    "STRONG",
    "WEAK",
]
"""A clause of vv. 7–11 about one house (*Tajika Nilakanthi*, Varsha
Tantra, the month's results)."""

MonthLord = Literal["VARSHA_LAGNA", "MASESHA", "VARSHESHA", "MASA_LAGNA", "MUNTHA"]
"""The month's lords the results read."""

MonthLordClause = Literal["TRIKA", "WITH_MALEFIC", "MALEFIC_INIMICAL", "STRONG", "WELL_PLACED"]
"""A clause of vv. 12–13 about one of the month's lords."""


@dataclass(frozen=True)
class MonthHouse:
    """One house of the month, read through its two planets."""

    house: int
    """The house, 1 to 12 by whole signs from the month lagna."""
    amsha_lord: Graha
    """The lord of the navamsha the house's point falls in."""
    lord_amsha_lord: Graha
    """The lord of the navamsha the house's sign lord stands in."""
    clauses: Tuple[MonthHouseClause, ...]
    """The clauses that hold, in the verses' order."""
    seen_by_amsha_lord: Tuple[MonthLord, ...]
    """The lords of v. 10 the house's navamsha lord sees."""
    seen_by_moon: Tuple[MonthLord, ...]
    """The lords of v. 10 the Moon sees."""


@dataclass(frozen=True)
class MonthLordPlace:
    """Where one of the month's lords stands."""

    office: MonthLord
    graha: Graha
    house: int
    """The house it stands in, 1 to 12 from the month lagna."""
    clauses: Tuple[MonthLordClause, ...]
    """The clauses that hold, in the verses' order."""


@dataclass(frozen=True)
class MasaPhala:
    """The month's results (`03-design/varshesha.md`, "The month's
    results"): the clauses that hold, no verdict."""

    houses: Tuple[MonthHouse, ...]
    """The twelve houses, first to twelfth."""
    lords: Tuple[MonthLordPlace, ...]
    """The five lords, in `MonthLord`'s order."""


@dataclass(frozen=True)
class MasaDashaPeriod:
    """One Hudda lord's run of a month."""

    lord: Graha
    degrees: int
    """The Hudda's width, degrees: the solar days it runs."""
    starts: float
    """When it begins, a Julian day (UTC)."""
    ends: float
    """When it ends, a Julian day (UTC): where the next begins."""


@dataclass(frozen=True)
class MasaDasha:
    """A month's dasha (*Tajika Nilakanthi*, Varsha Tantra, v. 14): the
    five Huddas of the stronger lord's sign, each running its degrees in
    days."""

    office: Literal["MUNTHA", "MASA_LAGNA"]
    """Whose lord was the stronger: the Muntha's or the month lagna's."""
    graha: Graha
    sign: Rashi
    """The sign whose Huddas run the month."""
    rules: MasaDashaRules
    """The readings it was computed under, every one named."""
    periods: Tuple[MasaDashaPeriod, ...]
    """The sign's five Huddas, in order from the month's opening."""


MoonState = Literal[
    "PRAVASA",
    "NASHTA",
    "MRITA",
    "JAYA",
    "HASYA",
    "RATI",
    "KRIDITA",
    "PRASUPTA",
    "BHUKTA",
    "JVARA",
    "KAMPITA",
    "SUSTHITA",
]
"""The Moon's twelve states within a sign, 2°30′ each, in the gloss's
order (vv. 30–33)."""

DayHouseClause = Literal[
    "WITH_BENEFIC", "BENEFIC_FRIENDLY", "MOON_FRIENDLY", "WITH_MALEFIC", "MALEFIC_INIMICAL"
]
"""A clause of vv. 20–21 about one house's navamsha lord."""

DayLord = Literal["DINESHA", "VARSHESHA", "MASESHA", "MUNTHA"]
"""The day's lords v. 19 judges."""

DayClause = Literal[
    "BENEFICS_WELL_PLACED_FROM_LAGNA",
    "BENEFICS_WELL_PLACED_FROM_MOON",
    "MALEFICS_WELL_PLACED_FROM_LAGNA",
    "MALEFICS_WELL_PLACED_FROM_MOON",
    "MALEFICS_FLANK",
    "BENEFIC_TWELFTH",
    "PAPA_KARTARI",
    "SHUBHA_KARTARI",
    "WANING_MOON_AFFLICTED",
    "MOON_MARS_DUSTHANA",
    "MALEFIC_FOURTH",
    "BENEFIC_SEVENTH",
    "BENEFIC_SECOND",
    "BENEFIC_NINTH",
]
"""A clause of vv. 18 and 26–29 about the day's chart as a whole."""


@dataclass(frozen=True)
class DayHouse:
    """One house of the day, read through its navamsha lord."""

    house: int
    """The house, 1 to 12 by whole signs from the day lagna."""
    amsha_lord: Graha
    """The lord of the navamsha the house's point falls in."""
    clauses: Tuple[DayHouseClause, ...]
    """The clauses that hold, in the verses' order."""


@dataclass(frozen=True)
class DayLordPlace:
    """Where one of the day's lords stands."""

    office: DayLord
    graha: Graha
    house: int
    """The house it stands in, 1 to 12 from the day lagna."""
    clauses: Tuple[MonthLordClause, ...]
    """The clauses that hold, the month's lords' own."""


@dataclass(frozen=True)
class DinaPhala:
    """The day's results (`03-design/varshesha.md`, "The day's results"):
    the clauses that hold, no verdict."""

    moon_state: MoonState
    """The Moon's state within her sign."""
    houses: Tuple[DayHouse, ...]
    """The twelve houses, first to twelfth."""
    lords: Tuple[DayLordPlace, ...]
    """The four lords, in `DayLord`'s order."""
    clauses: Tuple[DayClause, ...]
    """The clauses about the whole chart that hold, in the verses'
    order."""


DossierSection = Literal[
    "CHART",
    "NOW",
    "GRAHAS",
    "HOUSES",
    "VARGAS",
    "DASHAS",
    "PANCHANGA",
    "ASHTAKAVARGA",
    "SHADBALA",
    "BHAVA_BALA",
    "VIMSHOPAKA",
    "JAIMINI",
    "POINTS",
    "ASPECTS",
    "AVAKAHADA",
    "RULES",
    "LONGEVITY",
    "MARAKAS",
    "GOCHAR",
]
"""A section of a chart's dossier, in the dossier's own order
(`03-design/dossier.md`)."""


@dataclass(frozen=True)
class TithiPravesha:
    """One year's tithi pravesha: the instant the Moon's elongation from the
    Sun returns to the birth's, the solar return it was chosen around and
    which rule chose it. Found the year's chart at `at`, where the native
    is."""

    year: int
    """The year, `1` the first return, a year after birth, as
    `Pravesha.year` counts it."""
    at: float
    """The instant the elongation returns, a Julian day (UTC)."""
    solar_return: float
    """The year's sidereal solar return, a Julian day (UTC): what "nearest"
    is measured from."""
    elongation_deg: float
    """The birth's elongation returned to, the Moon less the Sun, degrees in
    `[0, 360)`."""
    rule: TithiRule
    """The rule asked for."""
    picked: TithiRule
    """The rule that chose this instant: `NEAREST_RETURN` where `NATAL_SIGN`
    found no phase return in the sign (C446)."""
    in_sign: int
    """How many phase returns fell while the Sun was in its natal sign: 0, 1
    or 2."""

    @property
    def fell_back(self) -> bool:
        """Whether the year fell back: `rule` and `picked` differ."""
        return self.rule != self.picked


VedhaLine = Literal["LEFT", "FRONT", "RIGHT"]
"""One of a graha's three lines of sight."""

VedhaPoint = Literal["NAKSHATRA", "LETTER", "VOWEL", "TITHI", "RASHI", "VARA"]
"""A native's point a vedha can strike."""


@dataclass(frozen=True)
class ChakraStar:
    """A star of the chakra's 28: one of the 27, or Abhijit."""

    nakshatra: Optional[Nakshatra]
    """The nakshatra; `None` for Abhijit."""

    @property
    def abhijit(self) -> bool:
        """Whether it is Abhijit, which the chakra sets between
        Uttarashadha and Shravana."""
        return self.nakshatra is None


@dataclass(frozen=True)
class ChakraCell:
    """One cell of the chakra, tagged by `kind`; only that kind's member is
    set."""

    kind: Literal["STAR", "VOWEL", "LETTER", "RASHI", "TITHI"]
    star: Optional[ChakraStar] = None
    vowel: Optional[ChakraVowel] = None
    letter: Optional[str] = None
    """One of the twenty letters, in Devanagari."""
    rashi: Optional[Rashi] = None
    tithi_class: Optional[TithiClass] = None


@dataclass(frozen=True)
class VedhaReach:
    """How a graha reaches what it strikes: along a `line`, from a corner's
    juncture, or by standing in the star whose pada a letter is (v. 24),
    which has no cell."""

    by: Literal["LINE", "CORNER", "STANDS"]
    line: Optional[VedhaLine]
    cell: Optional[ChakraCell]


@dataclass(frozen=True)
class ChakraPlace:
    """Where a graha stands: the chakra's star, and the nakshatra and pada
    of the 27."""

    star: ChakraStar
    nakshatra: Nakshatra
    pada: int


@dataclass(frozen=True)
class PointStrike:
    """A native's point one graha strikes, with every way it does."""

    point: VedhaPoint
    by: Tuple[VedhaReach, ...]


@dataclass(frozen=True)
class GrahaVedha:
    """What one transiting graha strikes."""

    graha: Graha
    place: ChakraPlace
    motion: VedhaMotion
    lines: Tuple[VedhaLine, ...]
    nature: Literal["BENEFIC", "MALEFIC"]
    waning: bool
    """For the Moon, whether it wanes, which makes it malefic (v. 12)."""
    joined_by: Tuple[Graha, ...]
    """For a benefic, the malefics in its sign, which make it malefic."""
    cells: Tuple[VedhaReach, ...]
    points: Tuple[PointStrike, ...]


@dataclass(frozen=True)
class PointVedha:
    """Who strikes one of the native's points."""

    point: VedhaPoint
    malefics: Tuple[Graha, ...]
    benefics: Tuple[Graha, ...]


@dataclass(frozen=True)
class SarvatobhadraNative:
    """The native's points: the natal Moon's star and sign, the birth's
    tithi and weekday, and the name when given."""

    nakshatra: Nakshatra
    rashi: Rashi
    tithi: Tithi
    vara: Vara
    name: Optional[NameSounds]


@dataclass(frozen=True)
class Sarvatobhadra:
    """The Sarvatobhadra chakra at one instant against the native
    (`03-design/gochar.md` §8): clauses, scored by nothing."""

    rules: SarvatobhadraRules
    native: SarvatobhadraNative
    grahas: Tuple[GrahaVedha, ...]
    """Each graha's, the Sun to Ketu."""
    points: Tuple[PointVedha, ...]
    malefic_points: int
    """How many of v. 28's five (star, letter, vowel, tithi, sign) a
    malefic strikes."""


DashaYearLength = Literal["JULIAN_365_25", "SAVANA_360", "SIDEREAL", "TROPICAL", "LUNAR", "NAKSHATRA_324"]
"""The length of a dasha year: 365.25 days, 360, the sidereal or tropical
year, twelve lunar months, or 324 days."""


NativeSex = Literal["MALE", "FEMALE"]
"""The child's sex, which the baseline's tattva prior reads, a
`BaselineRectificationRequest` `sex`."""


class SvarodayaRequest(TypedDict, total=False):
    """The Shiva Svarodaya over the `minutes` either side of the chart's
    instant: more than none and at most 1080."""

    minutes: Required[float]


@dataclass(frozen=True)
class PurifierClause:
    """One test of the lagna against one point of one purifier: the
    `purifier` read (`PRANAPADA`, `GULIKA` or `MOON`) and which of its
    points (`reference`, `ITSELF`, `SEVENTH`, `NAVAMSHA` or
    `NAVAMSHA_SEVENTH`)."""

    purifier: str
    """The purifier read: `PRANAPADA`, `GULIKA` or `MOON`."""
    reference: str
    """Which of its points: `ITSELF`, or v. 76's `SEVENTH`, `NAVAMSHA` or
    `NAVAMSHA_SEVENTH` (Gulika only)."""
    sign: Rashi
    """The sign that point stands in."""
    lagna: Rashi
    """The lagna's sign."""
    house: int
    """The lagna's house counted from that sign, 1 to 12."""
    held: bool
    """Whether the house is one that purifies this native."""
    counted: bool
    """Whether the clause counts toward the verdict: false only for v. 76's
    extension while the pranapada or the Moon holds, under
    `WHEN_TWO_FAIL`."""


@dataclass(frozen=True)
class PurifierVerdict:
    """What the purifier finds at an instant: every clause, in the order
    pranapada, Gulika, Moon, and whether at least one counted clause held
    (v. 75)."""

    clauses: Tuple[PurifierClause, ...]
    """Every clause judged, in the order pranapada, Gulika, Moon."""
    pure: bool
    """Whether at least one counted clause held (v. 75)."""


@dataclass(frozen=True)
class PurifierRun:
    """One run of the window between two edges, with the verdict every
    instant of it shares."""

    from_jd: float
    """Where it starts, as a Julian day (UTC): the window's start or a
    clause edge."""
    to_jd: float
    """Where it ends: a clause edge or the window's end."""
    verdict: PurifierVerdict
    """The verdict every instant of it shares."""


@dataclass(frozen=True)
class PurifierGrid:
    """The grid that seeded the edges, so a run reproduces."""

    step_days: float
    """The seed step, in days."""
    cells: int
    """How many cells the window was cut into."""


@dataclass(frozen=True)
class Purified:
    """What the purifier of BPHS ch. 2 vv. 67–78 leaves standing of the
    window around the chart's instant."""

    intervals: Tuple[PurifierRun, ...]
    """The maximal runs no bar removed, in order; under `purifyAs: WEIGHT`
    every run, its verdict saying whether it is pure."""
    removed: Tuple[PurifierRun, ...]
    """The runs a bar removed, in order, each verdict naming every clause
    that failed."""
    edges: Tuple[float, ...]
    """Every instant inside the window where a clause changes, Julian days
    (UTC)."""
    grid: PurifierGrid
    """The seed grid."""


@dataclass(frozen=True)
class PranapadaHouse:
    """The pranapada's house from the lagna, and the birth it judges."""

    pranapada_deg: float
    """The pranapada, degrees."""
    lagna_deg: float
    """The lagna, degrees."""
    house: int
    """Its house from the lagna, 1 to 12."""
    auspicious: bool
    """Whether that house is auspicious (Jha's ch. 3 vv. 73–74)."""


@dataclass(frozen=True)
class NishekaPoints:
    """The points v. 27 reads at the birth, degrees: Mandi, Saturn's point,
    the lagna, the 9th bhava's point, the lagna's lord and the Moon."""

    mandi_deg: float
    """Mandi, degrees."""
    saturn_deg: float
    """Saturn's point, degrees."""
    lagna_deg: float
    """The lagna, degrees."""
    ninth_deg: float
    """The 9th bhava's point, degrees."""
    lagna_lord_deg: float
    """The lagna's lord's longitude, degrees."""
    moon_deg: float
    """The Moon, degrees."""


@dataclass(frozen=True)
class MonthsBefore:
    """The arc v. 28 reads, written as v. 28 reads it: signs as months,
    degrees as days, arc-minutes as ghatis and arc-seconds as palas."""

    months: int
    """Signs, read as months."""
    days: int
    """Degrees, read as days."""
    ghatis: int
    """Arc-minutes, read as ghatis."""
    palas: int
    """Arc-seconds, read as palas."""


@dataclass(frozen=True)
class NishekaSpan:
    """v. 27's two arcs, their sum, and the span before birth they give."""

    saturn_to_mandi_deg: float
    """From Saturn forward to Mandi, degrees."""
    lagna_to_ninth_deg: float
    """From the lagna forward to the 9th bhava, degrees."""
    moon_added_deg: Optional[float]
    """The Moon's degrees elapsed in her sign, added when the lagna's lord
    is in the invisible half (v. 28); `None` otherwise."""
    arc_deg: float
    """The whole arc, degrees."""
    written: MonthsBefore
    """The arc to the second."""
    days_before: float
    """The span before birth, in days, under the month length."""


@dataclass(frozen=True)
class NishekaCount:
    """The conception a birth counts back to: the points read at the birth,
    the span they give, and the instant."""

    points: NishekaPoints
    """The points read at the birth."""
    span: NishekaSpan
    """The span they give."""
    instant: float
    """The conception, the birth less the span, as a Julian day (UTC)."""
    days_per_birth_minute: float
    """How many days the conception moves when the birth moves a minute
    later: why it is read at an instant."""


@dataclass(frozen=True)
class Nisheka:
    """The conception BPHS counts back to (ch. 3 vv. 27–29), and its lagna
    judged."""

    count: NishekaCount
    """The count back from the birth."""
    lagna_deg: float
    """The conception's lagna, degrees, in the conception chart's own
    zodiac."""
    verdict: PurifierVerdict
    """That lagna under the purifier, at the birth's place (v. 29: "purify
    it as before")."""


@dataclass(frozen=True)
class MoonCount:
    """What *Brihat Jataka* IV.21 predicts from the Moon at conception."""

    dvadashamsha: int
    """The dvadashamsha the Moon occupies in her sign, 1 to 12."""
    sign: Rashi
    """The sign the Moon holds at birth."""
    nakshatra: Optional[Nakshatra]
    """The nakshatra Bhattotpala's proportion places her in, under
    `NEXT_AFTER_DVADASHAMSHA` only."""


@dataclass(frozen=True)
class ConceptionMoon:
    """*Brihat Jataka* IV.21 read at the conception and set against the
    birth; its fractions are reported and not weighed."""

    predicted: MoonCount
    """The count from the conception's Moon."""
    moon_sign: Rashi
    """The birth's Moon sign."""
    moon_nakshatra: Optional[Nakshatra]
    """The birth's Moon nakshatra."""
    sign_agrees: bool
    """Whether the birth's Moon is in the predicted sign."""
    nakshatra_agrees: Optional[bool]
    """Whether the Moon is in the predicted nakshatra; `None` where none is
    predicted."""
    rising: Rashi
    """The conception's rising sign or navamsha."""
    predicted_part: str
    """Its class: `DAY`, `NIGHT` or `EITHER`."""
    born_by_day: bool
    """Whether the birth is by day."""
    part_agrees: bool
    """Whether the birth's day or night is the predicted one."""
    risen_fraction: float
    """How much of the rising sign or navamsha had risen at conception, by
    rising time."""
    elapsed_fraction: float
    """How much of the birth's day or night had passed."""


@dataclass(frozen=True)
class Conception:
    """The three reports the chart's instant gives beside the purifier."""

    birth: float
    """The birth read, as a Julian day (UTC)."""
    pranapada_house: PranapadaHouse
    """The pranapada's house, as Jha's print judges the birth."""
    nisheka: Nisheka
    """The conception BPHS counts back to."""
    moon: ConceptionMoon
    """*Brihat Jataka* IV.21 read at that conception against the birth."""


@dataclass(frozen=True)
class BirthSky:
    """The sky the circumstances read: the lagna, the seven grahas and
    whether the lagna's lord is retrograde."""

    lagna_deg: float
    """The lagna, degrees."""
    grahas_deg: Tuple[float, ...]
    """The seven grahas' longitudes, degrees, Sun to Saturn."""
    lord_retrograde: bool
    """Read only under `presentationBy: LAGNA_LORD_MOTION`."""


@dataclass(frozen=True)
class FatherReading:
    """V.1–2: whether the father was away, and where."""

    moon_aspect: str
    """The Moon's aspect on the lagna's sign (BJ II.13): `NONE`, `QUARTER`,
    `HALF`, `THREE_QUARTERS` or `FULL`."""
    unseen: bool
    """V.1: the Moon does not see the lagna."""
    saturn_rising: bool
    """V.2: Saturn in the lagna."""
    mars_setting: bool
    """V.2: Mars in the 7th."""
    moon_hemmed: bool
    """V.2: the Moon between Mercury and Venus."""
    away: bool
    """Whether any of them holds: the father away."""
    whereabouts: Optional[str]
    """Where V.1 puts him (`ABROAD`, `OWN_COUNTRY` or `RETURNING`) where it
    holds and the Sun has fallen from the 10th; `None` otherwise."""
    sun_house: int
    """The Sun's house from the lagna, by sign."""


@dataclass(frozen=True)
class PresentationReading:
    """V.17's presentation as the sky foretells it, under the reading asked
    (`by`)."""

    by: str
    """The reading asked: `RISING_SIGN` or `LAGNA_LORD_MOTION`."""
    rising: str
    """How the rising sign rises: `SIRSHODAYA`, `PRISHTODAYA` or
    `UBHAYODAYA`."""
    lord: Graha
    """The lagna's lord."""
    lord_retrograde: bool
    """Whether the lagna's lord is retrograde."""
    foretold: str
    """What the reading foretells: `HEAD`, `FEET` or `HANDS`."""


@dataclass(frozen=True)
class Lamp:
    """V.18's lamp as the sky foretells it, each with its nearest level
    (`FULL`, `HALF` or `SPENT`)."""

    oil: float
    """The oil left, one at the start of the Moon's sign and none at its
    end."""
    oil_level: str
    """Its nearest level."""
    wick: float
    """The wick left, one at the start of the rising sign and none at its
    end."""
    wick_level: str
    """Its nearest level."""


@dataclass(frozen=True)
class Attending:
    """V.22's attendants as the sky foretells them."""

    between: Tuple[Graha, ...]
    """The grahas between the lagna and the Moon, as `betweenBy` counts."""
    visible: Tuple[Graha, ...]
    """Those of them in the visible half."""
    inside: int
    """How many inside the room."""
    outside: int
    """How many outside it."""


@dataclass(frozen=True)
class CircumstanceWeight:
    """One fact given, set against the clause that reads it (`indication`,
    `FATHER`, `PRESENTATION`, `OIL`, `WICK`, `ATTENDANTS_TOTAL`,
    `ATTENDANTS_INSIDE` or `ATTENDANTS_OUTSIDE`)."""

    indication: str
    """The clause."""
    agrees: bool
    """Whether the fact agrees with what the sky foretold."""


@dataclass(frozen=True)
class Circumstance:
    """*Brihat Jataka* ch. V's circumstances at the chart's instant."""

    sky: BirthSky
    """The sky the clauses read."""
    father: FatherReading
    """V.1–2."""
    presentation: PresentationReading
    """V.17."""
    lamp: Lamp
    """V.18."""
    attending: Attending
    """V.22."""
    weights: Tuple[CircumstanceWeight, ...]
    """One per fact given, in the clauses' order; none for a fact absent."""


@dataclass(frozen=True)
class RankedCandidate:
    """One candidate birth time, ranked."""

    at: float
    """The instant, as a Julian day (UTC)."""
    probability: float
    """Its share of the posterior."""
    log_posterior: float
    """Its log-posterior, the stages summed."""
    lagna: Rashi
    """Its lagna's sign."""
    lagna_nakshatra: Nakshatra
    """Its lagna's nakshatra."""


@dataclass(frozen=True)
class TattvaSexNote:
    """The tattva prior: how many candidates a tattva of the other sex
    penalised, not excluded."""

    sex: str
    """The sex: `MALE` or `FEMALE`."""
    admitted_minutes: float
    """The minutes of every 90 that admit the sex."""
    penalised: int
    """The candidates penalised."""
    of: int
    """The candidates."""
    kind: Literal["TATTVA_SEX"] = "TATTVA_SEX"


@dataclass(frozen=True)
class ReportedTimeNote:
    """The reported time's prior: how far it is trusted, and its
    uncertainty, minutes."""

    accuracy: str
    """How far it is trusted: `EXACT`, `APPROXIMATE`, `RECTIFIED` or
    `UNKNOWN`."""
    uncertainty_minutes: float
    """Its uncertainty, minutes."""
    kind: Literal["REPORTED_TIME"] = "REPORTED_TIME"


@dataclass(frozen=True)
class EventFitNote:
    """One event's fit."""

    event: int
    """Its index in the request."""
    id: Optional[str]
    """The caller's name for it; `None` where it was given none."""
    event_kind: str
    """What happened: `MARRIAGE`, `ACCIDENT`, …"""
    lords: Tuple[Graha, ...]
    """The period lords that fit it, mahadasha first, where any did."""
    contribution: float
    """Its best score over every candidate, weighted."""
    kind: Literal["EVENT_FIT"] = "EVENT_FIT"


StageNote = Union[TattvaSexNote, ReportedTimeNote, EventFitNote]
"""What a baseline stage says it did, one class a note, each carrying its
`kind`."""


@dataclass(frozen=True)
class StageOutcome:
    """One baseline stage's outcome (`stage`, `PRIOR` or
    `DASHA_BOUNDARY`)."""

    stage: str
    """The stage: `PRIOR` or `DASHA_BOUNDARY`."""
    applied: bool
    """Whether it ran."""
    flat: bool
    """Whether it told no candidate from another."""
    resolution_minutes: float
    """The finest it can tell, minutes."""
    notes: Tuple[StageNote, ...]
    """What it says it did."""


@dataclass(frozen=True)
class HeldOutEvent:
    """A held-out event tested against the fit."""

    event: int
    """Its index in the request."""
    kind: str
    """What happened."""
    score_at_fit: float
    """Its score at the posterior's mode."""
    baseline: float
    """Its mean score over candidates spread across the grid."""
    supported: bool
    """Whether the mode fits it by more than the margin over the spread."""


@dataclass(frozen=True)
class BaselineAnswer:
    """The baseline engine's unsourced cascade around the chart's instant."""

    window: Interval
    """The window searched."""
    sunrise: float
    """The sunrise the tattva cycle counted from, as a Julian day (UTC)."""
    intervals: Tuple[Interval, ...]
    """The intervals holding the request's `coverage` of the posterior."""
    interval_width_minutes: float
    """Their width in all, minutes, never finer than the resolution."""
    resolution_minutes: float
    """The finest the stages that told candidates apart can tell, minutes."""
    suggested: float
    """The posterior's mode, as a Julian day (UTC)."""
    concentration: float
    """How concentrated the posterior is, 0 (flat) to 1."""
    candidates: Tuple[RankedCandidate, ...]
    """The most probable candidates, most probable first."""
    stages: Tuple[StageOutcome, ...]
    """Each stage's outcome."""
    events_used: int
    """The events fitted."""
    events_held_out: int
    """The events held out."""
    hold_out: Tuple[HeldOutEvent, ...]
    """The held-out events, tested."""


@dataclass(frozen=True)
class SvarodayaRun:
    """One stretch of a day under one nadi and one tattva (Shiva
    Svarodaya)."""

    from_jd: float
    """Where it starts, as a Julian day (UTC)."""
    to_jd: float
    """Where it ends."""
    nadi: str
    """The nadi flowing: `MOON`, the left (ida), female, or `SUN`, the right
    (pingala), male (v. 60)."""
    turn: int
    """Its turn in the day, 0 the one rising at sunrise, to 23."""
    tattva: str
    """The tattva flowing in it: `PRITHVI`, `JALA`, `AGNI`, `VAYU` or
    `AKASHA`."""
    sex: str
    """The sex v. 60 gives the nadi: `MALE` or `FEMALE`."""


@dataclass(frozen=True)
class Svarodaya:
    """The nadi and the tattva at the chart's instant, and the day they are
    counted in."""

    sunrise: float
    """The sunrise the turns are counted from, as a Julian day (UTC)."""
    next_sunrise: float
    """The sunrise that ends the day."""
    tithi: Tithi
    """The tithi at the sunrise, which gives its nadi."""
    sunrise_nadi: str
    """The nadi rising at the sunrise: `MOON` or `SUN` (v. 62)."""
    run: SvarodayaRun
    """The run the instant falls in."""
    junctions: Tuple[float, float]
    """The turn's junctions, where the sushumna flows for a moment: its start
    and its end."""


@dataclass(frozen=True)
class SvarodayaAround:
    """The Shiva Svarodaya around the chart's instant: the reading at it and
    every run of the window."""

    at: Svarodaya
    """The nadi and the tattva at the chart's instant."""
    runs: Tuple[SvarodayaRun, ...]
    """Every run of the window, in order and clipped to it."""


@dataclass(frozen=True)
class SensitivityPada:
    """A nakshatra's quarter: which nakshatra, and which of its four padas."""

    nakshatra: Nakshatra
    pada: int
    """1 to 4."""


@dataclass(frozen=True)
class SignChange:
    """Where a sign changes, nearest the birth on one side."""

    at: float
    """The instant, as a Julian day (UTC), to a hundredth of a second."""
    minutes: float
    """How far it is from the birth, minutes, positive on either side."""
    to: Rashi
    """What the sign becomes."""


@dataclass(frozen=True)
class SignFact:
    """A sign at the birth and its nearest change either side; `None` on a
    side where it holds over the whole span searched."""

    value: Rashi
    earlier: Optional[SignChange]
    later: Optional[SignChange]


@dataclass(frozen=True)
class PadaChange:
    """Where a pada changes, nearest the birth on one side."""

    at: float
    """The instant, as a Julian day (UTC), to a hundredth of a second."""
    minutes: float
    """How far it is from the birth, minutes, positive on either side."""
    to: SensitivityPada
    """What the pada becomes."""


@dataclass(frozen=True)
class PadaFact:
    """A pada at the birth and its nearest change either side."""

    value: SensitivityPada
    earlier: Optional[PadaChange]
    later: Optional[PadaChange]


@dataclass(frozen=True)
class LordsChange:
    """Where the running dasha changes, nearest the birth on one side."""

    at: float
    """The instant, as a Julian day (UTC), to a hundredth of a second."""
    minutes: float
    """How far it is from the birth, minutes, positive on either side."""
    to: Tuple[Graha, ...]
    """The lords then running, the mahadasha first."""


@dataclass(frozen=True)
class LordsFact:
    """The lords running at the reference instant and their nearest change
    either side."""

    value: Tuple[Graha, ...]
    earlier: Optional[LordsChange]
    later: Optional[LordsChange]


@dataclass(frozen=True)
class VargaLagna:
    """One varga's lagna and its changes."""

    varga: Varga
    lagna: SignFact


@dataclass(frozen=True)
class CuspSign:
    """One bhava middle's sign under the chart's chalit, and its changes."""

    house: int
    """1 to 12."""
    sign: SignFact


@dataclass(frozen=True)
class RunningDasha:
    """The dasha running at a reference instant, and its changes."""

    at: float
    """The reference instant, as a Julian day (UTC)."""
    system: DashaSystem
    lords: LordsFact
    """Empty where the instant is before the birth or past the cycle."""


@dataclass(frozen=True)
class Sensitivity:
    """How far the chart's time can move before each fact it states changes
    (`03-design/rectification.md`, "Birth-time sensitivity")."""

    birth: float
    """The chart's instant, as a Julian day (UTC)."""
    span: Tuple[float, float]
    """The span searched either side of it."""
    precision_seconds: float
    """How closely each change is placed: a hundredth of a second."""
    grid: PurifierGrid
    """The seed grid the span was sampled on."""
    lagna_sign: SignFact
    lagna_pada: PadaFact
    vargas: Tuple[VargaLagna, ...]
    """Each varga's lagna: D9, D10 and those the chart carries, unless asked."""
    moon_pada: PadaFact
    dasha: Optional[RunningDasha]
    """When asked."""
    cusps: Tuple[CuspSign, ...]
    """Houses 1 to 12; none under a whole-sign chalit."""


@dataclass(frozen=True)
class Rectification:
    """A chart read as a birth time to rectify (`03-design/rectification.md`):
    each reading the request asked for, `None` for one it did not."""

    purified: Optional[Purified]
    """What the purifier leaves standing of the window."""
    conception: Optional[Conception]
    """The conception reports at the chart's instant."""
    circumstance: Optional[Circumstance]
    """The circumstances at the chart's instant."""
    baseline: Optional[BaselineAnswer]
    """The baseline engine's cascade around it."""
    svarodaya: Optional[SvarodayaAround]
    """The Shiva Svarodaya around it."""
    sensitivity: Optional[Sensitivity]
    """How far its time can move before each fact it states changes."""


@dataclass(frozen=True)
class AnnualChart:
    """A return's own chart, read down to what Tajika reads from it."""

    lagna_deg: float
    """The annual chart's lagna, sidereal degrees, at the place it was cast
    for."""

    by_day: bool
    """Whether the return fell between sunrise and sunset there."""

    office_bearers: OfficeBearers
    """The five office-bearers."""

    year_lord: YearLord
    """The lord of the year, chosen among them."""

    yogas: List[TajikaPair]
    """The pairs of the seven that make a Tajika yoga in this chart. The
    pairs that make none do not cross; Rust's `sdk.chart().drishtis` has all
    twenty-one."""

    retrograde: List[Graha]
    """The seven retrograde in this chart: what the matters were judged on."""

    combust: List[Graha]
    """The seven combust in this chart, under the context's combustion
    table."""

    matters: List[TajikaMatter]
    """The sixteen yogas for each matter `varsha["matters"]` asked about, in
    its order; empty otherwise."""

    sahams: List["TajikaSaham"]
    """Each saham `varsha["sahams"]` asked for, in its order, with its
    strength under the year's lord; empty otherwise."""

    harsha: List["HarshaBala"]
    """The seven's Harsha bala in this year's chart, in the catalogue's
    order."""

    dashas: List["AnnualDasha"]
    """Each annual dasha `varsha["dashas"]` asked for, in its order, under
    `varsha["dasha_rules"]`; empty otherwise."""


@dataclass(frozen=True)
class TajikaSaham:
    """Where a saham fell in a year's chart, and what it fell in."""

    saham: Saham
    """Which of the forty-one."""

    longitude_deg: float
    """Where it fell, sidereal degrees in [0, 360)."""

    sign: Rashi
    """The sign it fell in."""

    lord: Graha
    """That sign's lord: the saham's lord, by whose strength the source
    judges it."""

    house: int
    """The house it fell in, 1 to 12, by whole signs from the annual
    lagna."""

    added_sign: bool
    """Whether it was carried a sign further because c did not fall between
    b and a."""

    strong: List[SahamStrong]
    """The clauses of the source's strong list that hold. Reported and
    never weighed: the source gives no score, and three sahams in five
    meet clauses on both lists."""

    weak: List[SahamWeak]
    """The clauses of the source's weak list that hold."""

    lord_vishwa: "Bala"
    """The saham lord's Panchavargiya Vishwa bala."""

    lord_harsha: HarshaGrade
    """The saham lord's Harsha bala grade."""

    in_node_axis: Optional[bool]
    """Whether it stands in the Rahu-Ketu axis; `None` when the chart
    placed no nodes."""

    seven: List["SahamSeven"]
    """How each of the seven stands to it, in the catalogue's order."""

    @property
    def handicapped(self) -> bool:
        """In the 6th, 8th or 12th, where the source calls a saham
        handicapped."""
        return self.house in (6, 8, 12)


@dataclass(frozen=True)
class SahamSeven:
    """How one of the seven stands to a saham."""

    graha: Graha
    """Which planet."""

    drishti: TajikaDrishti
    """The Tajika aspect its sign casts on the saham's."""

    relation: TajikaRelation
    """How it stands to the saham's lord, under the friendship read."""

    company: bool
    """Whether it keeps the saham company, in the saham's sign."""


@dataclass(frozen=True)
class HarshaBala:
    """One planet's Harsha bala: four places it is happy in, five units
    each (`03-design/tajika-harsha.md`)."""

    graha: Graha
    """Whose."""

    house: int
    """The house it stands in, whole signs from the annual lagna."""

    sthana: bool
    """In its house of joy."""

    uchcha_swakshetra: bool
    """In its exaltation or own sign."""

    stri_purusha: bool
    """In a house of its own gender, Tajika's genders."""

    dina_ratri: bool
    """In a year opening at its own part of the day."""

    total: int
    """The parts held, five units each: 0 to 20."""

    grade: HarshaGrade
    """What the source calls that total."""


@dataclass(frozen=True)
class Muntha:
    """The Muntha at one return: the birth lagna's sign advanced one sign
    for each completed year, and that sign's lord."""

    sign: Rashi
    """The sign it has reached; the same under either reading."""

    lord: Graha
    """The lord of that sign: the Munthesha, first of the annual chart's
    five office-bearers and the one that takes the year's lordship when no
    other qualifies."""

    longitude_deg: float
    """Its longitude at the return, degrees, under the reading asked for.
    It advances thirty degrees over the year."""


@dataclass(frozen=True)
class Pravesha:
    """One annual chart's instant."""

    year: int
    """How many years the native has completed at this instant: 1 is the
    first return, a year after birth. Counted in returns and not in years
    of life, because the two namings differ by one and both are in use."""

    instant: float
    """The instant, a Julian day (UTC), to pass to `found`."""

    muntha: Muntha
    """The Muntha standing at it, progressed by this year's own count."""

    annual: Optional[AnnualChart]
    """The year's own chart, or `None` unless `varsha=` named a `place`."""


class DashaLord(TypedDict):
    """One lord of a dasha system and its whole years."""

    graha: str
    years: int


UduCount = Literal["FROM_REFERENCE", "TO_REFERENCE"]
"""Which way a nakshatra-seeded system counts from its reference nakshatra
to the seed, an `UduDashaDefinition` `count`."""


class _UduDashaDefinitionRequired(TypedDict):
    kernel: Literal["UDU"]
    key: str
    lords: List[DashaLord]
    reference: str


class UduDashaDefinition(_UduDashaDefinitionRequired, total=False):
    """A nakshatra-seeded dasha system of your own, as `dasha_systems` takes
    it: its key, its lords in order and the reference nakshatra, bare keys
    (`"SUN"`, `"KRITTIKA"`) as the document spells them; every other field
    defaults to Vimshottari's shape (`03-design/dasha-kernels.md`).

    >>> saptaka: UduDashaDefinition = {
    ...     "kernel": "UDU",
    ...     "key": "ACME_SAPTAKA",
    ...     "lords": [{"graha": g, "years": 10} for g in ("SUN", "MOON", "MARS")],
    ...     "reference": "KRITTIKA",
    ... }
    """

    sources: List[str]
    count: UduCount
    span: int
    groups: List[int]
    wheel: Literal["NAKSHATRAS", "WITH_ABHIJIT"]
    offset: int
    repeats: bool
    scale: Dict[str, int]
    year_length: DashaYearLength
    depth: int


class _RashiDashaDefinitionRequired(TypedDict):
    kernel: Literal["RASHI"]
    key: str


class RashiDashaDefinition(_RashiDashaDefinitionRequired, total=False):
    """A sign-based (Jaimini) dasha system of your own: its key, and
    optionally where it starts, the order it visits the signs in, how long a
    sign runs, which lord a mahadasha names, and the houses to start from
    the strongest of. Everything unsaid is Chara's
    (`03-design/dasha-kernels.md`).

    >>> sthira: RashiDashaDefinition = {
    ...     "kernel": "RASHI",
    ...     "key": "ACME_STHIRA",
    ...     "length": {"BY_MODALITY": {"movable": 7, "fixed": 8, "dual": 9}},
    ... }
    """

    sources: List[str]
    start: Literal["LAGNA", "ARUDHA_LAGNA", "NAVAMSA_LAGNA", "BRAHMA"]
    order: Literal["CONSECUTIVE", "TRINE_GROUPS", "DRISHTI_CHAIN", "LEAP", "FORWARD"]
    length: Union[Literal["COUNT_TO_LORD", "COUNT_TO_LORD_BY_DIGNITY"], Dict[str, object]]
    named_lord: Literal["STRONGER", "FIRST"]
    stronger_of: List[int]
    year_length: DashaYearLength
    depth: int
    recurs: bool
    """Whether the cycle runs again for life whatever the settings'
    `after_cycle` says, as the Sudarshana chakra's does."""


DashaDefinition = Union[UduDashaDefinition, RashiDashaDefinition]
"""A dasha system of your own, of either kernel. Which one runs it is
**stated** in `kernel` and never guessed from the fields present, so a typo
is refused by the field you wrote rather than by one you did not."""


class _RowsJson(NamedTuple):
    """The consumer's own rows a context registers, serialised."""

    layouts: Optional[str]
    dashas: Optional[str]
    profiles: Optional[str]


class LayoutRow(TypedDict):
    """A chart layout as a row: its key, what cites it, and its shape.
    Crosses as JSON with the SDK's own field names, as a theme does
    (`03-design/chart-geometry.md` §7f)."""

    key: str
    sources: List[str]
    shape: LayoutShapeRow


class ThemeStyle(TypedDict, total=False):
    """How a drawing looks: every field optional, over the theme it extends
    (`03-design/render-svg.md`)."""

    size: float
    background: str
    ink: str
    cell: str
    lagna_cell: str
    accent: str
    stroke: float
    font_family: str
    body_size: float
    label_size: float
    mark_size: float
    advance: float
    line_height: float
    baseline_shift: float
    body_colours: Dict[str, str]


class ThemeContent(TypedDict, total=False):
    """What a drawing says: every field optional, over the theme it extends."""

    body_form: Literal["SHORT", "GLYPH"]
    cell_label: Literal["AUTO", "SIGN_NUMBER", "SIGN_SHORT", "SIGN_GLYPH", "HOUSE", "NOTHING"]
    lagna_mark: bool
    retrograde_mark: Optional[str]
    retrograde_place: Literal["BEFORE", "AFTER"]
    mark_nodes: bool
    degrees: bool
    minutes: bool
    degree_separator: str


ShippedTheme = Literal["LIGHT", "DARK"]
"""A theme the SDK ships, by its key: dark ink on white, or light on dark."""


class ThemeRecord(TypedDict, total=False):
    """A theme naming only what it changes, over the light theme or the
    shipped one `extends` names."""

    extends: ShippedTheme
    style: ThemeStyle
    content: ThemeContent


Theme = Union[ShippedTheme, ThemeRecord]
"""The theme a request writes its drawings as SVG in: a shipped theme's
key, or a record naming only what it changes."""


def _theme_json(theme: Optional[Theme]) -> Optional[str]:
    """The theme as the JSON the boundary reads, or nothing for no SVG."""
    if theme is None:
        return None
    if isinstance(theme, str):
        return json.dumps({"extends": theme})
    if isinstance(theme, Mapping):
        return json.dumps(theme)
    raise TeistroError(
        Status.INVALID_ARG,
        "a theme is 'LIGHT', 'DARK' or a theme record",
        field="theme",
    )


class RulesReading(TypedDict, total=False):
    """What a chart answers by rule, as the SDK writes it: `present`, each
    `{rule, result}` with the rule by key, and `houses` and `longevity` when
    asked. A maraka result is a vulnerability, never a date."""

    present: List[Dict[str, Any]]
    houses: List[Dict[str, Any]]
    longevity: Dict[str, Any]
    unreadable: List[str]


class Plans(TypedDict, total=False):
    """What a chart has to say, holding no words: the composers asked for,
    and only those."""

    placements: List[PlanItem]
    readings: List[PlanItem]
    strength: List[PlanItem]
    houses: List[PlanItem]
    positions: List[PlanItem]
    aspects: List[PlanItem]
    conditions: List[PlanItem]
    karakas: List[PlanItem]
    chalit: List[PlanItem]
    phala: List[PlanItem]
    bhavaBala: List[PlanItem]
    vimshopaka: List[PlanItem]
    panchanga: List[PlanItem]
    states: List[PlanItem]
    dashaPhala: List[PlanItem]
    ashtakavarga: List[PlanItem]
    sadeSati: List[PlanItem]
    gochar: List[List[PlanItem]]


def _rules_json(rules: Optional[RuleRequest]) -> Optional[str]:
    """The rules as the JSON the boundary reads, or nothing for none."""
    return _record_json(rules, "rules", "{'shipped': ['nabhasas']}")


def _interpret_json(interpret: Optional[PlanRequest]) -> Optional[str]:
    """The plans as the JSON the boundary reads, or nothing for none."""
    return _record_json(interpret, "interpret", "{'placements': True}")


def _gochar_json(gochar: Optional[GocharRequest]) -> Optional[str]:
    """The transits as the JSON the boundary reads, or nothing for none. The
    instants are written as a list whatever sequence held them; the rest — an
    empty list, an unknown `from` — is refused by the SDK, naming the field
    from `gochar`, as in every binding."""
    if not isinstance(gochar, Mapping):
        return _record_json(gochar, "gochar", "{'instants': [2460676.5], 'from': 'MOON'}")
    written: Dict[str, Any] = dict(gochar)
    if "instants" in written and not isinstance(written["instants"], (str, bytes)):
        written["instants"] = list(written["instants"])
    return _record_json(written, "gochar", "{'instants': [2460676.5], 'from': 'MOON'}")


def _ragged_in(charts: int, counts: Sequence[int], rows: int, names: str, read: Callable[[int], T]) -> list[Tuple[T, ...]]:
    """A per-chart table from a count column and the rows it is ragged by,
    for `charts` charts: each chart's rows, or none at all when the column
    is empty because nothing was asked."""
    if len(counts) == 0:
        return []
    if len(counts) != charts or rows != sum(counts):
        raise TeistroError(Status.INTERNAL, f"{names}: {len(counts)} counts and {rows} rows for {charts} charts")
    tables: list[Tuple[T, ...]] = []
    start = 0
    for count in counts:
        tables.append(tuple(read(at) for at in range(start, start + count)))
        start += count
    return tables


def _matchings_in(m: Matchings, k: MatchingKootas, charts: int) -> list[AshtaKoota]:
    """The Ashta Koota read from the `matchings` and `matching_kootas`
    shapes of any blob carrying them, `charts` rows: a chart batch's, or a
    naam blob's one match; empty when none was asked for. `matchings`
    holds a row a match with what each koota read, and `matching_kootas`
    eight rows a match, each koota's points in the verse's order."""

    def readings(at: int) -> Dict[Koota, KootaReading]:
        dosha = BhakootDosha(m.bhakoot_dosha[at])
        read: Tuple[KootaReading, ...] = (
            VarnaKoota(Varna(m.bride_varna[at]), Varna(m.groom_varna[at])),
            VashyaKoota(VashyaRelation(m.vashya[at])),
            TaraKoota(m.tara_bride_to_groom[at], m.tara_groom_to_bride[at]),
            YoniKoota(Yoni(m.bride_yoni[at]), Yoni(m.groom_yoni[at]), YoniRelation(m.yoni[at])),
            MaitriKoota(
                Graha(m.bride_lord[at]),
                Graha(m.groom_lord[at]),
                MaitriRelation(m.maitri[at]),
                m.maitri_lifted[at] == 1,
            ),
            GanaKoota(
                Gana(m.bride_gana[at]),
                Gana(m.groom_gana[at]),
                m.gana_dosha[at] == 1,
                m.gana_lifted[at] == 1,
            ),
            BhakootKoota(
                apart=m.bhakoot_apart[at],
                dosha=None if dosha == BhakootDosha.NONE else dosha,
                exceptions=BhakootExceptions(
                    one_lord=m.bhakoot_one_lord[at] == 1,
                    lords_friends=m.bhakoot_lords_friends[at] == 1,
                    navamsha_lords_friends=m.bhakoot_navamsha_lords_friends[at] == 1,
                    tara_pure=m.bhakoot_tara_pure[at] == 1,
                    vashya=m.bhakoot_vashya[at] == 1,
                ),
                lifted=m.bhakoot_lifted[at] == 1,
            ),
            NadiKoota(
                Nadi(m.bride_nadi[at]),
                Nadi(m.groom_nadi[at]),
                m.nadi_dosha[at] == 1,
                m.nadi_lifted[at] == 1,
            ),
        )
        return {one.koota: one for one in read}

    kootas = _ragged_in(
        charts,
        [8] * len(m.total),
        k.length,
        "matchings and matching_kootas",
        lambda row: (Koota(k.koota[row]), k.points[row], k.max_points[row]),
    )
    matched: list[AshtaKoota] = []
    for at, rows in enumerate(kootas):
        read = readings(at)
        matched.append(
            AshtaKoota(
                kootas=tuple(
                    KootaRow(points=points, max_points=most, reading=read[koota]) for koota, points, most in rows
                ),
                total=m.total[at],
            )
        )
    return matched


def _poruthams_in(p: Poruthams, r: PoruthamRows, charts: int) -> list[Porutham]:
    """The ten considerations read from the `poruthams` and
    `porutham_rows` shapes of any blob carrying them, `charts` rows; empty
    when none was asked for. `poruthams` holds a row a match with what
    each read, and `porutham_rows` ten rows a match, whether each agrees
    in the chapter's order."""

    def readings(at: int) -> Dict[Koota, PoruthamReading]:
        read: Tuple[PoruthamReading, ...] = (
            DhinamPorutham(p.count[at], DhinamRule(p.dhinam_rule[at])),
            GanamPorutham(Gana(p.bride_gana[at]), Gana(p.groom_gana[at]), p.gana_diminished[at] == 1),
            MahendraPorutham(p.count[at]),
            DeerghaPorutham(p.count[at]),
            YoniPorutham(Yoni(p.bride_yoni[at]), Yoni(p.groom_yoni[at]), p.yoni_hostile[at] == 1),
            RasiPorutham(p.apart[at]),
            RasyadhipathiPorutham(
                Graha(p.bride_lord[at]),
                Graha(p.groom_lord[at]),
                p.bride_calls_friend[at] == 1,
                p.groom_calls_friend[at] == 1,
            ),
            VasyamPorutham(p.bride_to_groom[at] == 1, p.groom_to_bride[at] == 1),
            RajjuPorutham(Rajju(p.bride_rajju[at]), Rajju(p.groom_rajju[at])),
            VedhaiPorutham(p.pierced[at] == 1),
        )
        return {one.koota: one for one in read}

    rows = _ragged_in(
        charts,
        [10] * len(p.agreeing),
        r.length,
        "poruthams and porutham_rows",
        lambda row: (Koota(r.koota[row]), r.agrees[row] == 1, r.lifted[row] == 1),
    )
    matched: list[Porutham] = []
    for at, ten in enumerate(rows):
        read = readings(at)
        matched.append(
            Porutham(
                considerations=tuple(
                    PoruthamRow(agrees=agrees, lifted=lifted, reading=read[koota]) for koota, agrees, lifted in ten
                ),
                agreeing=p.agreeing[at],
                chief_agreeing=p.chief_agreeing[at],
                exception=PoruthamException(
                    one_lord=p.one_lord[at] == 1,
                    lords_friendly=p.lords_friendly[at] == 1,
                    opposite=p.opposite[at] == 1,
                ),
            )
        )
    return matched


def _number_or_none(value: float) -> Optional[float]:
    """A number a column carries, or `None` where it carries NaN for none."""
    return None if math.isnan(value) else value


def _point_at(to_lagna: int, to_graha: int, to_midheaven: int = 0) -> NatalPoint:
    """A natal point from a `to_lagna`, a `to_graha` and a `to_midheaven`
    column's cells; a synastry's columns carry no midheaven."""
    if to_lagna:
        return NatalPoint("LAGNA")
    if to_midheaven:
        return NatalPoint("MIDHEAVEN")
    return NatalPoint("GRAHA", Graha(to_graha))


def _hit_at(columns: Any, row: int) -> Hit:
    """One row of the `hits` section as the Rust `Hit` spells it."""
    kind = HitKind(columns.kind[row])
    motion = Motion(columns.motion[row])
    event: HitEvent
    to = _point_at(columns.to_lagna[row], columns.to_graha[row], columns.to_midheaven[row])
    if kind is HitKind.SIGN_INGRESS:
        event = SignIngress(into=Rashi(columns.into[row]), motion=motion)
    elif kind is HitKind.NAKSHATRA_INGRESS:
        event = NakshatraIngress(into=Nakshatra(columns.into[row]), motion=motion)
    elif kind is HitKind.STATION:
        event = Station(turns=motion)
    elif kind is HitKind.VARGA_INGRESS:
        event = VargaIngress(varga=Varga(columns.varga[row]), into=Rashi(columns.into[row]), motion=motion)
    elif kind is HitKind.LUNAR_PHASE:
        event = LunarPhase(phase=MoonPhase(columns.lunar_phase[row]))
    elif kind is HitKind.PHASE_RETURN:
        event = PhaseReturn()
    elif kind is HitKind.SOLAR_ECLIPSE:
        event = SolarEclipseHit(to=to, eclipse=SolarEclipseKind(columns.solar_eclipse[row]))
    elif kind is HitKind.LUNAR_ECLIPSE:
        event = LunarEclipseHit(to=to, eclipse=LunarEclipseKind(columns.lunar_eclipse[row]))
    else:
        event = AspectHit(to=to, angle=columns.angle[row], phase=AspectPhase(columns.phase[row]), motion=motion)
    return Hit(instant=columns.instant[row], graha=Graha(columns.graha[row]), event=event)


def _sade_sati_json(sade_sati: Optional[SadeSatiRequest]) -> Optional[str]:
    """Sade Sati as the JSON the boundary reads, or nothing for none; a
    member is written as its key and a sequence as a list, and the rest is
    refused by the SDK, naming the field from `sadeSati`."""
    example = "{'from': 2460676.5, 'to': 2464329.0, 'reckoning': 'SIGN'}"
    if not isinstance(sade_sati, Mapping):
        return _record_json(sade_sati, "sadeSati", example)
    written: Dict[str, Any] = {}
    for name, value in sade_sati.items():
        if isinstance(value, Member):
            written[name] = value.key
        elif isinstance(value, Sequence) and not isinstance(value, (str, bytes)):
            written[name] = list(value)
        else:
            written[name] = value
    return _record_json(written, "sadeSati", example)


def _kp_json(kp: Optional[KpRequest]) -> Optional[str]:
    """KP as the JSON the boundary reads, or nothing for none; the SDK
    refuses the rest, naming the field from `kp`."""
    return _record_json(kp, "kp", "{'number': 74}")


def _dignities_json(dignities: Optional[DignityRequest]) -> Optional[str]:
    """The dignities as the JSON the boundary reads, or nothing for none; a
    member is written as its key, a table's lords too, and the SDK refuses
    the rest, naming the field from `dignities`."""
    example = "{'sectRule': 'HORIZON', 'rules': {'terms': 'EGYPTIAN'}}"
    if not isinstance(dignities, Mapping):
        return _record_json(dignities, "dignities", example)
    return _record_json(_written(dignities), "dignities", example)


def _fortitudes_json(fortitudes: Optional[FortitudeRequest]) -> Optional[str]:
    """The fortitudes as the JSON the boundary reads, or nothing for none;
    an answer's rules and scores are written as a request writes them, and
    the SDK refuses the rest, naming the field from `fortitudes`."""
    example = "{'rules': {'beamsDeg': 15}, 'scores': {'regulus': 6}, 'almuten': {'place': 'SIGN'}}"
    if not isinstance(fortitudes, Mapping):
        return _record_json(fortitudes, "fortitudes", example)
    return _record_json(_written(fortitudes), "fortitudes", example)


def _considerations_json(
    considerations: Optional[Union[ConsiderationRequest, ConsiderationRules]],
) -> Optional[str]:
    """The considerations as the JSON the boundary reads, or nothing for
    none; an answer's rules are written as a request writes them, and the
    SDK refuses the rest, naming the field from `considerations`."""
    example = "{'moonLateFromDeg': 25}"
    if not isinstance(considerations, (Mapping, ConsiderationRules)):
        return _record_json(considerations, "considerations", example)
    return _record_json(_written(considerations), "considerations", example)


def _member_key(value: Any) -> Any:
    """A member as the key the boundary reads (a graha's full key), and
    anything else as it is, for the SDK to refuse by name."""
    if isinstance(value, Graha):
        return value.full_key
    if isinstance(value, Member):
        return value.key
    return value


def _western_aspects_json(asked: Optional[WesternAspectRequest]) -> Optional[str]:
    """The Western aspects as the JSON the boundary reads, or nothing for
    none; members are written as their keys, and the SDK refuses the rest,
    naming the field from `westernAspects`."""
    return _record_json(asked, "westernAspects", "{'aspects': ['TRINE', 'SQUARE']}")


def _western_configurations_json(asked: Optional[WesternConfigurationRequest]) -> Optional[str]:
    """The aspect configurations as the JSON the boundary reads, or
    nothing for none; members are written as their keys, and the SDK
    refuses the rest, naming the field from `westernConfigurations`."""
    return _record_json(asked, "westernConfigurations", "{'stelliumLeast': 4}")


def _midpoint_cells(
    rows: Union[ChartsMidpointRows, ChartsSynastryMidpointRows], at: int
) -> Tuple[Graha, Graha, Graha, bool, float, float, float]:
    """One equal distance's cells in `MidpointRow`'s order, a chart's own
    (`midpoint_rows`) or across a synastry (`synastry_midpoint_rows`): the
    two sections share these columns."""
    return (
        Graha(rows.first[at]),
        Graha(rows.second[at]),
        Graha(rows.middle[at]),
        rows.far[at] == 1,
        rows.distance_deg[at],
        rows.from_axis_deg[at],
        rows.orb_deg[at],
    )


_HARMONIC_ANGLES: Tuple[HarmonicPoint, HarmonicPoint] = (HarmonicPoint("ASCENDANT"), HarmonicPoint("MIDHEAVEN"))


def _harmonic_point(angle: int, graha: int) -> HarmonicPoint:
    """A harmonic chart's point from its two cells: 0 and a graha's id for
    a planet, 1 for the ascendant and 2 for the midheaven."""
    return HarmonicPoint("GRAHA", Graha(graha)) if angle == 0 else _HARMONIC_ANGLES[angle - 1]


_NO_HOUSE_SYSTEM = 0xFFFF
"""`antiscia.cusp_system` where no cusps were asked."""


def _antiscion_row(rows: Union[ChartsAntiscionRows, ChartsSynastryAntiscionRows], at: int) -> AntiscionRow:
    """One pair in antiscion, a chart's own (`antiscion_rows`) or across a
    synastry (`synastry_antiscion_rows`): the two sections share columns."""
    return AntiscionRow(
        first=Graha(rows.first[at]),
        second=Graha(rows.second[at]),
        contrary=rows.contrary[at] == 1,
        apart_deg=rows.apart_deg[at],
        orb_deg=rows.orb_deg[at],
    )


def _antiscia_json(asked: Optional[AntisciaRequest]) -> Optional[str]:
    """The antiscia as the JSON the boundary reads, or nothing for none; an
    orb model's members are written as their keys, as the aspect table's
    are, and the SDK refuses the rest, naming the field from `antiscia`."""
    return _record_json(asked, "antiscia", "{'orbs': {'model': 'LEO'}}")


def _synastry_json(asked: Optional[SynastryRequest]) -> Optional[str]:
    """The synastry as the JSON the boundary reads, or nothing for none:
    the partner's observer as the place a chart is founded at, and the
    aspect table as `_western_aspects_json` writes it; the SDK refuses the
    rest, naming the field from `synastry`."""
    example = "{'partner': {'instant': 2460676.5, 'observer': Observer(...)}}"
    if not isinstance(asked, Mapping):
        return _record_json(asked, "synastry", example)
    written: Dict[str, Any] = dict(asked)
    partner = asked.get("partner")
    if isinstance(partner, Mapping):
        written["partner"] = _partner_wire(partner, "synastry")
    return _record_json(written, "synastry", example)


def _partner_wire(partner: Mapping[str, Any], root: str) -> Dict[str, Any]:
    """A partner's birth as the boundary reads it: the observer as the
    place a chart is founded at, and the clock as `utcOffsetSeconds` or a
    `zone`."""
    rest = {key: value for key, value in partner.items() if key not in ("observer", "utc_offset_seconds", "zone")}
    observer = partner.get("observer")
    if not isinstance(observer, Observer):
        raise TypeError(f"{root}['partner']['observer']: expected an Observer")
    return {
        **rest,
        "place": {
            "latitude": float(observer.latitude_deg),
            "longitude": float(observer.longitude_deg),
            "altitude": float(observer.altitude_m),
        },
        **_clock_fields(
            partner.get("utc_offset_seconds", 0 if partner.get("zone") is None else None), partner.get("zone")
        ),
    }


def _matching_json(asked: Optional[MatchingRequest]) -> Optional[str]:
    """The match as the JSON the boundary reads, or nothing for none: the
    partner as `_partner_wire` writes it; the SDK refuses the rest, naming
    the field from `matching`."""
    example = "{'partner': {'instant': 2447892.5, 'observer': Observer(...)}, 'partnerRole': 'BRIDE'}"
    if not isinstance(asked, Mapping):
        return _record_json(asked, "matching", example)
    written: Dict[str, Any] = dict(asked)
    partner = asked.get("partner")
    if isinstance(partner, Mapping):
        written["partner"] = _partner_wire(partner, "matching")
    return _record_json(written, "matching", example)


def _perfection_json(perfection: Optional[PerfectionRequest]) -> Optional[str]:
    """The perfection as the JSON the boundary reads, or nothing for none;
    the SDK refuses the rest, naming the field from `perfection`."""
    example = "{'house': 7}"
    if not isinstance(perfection, Mapping):
        return _record_json(perfection, "perfection", example)
    return _record_json(_written(perfection), "perfection", example)


def _lots_json(lots: Optional[Union[LotRequest, LotRules]]) -> Optional[str]:
    """The lots as the JSON the boundary reads, or nothing for none; an
    answer's rules are written as a request writes them, and the SDK
    refuses the rest, naming the field from `lots`."""
    example = "{'fortune': 'REVERSED_WHILE_MOON_UP'}"
    if not isinstance(lots, (Mapping, LotRules)):
        return _record_json(lots, "lots", example)
    return _record_json(_written(lots), "lots", example)


def _prashna(raw: Mapping[str, Any]) -> Prashna:
    """A chart's prashna from the `prashna` section's JSON, its keys made
    members and its links a year's matter."""

    def graha(key: Optional[str]) -> Optional[Graha]:
        return None if key is None else _member(Graha, key)

    def some(key: str) -> Graha:
        found: Graha = _member(Graha, key)
        return found

    timing = raw["timing"]
    mook = raw["mook"]
    links = raw["links"]
    link = raw["link"]
    tri_kala = raw["triKala"]
    graded = raw["graded"]
    score = raw["score"]
    sign = raw["numberSign"]
    return Prashna(
        rules=raw["rules"],
        verdict=PrashnaVerdict(
            clauses=tuple(
                PrashnaClause(kind=c["kind"], graha=graha(c["graha"]), favour=c["favour"])
                for c in raw["verdict"]["clauses"]
            ),
            outcome=raw["verdict"]["outcome"],
        ),
        change=raw["change"],
        timing=PrashnaTiming(
            rule=timing["rule"],
            graha=some(timing["graha"]),
            tie=timing["tie"],
            count=timing["count"],
            multiplier=timing["multiplier"],
            amount=timing["amount"],
            unit=timing["unit"],
            between=tuple(some(key) for key in timing["between"]),
        ),
        mook=PrashnaMook(
            rule=mook["rule"],
            graha=some(mook["graha"]),
            tie=mook["tie"],
            house=mook["house"],
            person=mook["person"],
            thought=mook["thought"],
        ),
        links=None if links is None else _links(links),
        link=None if link is None else _prashna_link(link),
        weak=tuple(GrahaWeakness(graha=some(w["graha"]), clauses=tuple(w["clauses"])) for w in raw["weak"]),
        tri_kala=TriKala(
            lagnesha=some(tri_kala["lagnesha"]),
            past=tuple(some(key) for key in tri_kala["past"]),
            present=tuple(some(key) for key in tri_kala["present"]),
            future=tuple(some(key) for key in tri_kala["future"]),
        ),
        graded=None
        if graded is None
        else PrashnaGraded(
            rule=graded["rule"],
            lords=tuple(graded["lords"]),
            moon_sees_lagna=graded["moonSeesLagna"],
            lagnesha_sees_lagna=graded["lagneshaSeesLagna"],
            on_lagna=tuple(some(key) for key in graded["onLagna"]),
            on_lagnesha=tuple(some(key) for key in graded["onLagnesha"]),
            moon_free=graded["moonFree"],
            grades=tuple(graded["grades"]),
            ill=tuple(some(key) for key in graded["ill"]),
        ),
        moon=MoonWeakness(rules=raw["moon"]["rules"], clauses=tuple(raw["moon"]["clauses"])),
        score=None
        if score is None
        else PrashnaScore(
            points=score["points"],
            answer=score["answer"],
            factors=tuple(PrashnaFactor(kind=f["kind"], points=f["points"]) for f in score["factors"]),
            void=score["void"],
            applying_to=graha(score["applyingTo"]),
        ),
        number_sign=None if sign is None else _member(Rashi, sign),
    )


def _rashifal_period_asked(request: Any) -> Dict[str, Any]:
    """A rashifal period as `ts_rashifal` reads it: the days by their parts,
    the place by its; every other key as written, for the SDK to refuse
    one it does not read by name."""
    if not isinstance(request, Mapping):
        raise TeistroError(
            Status.INVALID_ARG,
            "a rashifal period is a mapping, such as {'first': date, 'place': place, 'utcOffsetSeconds': 20700}",
            field="rashifal",
        )
    rest = {key: value for key, value in request.items() if key not in ("first", "last", "place", "zone")}

    def day(date: Any, what: str) -> CalendarDate:
        if not isinstance(date, CalendarDate):
            raise TeistroError(Status.INVALID_ARG, f"{what} is a CalendarDate", field=what)
        return date

    def parts(date: CalendarDate) -> Dict[str, int]:
        return {"year": date.year, "month": date.month, "day": date.day}

    first = day(request.get("first"), "first")
    place = request.get("place")
    if not isinstance(place, Observer):
        raise TeistroError(Status.INVALID_ARG, "place is an Observer", field="place")
    asked: Dict[str, Any] = {
        **rest,
        "first": parts(first),
        "calendar": first.calendar.key,
        "latitudeDeg": place.latitude_deg,
        "longitudeDeg": place.longitude_deg,
        "altitudeM": place.altitude_m,
    }
    if request.get("zone") is not None:
        asked["zone"] = json.loads(_zone_json(request["zone"]))
    if request.get("last") is not None:
        asked["last"] = parts(day(request["last"], "last"))
    if "events" in rest:
        asked["events"] = [_member_key(graha) for graha in rest["events"]]
    return asked


def _rashifal_answer(raw: Mapping[str, Any]) -> RashifalAnswer:
    """One period's answer from `ts_rashifal`'s JSON, its keys made
    members."""
    period = raw["period"]

    def transit(one: Mapping[str, Any]) -> Transit:
        return Transit(sign=_member(Rashi, one["sign"]), degrees=one["degrees"])

    def hit(one: Mapping[str, Any]) -> Hit:
        event = one["event"]
        happened: HitEvent
        if event["kind"] == "SIGN_INGRESS":
            happened = SignIngress(into=_member(Rashi, event["into"]), motion=_member(Motion, event["motion"]))
        elif event["kind"] == "STATION":
            happened = Station(turns=_member(Motion, event["turns"]))
        else:
            raise TeistroError(Status.INTERNAL, f"a rashifal reported an event this build does not know: {event['kind']}")
        return Hit(instant=one["instant"], graha=_member(Graha, one["graha"]), event=happened)

    def gochar(one: Mapping[str, Any]) -> GocharReading:
        rules = one["rules"]
        return GocharReading(
            instant=period["instant"],
            reference=GocharReference(
                from_=_member(GocharFrom, one["reference"]["from"]), sign=_member(Rashi, one["reference"]["sign"])
            ),
            rules=GocharRules(
                node_vedha=_member(NodeVedha, rules["nodeVedha"]),
                node_obstruction=_member(NodeObstruction, rules["nodeObstruction"]),
                ashtakavarga_good_from=_member(AshtakavargaGoodFrom, rules["ashtakavargaGoodFrom"]),
            ),
            grahas=tuple(
                GrahaGochar(
                    graha=_member(Graha, g["graha"]),
                    transit=transit(g["transit"]),
                    house=g["house"],
                    good_house=g["goodHouse"],
                    vedha_house=g["vedhaHouse"],
                    obstructed_by=tuple(_member(Graha, key) for key in g["obstructedBy"]),
                    verdict=_member(GocharVerdict, g["verdict"]),
                    fruition=_member(Fruition, g["fruition"]),
                    fruitful_now=g["fruitfulNow"],
                )
                for g in one["grahas"]
            ),
            ashtakavarga=None,
        )

    def reading(one: Mapping[str, Any]) -> RashiReading:
        saturn = one["saturn"]
        return RashiReading(
            rashi=_member(Rashi, one["rashi"]),
            gochar=gochar(one["gochar"]),
            saturn=SaturnStanding(house=saturn["house"], sade_sati=saturn["sadeSati"], spell=saturn["spell"]),
            events=tuple(
                RashifalEvent(
                    hit=hit(e["event"]["hit"]),
                    sign=_member(Rashi, e["event"]["sign"]),
                    house=e["house"],
                    good_house=e["goodHouse"],
                )
                for e in one["events"]
            ),
            holds=tuple(bool(kept) for kept in one["holds"]),
        )

    def score(one: Mapping[str, Any]) -> BaselineScore:
        lucky = one["lucky"]
        return BaselineScore(
            overall=one["overall"],
            band=_member(ScoreBand, one["band"]),
            areas=tuple((_member(LifeArea, area), value) for area, value in one["areas"]),
            key_influences=tuple(
                KeyInfluence(graha=_member(Graha, k["graha"]), house=k["house"], verdict=_member(GocharVerdict, k["verdict"]))
                for k in one["keyInfluences"]
            ),
            lucky=lucky_of(lucky),
        )

    def lucky_of(lucky: Mapping[str, Any]) -> LuckyElements:
        return LuckyElements(
            colour=_member(Colour, lucky["colour"]),
            number=lucky["number"],
            day=_member(Vara, lucky["day"]),
            direction=_member(Direction, lucky["direction"]),
        )

    def fact(one: Mapping[str, Any]) -> ReadingFact:
        graha = one.get("graha")
        return ReadingFact(
            fact=one["fact"],
            graha=None if graha is None else _member(Graha, graha),
            index=one.get("index"),
            area=one.get("area"),
        )

    def item(one: Mapping[str, Any]) -> ReadingItem:
        return ReadingItem(
            intent=one["intent"],
            params=dict(one["params"]),
            hedge=one["hedge"],
            caution=bool(one["caution"]),
            rests_on=tuple(fact(f) for f in one["restsOn"]),
        )

    def plan(one: Mapping[str, Any]) -> ReadingPlan:
        return ReadingPlan(
            rashi=_member(Rashi, one["rashi"]),
            period=one["period"],
            headline=item(one["headline"]),
            parts=tuple(ReadingPart(frame=p["frame"], items=tuple(item(i) for i in p["items"])) for p in one["parts"]),
            why=tuple(item(i) for i in one["why"]),
            areas=tuple(
                AreaReading(area=a["area"], score=a["score"], band=_member(ScoreBand, a["band"]), note=item(a["note"]))
                for a in one["areas"]
            ),
            best_day=one.get("bestDay"),
            lucky=lucky_of(one["lucky"]),
            syllables=tuple(one["syllables"]),
        )

    limbs = period["panchanga"]
    baseline = raw.get("baseline")
    plans = raw.get("plans")
    readings = raw.get("readings")
    return RashifalAnswer(
        period=RashifalPeriod(
            first=_serde_date(period["first"]),
            last=_serde_date(period["last"]),
            reference=_serde_date(period["reference"]),
            instant=period["instant"],
            transits=tuple(transit(one) for one in period["transits"]),
            retrograde=tuple(period["retrograde"]),
            panchanga=RashifalPanchanga(
                tithi=_member(Tithi, limbs["tithi"]),
                yoga=_member(Yoga, limbs["yoga"]),
                muhurta_yogas=limbs["muhurtaYogas"],
            ),
            readings=tuple(reading(one) for one in period["readings"]),
            scored=tuple(
                PeriodEvent(hit=hit(e["hit"]), sign=_member(Rashi, e["sign"])) for e in period["scored"]
            ),
        ),
        baseline=None if baseline is None else tuple(score(one) for one in baseline),
        plans=None if plans is None else tuple(plans),
        readings=None if readings is None else tuple(plan(one) for one in readings),
    )


def _tithi_pravesha(raw: Mapping[str, Any]) -> TithiPravesha:
    """One year from the `tithi_pravesha` section's JSON."""
    return TithiPravesha(
        year=raw["year"],
        at=raw["at"],
        solar_return=raw["solarReturn"],
        elongation_deg=raw["elongationDeg"],
        rule=raw["rule"],
        picked=raw["picked"],
        in_sign=raw["inSign"],
    )


def _masa_pravesha(raw: Mapping[str, Any]) -> MasaPravesha:
    """One instant from the `masa_pravesha` section's JSON, with its
    month's lord where one was read."""
    lord = raw.get("masesha")
    return MasaPravesha(
        year=raw["year"],
        month=raw["month"],
        day=raw["day"],
        at=raw["at"],
        sun_deg=raw["sunDeg"],
        masesha=None if lord is None else _masesha(lord),
        results=None if lord is None else _masa_phala(raw["results"]),
        dasha=None if lord is None else _masa_dasha(raw["dasha"]),
        dinesha=None if raw.get("dinesha") is None else _dinesha(raw["dinesha"]),
        day_results=None if raw.get("dayResults") is None else _dina_phala(raw["dayResults"]),
    )


def _dina_phala(raw: Mapping[str, Any]) -> DinaPhala:
    """A day's results from the section's JSON, its grahas members."""
    return DinaPhala(
        moon_state=raw["moonState"],
        houses=tuple(
            DayHouse(
                house=one["house"],
                amsha_lord=_member(Graha, one["amshaLord"]),
                clauses=tuple(one["clauses"]),
            )
            for one in raw["houses"]
        ),
        lords=tuple(
            DayLordPlace(
                office=one["office"],
                graha=_member(Graha, one["graha"]),
                house=one["house"],
                clauses=tuple(one["clauses"]),
            )
            for one in raw["lords"]
        ),
        clauses=tuple(raw["clauses"]),
    )


def _dinesha(raw: Mapping[str, Any]) -> Dinesha:
    """A day's lord from the section's JSON, read as the month's lord is."""
    seven = raw["bearers"]

    def graha(key: str) -> Graha:
        found: Graha = _member(Graha, key)
        return found

    return Dinesha(
        graha=graha(raw["graha"]),
        reading=raw["reading"],
        bearers=DayBearers(
            muntha=graha(seven["muntha"]),
            janma_lagna=graha(seven["janmaLagna"]),
            tri_rashi=graha(seven["triRashi"]),
            dina_ratri=graha(seven["dinaRatri"]),
            dina_lagna=graha(seven["dinaLagna"]),
            masa_lagna=graha(seven["masaLagna"]),
            varsha_lagna=graha(seven["varshaLagna"]),
            by_day=seven["byDay"],
        ),
        chain=_year_lord_chain(raw["chain"]),
    )


def _masa_dasha(raw: Mapping[str, Any]) -> MasaDasha:
    """A month's dasha from the section's JSON, its grahas and its sign
    members."""
    return MasaDasha(
        office=raw["office"],
        graha=_member(Graha, raw["graha"]),
        sign=_member(Rashi, raw["sign"]),
        rules=MasaDashaRules(
            sign=raw["rules"]["sign"],
            clock=raw["rules"]["clock"],
            table=raw["rules"]["table"],
        ),
        periods=tuple(
            MasaDashaPeriod(
                lord=_member(Graha, one["lord"]),
                degrees=one["degrees"],
                starts=one["starts"],
                ends=one["ends"],
            )
            for one in raw["periods"]
        ),
    )


def _masa_phala(raw: Mapping[str, Any]) -> MasaPhala:
    """A month's results from the section's JSON, its grahas members."""
    return MasaPhala(
        houses=tuple(
            MonthHouse(
                house=one["house"],
                amsha_lord=_member(Graha, one["amshaLord"]),
                lord_amsha_lord=_member(Graha, one["lordAmshaLord"]),
                clauses=tuple(one["clauses"]),
                seen_by_amsha_lord=tuple(one["seenByAmshaLord"]),
                seen_by_moon=tuple(one["seenByMoon"]),
            )
            for one in raw["houses"]
        ),
        lords=tuple(
            MonthLordPlace(
                office=one["office"],
                graha=_member(Graha, one["graha"]),
                house=one["house"],
                clauses=tuple(one["clauses"]),
            )
            for one in raw["lords"]
        ),
    )


def _masesha(raw: Mapping[str, Any]) -> Masesha:
    """A month's lord from the section's JSON, its keys made members and
    its strengths read as the year lord's are."""
    bearers, chain = raw["bearers"], raw["chain"]

    def graha(key: str) -> Graha:
        found: Graha = _member(Graha, key)
        return found

    return Masesha(
        graha=graha(raw["graha"]),
        reading=raw["reading"],
        bearers=MonthBearers(
            masa_lagna=graha(bearers["masaLagna"]),
            muntha=graha(bearers["muntha"]),
            janma_lagna=graha(bearers["janmaLagna"]),
            tri_rashi=graha(bearers["triRashi"]),
            dina_ratri=graha(bearers["dinaRatri"]),
            varsha_lagna=graha(bearers["varshaLagna"]),
            by_day=bearers["byDay"],
        ),
        chain=_year_lord_chain(chain),
    )


def _year_lord_chain(chain: Mapping[str, Any]) -> YearLord:
    """A month's or a day's chain from the section's JSON, its strengths
    read as the year lord's are."""

    def graha(key: str) -> Graha:
        found: Graha = _member(Graha, key)
        return found

    return YearLord(
        graha=graha(chain["graha"]),
        chosen=_member(VarsheshaChosen, chain["chosen"]),
        vishwa=_bala(chain["vishwa"]),
        moon_passed_over=chain["moonPassedOver"],
        claims=[
            YearClaim(
                graha=graha(claim["graha"]),
                vishwa=_bala(claim["vishwa"]),
                portfolios=claim["portfolios"],
                aspects_lagna=claim["aspectsLagna"],
            )
            for claim in chain["claims"]
        ],
    )


def _western_configuration(raw: Mapping[str, Any]) -> WesternConfiguration:
    """One shape from the `western_configurations` section's JSON, its
    catalogue keys made members."""
    apex, sign, widest = raw["apex"], raw["sign"], raw["widestFromExactDeg"]
    return WesternConfiguration(
        kind=raw["kind"],
        bodies=tuple(_member(Graha, key) for key in raw["bodies"]),
        apex=None if apex is None else _member(Graha, apex),
        sign=None if sign is None else _member(Rashi, sign),
        widest_from_exact_deg=widest,
        inside=tuple(raw["inside"]),
    )


def _sarvatobhadra(raw: Mapping[str, Any]) -> Sarvatobhadra:
    """One instant's chakra from the `sarvatobhadra` section's JSON, its
    catalogue keys made members."""

    def graha(key: str) -> Graha:
        found: Graha = _member(Graha, key)
        return found

    def star(one: Mapping[str, Any]) -> ChakraStar:
        return ChakraStar(nakshatra=_member(Nakshatra, one["nakshatra"]) if one["star"] == "NAKSHATRA" else None)

    def cell(one: Mapping[str, Any]) -> ChakraCell:
        kind = one["cell"]
        return ChakraCell(
            kind=kind,
            star=star(one["star"]) if kind == "STAR" else None,
            vowel=one.get("vowel"),
            letter=one.get("letter"),
            rashi=_member(Rashi, one["rashi"]) if kind == "RASHI" else None,
            tithi_class=_member(TithiClass, one["class"]) if kind == "TITHI" else None,
        )

    def reach(one: Mapping[str, Any]) -> VedhaReach:
        return VedhaReach(by=one["by"], line=one.get("line"), cell=cell(one["cell"]) if "cell" in one else None)

    native = raw["native"]
    return Sarvatobhadra(
        rules=raw["rules"],
        native=SarvatobhadraNative(
            nakshatra=_member(Nakshatra, native["nakshatra"]),
            rashi=_member(Rashi, native["rashi"]),
            tithi=_member(Tithi, native["tithi"]),
            vara=_member(Vara, native["vara"]),
            name=native.get("name"),
        ),
        grahas=tuple(
            GrahaVedha(
                graha=graha(g["graha"]),
                place=ChakraPlace(
                    star=star(g["place"]["star"]),
                    nakshatra=_member(Nakshatra, g["place"]["nakshatra"]),
                    pada=g["place"]["pada"],
                ),
                motion=g["motion"],
                lines=tuple(g["lines"]),
                nature=g["nature"],
                waning=g["waning"],
                joined_by=tuple(graha(key) for key in g["joinedBy"]),
                cells=tuple(reach(one) for one in g["cells"]),
                points=tuple(
                    PointStrike(point=p["point"], by=tuple(reach(one) for one in p["by"])) for p in g["points"]
                ),
            )
            for g in raw["grahas"]
        ),
        points=tuple(
            PointVedha(
                point=p["point"],
                malefics=tuple(graha(key) for key in p["malefics"]),
                benefics=tuple(graha(key) for key in p["benefics"]),
            )
            for p in raw["points"]
        ),
        malefic_points=raw["maleficPoints"],
    )


def _lalkitab(raw: Mapping[str, Any]) -> LalKitab:
    """A chart's Lal Kitab from the `lalkitab` section's JSON, its grahas
    made members."""

    def graha(key: str) -> Graha:
        found: Graha = _member(Graha, key)
        return found

    def grahas(keys: Any) -> Tuple[Graha, ...]:
        return tuple(graha(key) for key in keys)

    def pair(keys: Any) -> Tuple[Graha, Graha]:
        first, second = keys
        return (graha(first), graha(second))

    def teva(one: Mapping[str, Any]) -> LalKitabReading:
        flags = one["flags"]
        return LalKitabReading(
            planets=tuple(
                LalKitabPlanet(
                    graha=graha(p["graha"]),
                    house=p["house"],
                    dignities=tuple(p["dignities"]),
                    owners=tuple(LalKitabOwner(owner=graha(o["owner"]), regard=o["regard"]) for o in p["owners"]),
                    awake=p["awake"],
                    kayam=p["kayam"],
                    casts=tuple(
                        LalKitabCast(to=c["to"], strength=c["strength"], onto=grahas(c["onto"])) for c in p["casts"]
                    ),
                )
                for p in one["planets"]
            ),
            houses=tuple(
                LalKitabHouse(
                    house=h["house"],
                    occupants=grahas(h["occupants"]),
                    looked_at_by=tuple(
                        LalKitabLook(from_house=look["from"], strength=look["strength"]) for look in h["lookedAtBy"]
                    ),
                    awake=h["awake"],
                    waker=graha(h["waker"]),
                )
                for h in one["houses"]
            ),
            masnui=tuple(
                LalKitabMasnui(pair=pair(m["pair"]), house=m["house"], counts_as=m["countsAs"]) for m in one["masnui"]
            ),
            rinas=tuple(
                LalKitabDebt(
                    rin=d["rin"],
                    of=graha(d["of"]),
                    seated=tuple(LalKitabSeat(enemy=graha(e["enemy"]), house=e["house"]) for e in d["seated"]),
                )
                for d in one["rinas"]
            ),
            pitri=tuple(PitriState(ninth=graha(q["ninth"]), mercury=q["mercury"]) for q in one["pitri"]),
            flags=LalKitabFlags(
                ratandha=flags["ratandha"],
                nabalig=flags["nabalig"],
                dharmi=grahas(flags["dharmi"]),
                sathi=tuple(pair(two) for two in flags["sathi"]),
            ),
        )

    def year_of(one: Mapping[str, Any]) -> LalKitabYear:
        first, second, third = one["thirds"]
        return LalKitabYear(
            year=one["year"],
            ruler=graha(one["ruler"]),
            thirds=(graha(first), graha(second), graha(third)),
            annual=None if one["annual"] is None else teva(one["annual"]),
        )

    return LalKitab(
        reading=teva(raw["reading"]),
        cycle=LalKitabStart(planet=graha(raw["cycle"]["planet"]), year=raw["cycle"]["year"]),
        periods=tuple(
            LalKitabPeriod(planet=graha(p["planet"]), from_year=p["from"], to_year=p["to"]) for p in raw["periods"]
        ),
        year=None if raw["year"] is None else year_of(raw["year"]),
    )


def _research_counts(raw: Sequence[Mapping[str, Any]]) -> Tuple[ResearchGroupCount, ...]:
    """A row's charts in each group."""
    return tuple(
        ResearchGroupCount(present=c["present"], absent=c["absent"], unreadable=c["unreadable"], unstable=c["unstable"])
        for c in raw
    )


def _research_tested(answer: Mapping[str, Any]) -> ResearchTested:
    """A test's answer from `ts_research`, the provenance decoded as every
    other one is."""

    def interval(raw: Mapping[str, Any]) -> ResearchInterval:
        return ResearchInterval(estimate=raw["estimate"], low=raw["low"], high=raw["high"])

    def maybe(raw: Optional[Mapping[str, Any]]) -> Optional[ResearchInterval]:
        return None if raw is None else interval(raw)

    def pooled(raw: Optional[Mapping[str, Any]]) -> Optional[ResearchPooled]:
        if raw is None:
            return None
        return ResearchPooled(
            risk_ratio=maybe(raw["riskRatio"]),
            odds_ratio=maybe(raw["oddsRatio"]),
            homogeneity_p=raw["homogeneityP"],
        )

    def effect(raw: Optional[Mapping[str, Any]]) -> Optional[ResearchEffect]:
        if raw is None:
            return None
        return ResearchEffect(
            risk_case=interval(raw["riskCase"]),
            risk_rest=interval(raw["riskRest"]),
            risk_difference=interval(raw["riskDifference"]),
            risk_ratio=maybe(raw["riskRatio"]),
            odds_ratio=raw["oddsRatio"],
            cohen_h=raw["cohenH"],
            pooled=pooled(raw.get("pooled")),
        )

    def row(raw: Mapping[str, Any]) -> ResearchRow:
        p, adjusted = raw["p"], raw["adjusted"]
        expected, under = raw.get("expected"), raw.get("underAlpha")
        return ResearchRow(
            predicate=raw["predicate"],
            counts=_research_counts(raw["counts"]),
            observed=raw["observed"],
            p=ResearchPValue(exceed=p["exceed"], value=p["value"], low=p["low"], high=p["high"]),
            exact=raw.get("exact"),
            adjusted=ResearchAdjusted(
                max_t=adjusted["maxT"],
                holm=adjusted["holm"],
                bonferroni=adjusted["bonferroni"],
                bh=adjusted["bh"],
                by=adjusted["by"],
            ),
            effect=effect(raw.get("effect")),
            expected=None
            if expected is None
            else ResearchExpectation(
                observed=expected["observed"], expected=expected["expected"], ratio=expected.get("ratio")
            ),
            under_alpha=None
            if under is None
            else ResearchUnderAlpha(
                raw=under["raw"],
                max_t=under["maxT"],
                holm=under["holm"],
                bonferroni=under["bonferroni"],
                bh=under["bh"],
                by=under["by"],
            ),
        )

    value = answer["value"]
    return ResearchTested(
        rows=tuple(row(one) for one in value["rows"]),
        permutations=value["permutations"],
        resolution=value["resolution"],
        enumerated=value["enumerated"],
        shuffle=value["shuffle"],
        provenance=decode_provenance(answer["provenance"]),
    )


def _pakshi_day(raw: Mapping[str, Any]) -> PakshiDay:
    """One day of `ts_pakshi`'s answer, its catalogue keys made members and
    Pancha Pakshi's own words kept as the library spells them."""

    def span(one: Mapping[str, Any]) -> PakshiSpan:
        return PakshiSpan(from_=one["from"], to=one["to"])

    reading = raw["reading"]
    if reading is None:
        return PakshiDay(date=_serde_date(raw["date"]), reading=None)
    day = reading["day"]
    first, second = reading["eaters"]
    return PakshiDay(
        date=_serde_date(raw["date"]),
        reading=PakshiReading(
            day=PakshiDayBounds(
                sunrise=day["sunrise"],
                sunset=day["sunset"],
                next_sunrise=day["nextSunrise"],
                vara=_member(Vara, day["vara"]),
                paksha=_member(Paksha, day["paksha"]),
            ),
            bird=reading["bird"],
            death_bird=reading["deathBird"],
            dead_today=reading["deadToday"],
            eaters=(first, second),
            yamas=tuple(
                PakshiYama(
                    half=yama["half"],
                    yama=yama["yama"],
                    span=span(yama["span"]),
                    activity=yama["activity"],
                    quality=yama["quality"],
                    subs=tuple(
                        PakshiSub(
                            activity=sub["activity"],
                            owner=sub["owner"],
                            share=sub["share"],
                            owner_is=sub["ownerIs"],
                            span=span(sub["span"]),
                        )
                        for sub in yama["subs"]
                    ),
                )
                for yama in reading["yamas"]
            ),
        ),
    )


def _lalkitab_json(asked: Optional[LalKitabRequest]) -> Optional[str]:
    """A Lal Kitab request written down, its cycle's graha as the key the
    boundary reads; nothing where none was given."""
    if asked is None:
        return None
    if not isinstance(asked, Mapping):
        return _record_json(asked, "lalkitab", "{'year': 30}")
    record: dict[str, Any] = dict(asked)
    cycle = record.get("cycle")
    if isinstance(cycle, Mapping):
        record["cycle"] = {**cycle, "planet": _member_key(cycle.get("planet"))}
    return json.dumps(record)


def _remedies(raw: Mapping[str, Any]) -> Remedies:
    """A chart's remedies from the `remedies` section's JSON, its keys made
    members."""

    def graha(key: str) -> Graha:
        found: Graha = _member(Graha, key)
        return found

    def rashi(key: str) -> Rashi:
        found: Rashi = _member(Rashi, key)
        return found

    def devotions(raw: Any) -> Tuple[Devotion, ...]:
        return tuple(
            Devotion(graha=graha(d["graha"]), deities=tuple(d["deities"]), verse=d["verse"], with_ketu=d["withKetu"])
            for d in raw
        )

    def devata(one: Mapping[str, Any]) -> IshtaDevata:
        return IshtaDevata(
            rules=one["rules"],
            sign=rashi(one["sign"]),
            devotions=devotions(one["devotions"]),
            minor=tuple(graha(key) for key in one["minor"]),
        )

    def amatya_devata(one: Mapping[str, Any]) -> AmatyaDevata:
        return AmatyaDevata(
            twelfth=devata(one["twelfth"]),
            sign=rashi(one["sign"]),
            house=one["house"],
            joined=devotions(one["joined"]),
        )

    functional = raw["functional"]
    antardasha = raw["subjects"]["antardasha"]
    devatas = raw["ishtaDevata"]
    return Remedies(
        rules=raw["rules"],
        functional=Functional(
            lagna=rashi(functional["lagna"]),
            scheme=functional["scheme"],
            rows=tuple(
                FunctionalRow(
                    graha=graha(row["graha"]),
                    houses=tuple(row["houses"]),
                    clauses=tuple(FunctionalClause(kind=c["kind"], house=c["house"]) for c in row["clauses"]),
                    nature=row["nature"],
                )
                for row in functional["rows"]
            ),
            yogakarakas=tuple(graha(key) for key in functional["yogakarakas"]),
            marakas=tuple(graha(key) for key in functional["marakas"]),
            badhaka=Badhaka(house=functional["badhaka"]["house"], lord=graha(functional["badhaka"]["lord"])),
        ),
        subjects=RemedySubjects(
            subjects=tuple(
                RemedySubject(graha=graha(one["graha"]), reasons=tuple(one["reasons"]))
                for one in raw["subjects"]["subjects"]
            ),
            antardasha=None if antardasha is None else _antardasha_shanti(antardasha),
        ),
        shantis=tuple(_shanti(one) for one in raw["shantis"]),
        ishta_devata=IshtaDevatas(
            atmakaraka=graha(devatas["atmakaraka"]),
            karakamsha=rashi(devatas["karakamsha"]),
            in_rasi=devata(devatas["inRasi"]),
            in_navamsha=devata(devatas["inNavamsha"]),
            amatya=AmatyaDevatas(
                graha=graha(devatas["amatya"]["graha"]),
                amsha=rashi(devatas["amatya"]["amsha"]),
                in_rasi=amatya_devata(devatas["amatya"]["inRasi"]),
                in_navamsha=amatya_devata(devatas["amatya"]["inNavamsha"]),
            ),
        ),
    )


def _antardasha_shanti(raw: Mapping[str, Any]) -> AntardashaShanti:
    """The running antardaśā's śānti from the `remedies` section's JSON."""
    printed = raw["shanti"]
    return AntardashaShanti(
        shanti=DashaShanti(
            mahadasha=_member(Graha, printed["mahadasha"]),
            antardasha=_member(Graha, printed["antardasha"]),
            chapter=printed["chapter"],
            verses=printed["verses"],
            page=printed["page"],
            conditions=tuple(printed["conditions"]),
            remedies=tuple(printed["remedies"]),
        ),
        holds=tuple(raw["holds"]),
    )


def _shanti(raw: Mapping[str, Any]) -> Shanti:
    """One graha's śānti from the `remedies` section's JSON."""
    direction = raw["direction"]
    return Shanti(
        graha=_member(Graha, raw["graha"]),
        image=raw["image"],
        rik=raw["rik"],
        japa_thousands=raw["japaThousands"],
        samidh=raw["samidh"],
        food=raw["food"],
        dakshina=raw["dakshina"],
        gem=raw["gem"],
        substance=raw["substance"],
        direction=None if direction is None else _member(Direction, direction),
        mandala=raw["mandala"],
    )


def _rectification(raw: Mapping[str, Any]) -> Rectification:
    """A chart's rectification from the `rectification` section's JSON, its
    keys made members and each reading not asked for `None`."""
    purified = raw.get("purified")
    conception = raw.get("conception")
    circumstance = raw.get("circumstance")
    baseline = raw.get("baseline")
    svarodaya = raw.get("svarodaya")
    sensitivity = raw.get("sensitivity")
    return Rectification(
        purified=None if purified is None else _purified(purified),
        conception=None if conception is None else _conception(conception),
        circumstance=None if circumstance is None else _circumstance(circumstance),
        baseline=None if baseline is None else _rectification_baseline(baseline),
        svarodaya=None if svarodaya is None else _svarodaya(svarodaya),
        sensitivity=None if sensitivity is None else _sensitivity(sensitivity),
    )


def _sensitivity(raw: Mapping[str, Any]) -> Sensitivity:
    """A chart's birth-time sensitivity, from its JSON, its keys made
    members."""

    def pada(one: Mapping[str, Any]) -> SensitivityPada:
        return SensitivityPada(nakshatra=_member(Nakshatra, one["nakshatra"]), pada=one["pada"])

    def sign_fact(one: Mapping[str, Any]) -> SignFact:
        def change(side: Optional[Mapping[str, Any]]) -> Optional[SignChange]:
            if side is None:
                return None
            return SignChange(at=side["at"], minutes=side["minutes"], to=_rashi(side["to"]))

        return SignFact(value=_rashi(one["value"]), earlier=change(one["earlier"]), later=change(one["later"]))

    def pada_fact(one: Mapping[str, Any]) -> PadaFact:
        def change(side: Optional[Mapping[str, Any]]) -> Optional[PadaChange]:
            if side is None:
                return None
            return PadaChange(at=side["at"], minutes=side["minutes"], to=pada(side["to"]))

        return PadaFact(value=pada(one["value"]), earlier=change(one["earlier"]), later=change(one["later"]))

    def lords(keys: Sequence[str]) -> Tuple[Graha, ...]:
        return tuple(_graha(key) for key in keys)

    def lords_fact(one: Mapping[str, Any]) -> LordsFact:
        def change(side: Optional[Mapping[str, Any]]) -> Optional[LordsChange]:
            if side is None:
                return None
            return LordsChange(at=side["at"], minutes=side["minutes"], to=lords(side["to"]))

        return LordsFact(value=lords(one["value"]), earlier=change(one["earlier"]), later=change(one["later"]))

    span = raw["span"]
    grid = raw["grid"]
    dasha = raw.get("dasha")
    return Sensitivity(
        birth=raw["birth"],
        span=(span["from"], span["to"]),
        precision_seconds=raw["precisionSeconds"],
        grid=PurifierGrid(step_days=grid["stepDays"], cells=grid["cells"]),
        lagna_sign=sign_fact(raw["lagnaSign"]),
        lagna_pada=pada_fact(raw["lagnaPada"]),
        vargas=tuple(
            VargaLagna(varga=_member(Varga, one["varga"]), lagna=sign_fact(one["lagna"])) for one in raw["vargas"]
        ),
        moon_pada=pada_fact(raw["moonPada"]),
        dasha=None
        if dasha is None
        else RunningDasha(
            at=dasha["at"],
            system=_member(DashaSystem, dasha["system"]),
            lords=lords_fact(dasha["lords"]),
        ),
        cusps=tuple(CuspSign(house=one["house"], sign=sign_fact(one["sign"])) for one in raw["cusps"]),
    )


def _svarodaya_run(raw: Mapping[str, Any]) -> SvarodayaRun:
    """One Svarodaya run, from its JSON."""
    return SvarodayaRun(
        from_jd=raw["from"],
        to_jd=raw["to"],
        nadi=raw["nadi"],
        turn=raw["turn"],
        tattva=raw["tattva"],
        sex=raw["sex"],
    )


def _svarodaya(raw: Mapping[str, Any]) -> SvarodayaAround:
    """The Shiva Svarodaya around a chart's instant, from its JSON, its tithi
    made a member."""
    at = raw["at"]
    start, end = at["junctions"]
    tithi: Tithi = _member(Tithi, at["tithi"])
    return SvarodayaAround(
        at=Svarodaya(
            sunrise=at["sunrise"],
            next_sunrise=at["nextSunrise"],
            tithi=tithi,
            sunrise_nadi=at["sunriseNadi"],
            run=_svarodaya_run(at["run"]),
            junctions=(start, end),
        ),
        runs=tuple(_svarodaya_run(one) for one in raw["runs"]),
    )


def _rashi(key: str) -> Rashi:
    """A sign by its bare key."""
    found: Rashi = _member(Rashi, key)
    return found


def _nakshatra(key: Optional[str]) -> Optional[Nakshatra]:
    """A nakshatra by its bare key, or `None` for none."""
    found: Optional[Nakshatra] = None if key is None else _member(Nakshatra, key)
    return found


def _graha(key: str) -> Graha:
    """A graha by its bare key."""
    found: Graha = _member(Graha, key)
    return found


def _purifier_verdict(raw: Mapping[str, Any]) -> PurifierVerdict:
    """The purifier's verdict at an instant, from its JSON."""
    return PurifierVerdict(
        clauses=tuple(
            PurifierClause(
                purifier=c["purifier"],
                reference=c["reference"],
                sign=_rashi(c["sign"]),
                lagna=_rashi(c["lagna"]),
                house=c["house"],
                held=c["held"],
                counted=c["counted"],
            )
            for c in raw["clauses"]
        ),
        pure=raw["pure"],
    )


def _purified(raw: Mapping[str, Any]) -> Purified:
    """What the purifier leaves standing, from its JSON."""

    def run(one: Mapping[str, Any]) -> PurifierRun:
        return PurifierRun(from_jd=one["from"], to_jd=one["to"], verdict=_purifier_verdict(one["verdict"]))

    grid = raw["grid"]
    return Purified(
        intervals=tuple(run(one) for one in raw["intervals"]),
        removed=tuple(run(one) for one in raw["removed"]),
        edges=tuple(raw["edges"]),
        grid=PurifierGrid(step_days=grid["stepDays"], cells=grid["cells"]),
    )


def _conception(raw: Mapping[str, Any]) -> Conception:
    """The conception reports, from their JSON."""
    house = raw["pranapadaHouse"]
    nisheka = raw["nisheka"]
    count = nisheka["count"]
    points = count["points"]
    span = count["span"]
    written = span["written"]
    moon = raw["moon"]
    predicted = moon["predicted"]
    return Conception(
        birth=raw["birth"],
        pranapada_house=PranapadaHouse(
            pranapada_deg=house["pranapadaDeg"],
            lagna_deg=house["lagnaDeg"],
            house=house["house"],
            auspicious=house["auspicious"],
        ),
        nisheka=Nisheka(
            count=NishekaCount(
                points=NishekaPoints(
                    mandi_deg=points["mandiDeg"],
                    saturn_deg=points["saturnDeg"],
                    lagna_deg=points["lagnaDeg"],
                    ninth_deg=points["ninthDeg"],
                    lagna_lord_deg=points["lagnaLordDeg"],
                    moon_deg=points["moonDeg"],
                ),
                span=NishekaSpan(
                    saturn_to_mandi_deg=span["saturnToMandiDeg"],
                    lagna_to_ninth_deg=span["lagnaToNinthDeg"],
                    moon_added_deg=span["moonAddedDeg"],
                    arc_deg=span["arcDeg"],
                    written=MonthsBefore(
                        months=written["months"],
                        days=written["days"],
                        ghatis=written["ghatis"],
                        palas=written["palas"],
                    ),
                    days_before=span["daysBefore"],
                ),
                instant=count["instant"],
                days_per_birth_minute=count["daysPerBirthMinute"],
            ),
            lagna_deg=nisheka["lagnaDeg"],
            verdict=_purifier_verdict(nisheka["verdict"]),
        ),
        moon=ConceptionMoon(
            predicted=MoonCount(
                dvadashamsha=predicted["dvadashamsha"],
                sign=_rashi(predicted["sign"]),
                nakshatra=_nakshatra(predicted["nakshatra"]),
            ),
            moon_sign=_rashi(moon["moonSign"]),
            moon_nakshatra=_nakshatra(moon["moonNakshatra"]),
            sign_agrees=moon["signAgrees"],
            nakshatra_agrees=moon["nakshatraAgrees"],
            rising=_rashi(moon["rising"]),
            predicted_part=moon["predictedPart"],
            born_by_day=moon["bornByDay"],
            part_agrees=moon["partAgrees"],
            risen_fraction=moon["risenFraction"],
            elapsed_fraction=moon["elapsedFraction"],
        ),
    )


def _circumstance(raw: Mapping[str, Any]) -> Circumstance:
    """*Brihat Jataka* ch. V's circumstances, from their JSON."""
    sky = raw["sky"]
    father = raw["father"]
    presentation = raw["presentation"]
    lamp = raw["lamp"]
    attending = raw["attending"]
    return Circumstance(
        sky=BirthSky(
            lagna_deg=sky["lagnaDeg"],
            grahas_deg=tuple(sky["grahasDeg"]),
            lord_retrograde=sky["lordRetrograde"],
        ),
        father=FatherReading(
            moon_aspect=father["moonAspect"],
            unseen=father["unseen"],
            saturn_rising=father["saturnRising"],
            mars_setting=father["marsSetting"],
            moon_hemmed=father["moonHemmed"],
            away=father["away"],
            whereabouts=father["whereabouts"],
            sun_house=father["sunHouse"],
        ),
        presentation=PresentationReading(
            by=presentation["by"],
            rising=presentation["rising"],
            lord=_graha(presentation["lord"]),
            lord_retrograde=presentation["lordRetrograde"],
            foretold=presentation["foretold"],
        ),
        lamp=Lamp(
            oil=lamp["oil"],
            oil_level=lamp["oilLevel"],
            wick=lamp["wick"],
            wick_level=lamp["wickLevel"],
        ),
        attending=Attending(
            between=tuple(_graha(key) for key in attending["between"]),
            visible=tuple(_graha(key) for key in attending["visible"]),
            inside=attending["inside"],
            outside=attending["outside"],
        ),
        weights=tuple(
            CircumstanceWeight(indication=w["indication"], agrees=w["agrees"]) for w in raw["weights"]
        ),
    )


def _stage_note(raw: Mapping[str, Any]) -> StageNote:
    """A baseline stage's note by its `kind`, or a refusal naming one this
    build does not know."""
    kind = raw["kind"]
    if kind == "TATTVA_SEX":
        return TattvaSexNote(
            sex=raw["sex"], admitted_minutes=raw["admittedMinutes"], penalised=raw["penalised"], of=raw["of"]
        )
    if kind == "REPORTED_TIME":
        return ReportedTimeNote(accuracy=raw["accuracy"], uncertainty_minutes=raw["uncertaintyMinutes"])
    if kind == "EVENT_FIT":
        return EventFitNote(
            event=raw["event"],
            id=raw.get("id"),
            event_kind=raw["eventKind"],
            lords=tuple(_graha(key) for key in raw["lords"]),
            contribution=raw["contribution"],
        )
    raise TeistroError(Status.INTERNAL, f"the library drew a stage note this build does not know: {kind}")


def _rectification_baseline(raw: Mapping[str, Any]) -> BaselineAnswer:
    """The baseline engine's cascade, from its JSON."""
    return BaselineAnswer(
        window=_interval(raw["window"]),
        sunrise=raw["sunrise"],
        intervals=tuple(_interval(one) for one in raw["intervals"]),
        interval_width_minutes=raw["intervalWidthMinutes"],
        resolution_minutes=raw["resolutionMinutes"],
        suggested=raw["suggested"],
        concentration=raw["concentration"],
        candidates=tuple(
            RankedCandidate(
                at=c["at"],
                probability=c["probability"],
                log_posterior=c["logPosterior"],
                lagna=_rashi(c["lagna"]),
                lagna_nakshatra=_member(Nakshatra, c["lagnaNakshatra"]),
            )
            for c in raw["candidates"]
        ),
        stages=tuple(
            StageOutcome(
                stage=s["stage"],
                applied=s["applied"],
                flat=s["flat"],
                resolution_minutes=s["resolutionMinutes"],
                notes=tuple(_stage_note(note) for note in s["notes"]),
            )
            for s in raw["stages"]
        ),
        events_used=raw["eventsUsed"],
        events_held_out=raw["eventsHeldOut"],
        hold_out=tuple(
            HeldOutEvent(
                event=h["event"],
                kind=h["kind"],
                score_at_fit=h["scoreAtFit"],
                baseline=h["baseline"],
                supported=h["supported"],
            )
            for h in raw["holdOut"]
        ),
    )


def _prashna_link(raw: Mapping[str, Any]) -> PrashnaLink:
    """A prashna's link as the boundary's JSON writes it."""

    def offices(one: Mapping[str, Any]) -> TajikaOffices:
        return TajikaOffices(
            graha=_member(Graha, one["graha"]), held=tuple(one["held"]), adhikara=one["adhikara"]
        )

    yoga = raw["yoga"]
    through = raw["through"]
    grade = raw["kamboola"]
    return PrashnaLink(
        kind=raw["kind"],
        meaning=raw["meaning"],
        yoga=None if yoga is None else _member(YearYoga, yoga),
        through=None if through is None else _member(Graha, through),
        kamboola=None
        if grade is None
        else KamboolaGrade(
            rules=grade["rules"],
            moon=offices(grade["moon"]),
            lagnesha=offices(grade["lagnesha"]),
            karyesha=offices(grade["karyesha"]),
            pair=grade["pair"],
        ),
        moonless=raw["moonless"],
        samarasimha=tuple(raw["samarasimha"]),
    )


def _links(raw: Mapping[str, Any]) -> PrashnaLinks:
    """Tajika's sixteen yogas for one matter as the boundary's JSON writes
    them, in the shape `_matters` gives a year's."""

    def graha(key: Optional[str]) -> Optional[Graha]:
        return None if key is None else _member(Graha, key)

    def pair(one: Optional[Mapping[str, Any]]) -> Optional[TajikaBetween]:
        if one is None:
            return None
        yoga = one["yoga"]
        return TajikaBetween(
            faster=_member(Graha, one["faster"]),
            slower=_member(Graha, one["slower"]),
            drishti=_member(TajikaDrishti, one["drishti"]),
            yoga=None if yoga is None else _member(TajikaYoga, yoga),
            orb_deg=float(one["orbDeg"]),
            apart_deg=float(one["apartDeg"]),
        )

    def afflicted(one: Mapping[str, Any]) -> List[Affliction]:
        clauses = (("RETROGRADE", "retrograde"), ("COMBUST", "combust"), ("DEBILITATED", "debilitated"),
                   ("TRIKA", "trika"), ("UNDER_MALEFIC", "underMalefic"))
        return [_member(Affliction, key) for key, name in clauses if one[name]]

    def held(one: Mapping[str, Any]) -> HeldYearYoga:
        legs = one["legs"]
        afflictions = one["afflictions"]
        first, second = (None, None) if legs is None else (pair(legs[0]), pair(legs[1]))
        return HeldYearYoga(
            yoga=_member(YearYoga, one["yoga"]),
            between=pair(one["between"]),
            through=graha(one["through"]),
            entering=graha(one["entering"]),
            legs=None if first is None or second is None else (first, second),
            afflictions=None
            if afflictions is None
            else Afflictions(lagnesha=afflicted(afflictions[0]), karyesha=afflicted(afflictions[1])),
        )

    states = raw["states"]
    return PrashnaLinks(
        house=raw["house"],
        sign=_member(Rashi, raw["sign"]),
        lagnesha=_member(Graha, raw["lagnesha"]),
        karyesha=_member(Graha, raw["karyesha"]),
        same_lord=raw["sameLord"],
        between=pair(raw["between"]),
        held=[held(one) for one in raw["held"]],
        unanswered=[_member(YearYoga, key) for key in raw["unanswered"]],
        states=None
        if states is None
        else AnnualStatesRead(
            retrograde=tuple(_member(Graha, key) for key in states["retrograde"]),
            combust=tuple(_member(Graha, key) for key in states["combust"]),
        ),
    )


def _kp_reading(raw: Mapping[str, Any]) -> KpReading:
    """A chart's KP reading from the `kp` section's JSON, its keys made
    members."""

    def graha(key: str) -> Graha:
        found: Graha = _member(Graha, key)
        return found

    def grahas(keys: Sequence[str]) -> Tuple[Graha, ...]:
        return tuple(graha(key) for key in keys)

    def level(raw: Mapping[str, Any]) -> KpLevel:
        return KpLevel(lord=graha(raw["lord"]), span=KpSpan(start=raw["span"]["start"], end=raw["span"]["end"]))

    def lords(raw: Mapping[str, Any]) -> KpLords:
        return KpLords(sign=graha(raw["sign"]), star=level(raw["star"]), sub=level(raw["sub"]), sub_sub=level(raw["subSub"]))

    def rejection(raw: Optional[Mapping[str, Any]]) -> Optional[KpRejection]:
        return None if raw is None else KpRejection(retrograde=graha(raw["retrograde"]), by_star=raw["byStar"])

    def reason(raw: Mapping[str, Any]) -> KpReason:
        if raw["kind"] == "AGENT":
            return KpReason(kind="AGENT", of=graha(raw["of"]), by=raw["by"])
        return KpReason(kind=raw["kind"])

    chart, significators, ruling = raw["chart"], raw["significators"], raw["ruling"]
    return KpReading(
        chart=KpChart(
            system=_member(HouseSystem, chart["system"]),
            cusps=tuple(
                KpCusp(house=c["house"], longitude=c["longitude"], lords=lords(c["lords"])) for c in chart["cusps"]
            ),
            planets=tuple(
                KpPlanet(
                    graha=graha(p["graha"]),
                    longitude=p["longitude"],
                    retrograde=p["retrograde"],
                    house=p["house"],
                    lords=lords(p["lords"]),
                )
                for p in chart["planets"]
            ),
        ),
        significators=KpSignificators(
            houses=tuple(
                KpHouseSignificators(
                    house=h["house"],
                    in_occupants_stars=grahas(h["inOccupantsStars"]),
                    occupants=grahas(h["occupants"]),
                    in_lords_star=grahas(h["inLordsStar"]),
                    lord=graha(h["lord"]),
                    conjoined=grahas(h["conjoined"]),
                    aspected=grahas(h["aspected"]),
                    intercepted=tuple(_member(Rashi, key) for key in h["intercepted"]),
                )
                for h in significators["houses"]
            ),
            nodes=tuple(
                KpNodeAgency(
                    node=graha(n["node"]),
                    conjoined=grahas(n["conjoined"]),
                    star_lord=graha(n["starLord"]),
                    aspecting=grahas(n["aspecting"]),
                    sign_lord=graha(n["signLord"]),
                )
                for n in significators["nodes"]
            ),
        ),
        ruling=KpRuling(
            rulers=tuple(
                KpRuler(
                    graha=graha(r["graha"]),
                    reasons=tuple(reason(why) for why in r["reasons"]),
                    retrograde=r["retrograde"],
                    rejected_by=rejection(r["rejectedBy"]),
                    rejected_by_sub=rejection(r["rejectedBySub"]),
                )
                for r in ruling["rulers"]
            ),
            rules=KpRulingRules(
                count=ruling["rules"]["count"],
                node_rulers=ruling["rules"]["nodeRulers"],
                retrograde_rejection=ruling["rules"]["retrogradeRejection"],
            ),
        ),
    )


def _muhurta_json(muhurta: Optional[MuhurtaRequest]) -> Optional[str]:
    """The muhurta search as the JSON the boundary reads, or nothing for
    none. A member is written as its full key and a clause an answer gave
    as its tag and fields, so a caller can hand back what it was given; the
    rest is refused by the SDK, naming the field from `muhurta`."""
    example = "{'rules': 'RAMAN_MARRIAGE'}"
    if not isinstance(muhurta, Mapping):
        return _record_json(muhurta, "muhurta", example)
    written: Mapping[str, Any] = _written(muhurta)
    return _record_json(written, "muhurta", example)


def _camel(name: str) -> str:
    """A field's name as JSON spells it: `capped_at` as `cappedAt`, and
    `with_`, a keyword's escape, as `with`."""
    head, *rest = name.rstrip("_").split("_")
    return head + "".join(part.title() for part in rest)


def _written(value: Any) -> Any:
    """A request value as JSON writes it: a member as its full key, a clause
    as its tag and fields, a natal point as an answer's `to` spells it, a
    record's fields camel-cased."""
    if isinstance(value, NatalPoint):
        return {"point": value.point} if value.graha is None else {"point": value.point, "graha": value.graha.full_key}
    if isinstance(value, Catalogued):
        return value.full_key
    if isinstance(value, Member):
        return value.key
    if isinstance(value, MuhurtaClauseKind):
        return {"clause": value.CLAUSE, **{_camel(f.name): _written(getattr(value, f.name)) for f in dataclass_fields(value)}}
    if isinstance(value, (AccidentalRules, AccidentalScores)):
        return value._record()
    if isinstance(value, (MuhurtaPada, TaraReading, AlmutenRules, LotRules, ConsiderationRules, PerfectionRules)):
        return {_camel(f.name): _written(getattr(value, f.name)) for f in dataclass_fields(value)}
    if isinstance(value, Mapping):
        return {key: _written(inner) for key, inner in value.items()}
    if isinstance(value, (list, tuple)):
        return [_written(inner) for inner in value]
    return value


def _read_as(hint: Any, raw: Any) -> Any:
    """A clause field from the `muhurta` section's JSON, by the field's own
    type: a member from its full key, a tuple of them, or a record. One
    reader for thirty kinds, so a kind added is a class and nothing else."""
    if isinstance(hint, type) and issubclass(hint, Member):
        return _member(hint, raw)
    if getattr(hint, "__origin__", None) is tuple:
        return tuple(_read_as(hint.__args__[0], inner) for inner in raw)
    if hint is MuhurtaPada or hint is TaraReading:
        return _read_record(hint, raw)
    return raw


def _read_record(cls: Any, raw: Mapping[str, Any]) -> Any:
    """A record's fields read by their types, JSON's camel-cased names
    matched to the class's."""
    hints = get_type_hints(cls)
    return cls(**{f.name: _read_as(hints[f.name], raw[_camel(f.name)]) for f in dataclass_fields(cls)})


def _clause_kind(raw: Mapping[str, Any]) -> MuhurtaClauseKind:
    """A clause kind from its tagged JSON."""
    kind = MUHURTA_CLAUSES.get(raw["clause"])
    if kind is None:
        raise TeistroError(Status.INTERNAL, f"the library drew a clause this build does not know: {raw['clause']}")
    found: MuhurtaClauseKind = _read_record(kind, raw)
    return found


def _interval(raw: Mapping[str, Any]) -> Interval:
    return Interval(from_jd=raw["from"], to_jd=raw["to"])


def _serde_date(raw: Mapping[str, Any]) -> CalendarDate:
    """A date as the Rust types serialise it inside a JSON section (a muhurta
    answer's closed day, a festival's day), in this binding's own shape:
    the era beside its year, the resolution by name with a divergent one's
    computed day."""
    resolution = raw["resolution"]
    divergent = resolution["kind"] == "DIVERGENT"
    era = raw.get("era")
    return CalendarDate(
        calendar=_member(Calendar, raw["calendar"]),
        year=raw["year"],
        era_year=0 if era is None else era["year"],
        month=raw["month"],
        day=raw["day"],
        resolution=_member(Resolution, resolution["kind"]),
        computed_month=resolution["computed"]["month"] if divergent else 0,
        computed_day=resolution["computed"]["day"] if divergent else 0,
        leap=None if raw.get("leap") is None else _member(Leap, raw["leap"]),
        era=None if era is None else _member(Era, era["era"]),
    )


def _muhurta_answer(text: str) -> MuhurtaAnswer:
    """The `muhurta` section: the envelope's value, its members resolved,
    with the provenance beside it."""
    envelope = json.loads(text)
    value = envelope["value"]

    def window(raw: Mapping[str, Any]) -> MuhurtaWindow:
        score = raw["score"]
        return MuhurtaWindow(
            at=_interval(raw["at"]),
            clauses=tuple(MuhurtaClause(kind=_clause_kind(c), at=_interval(c["at"])) for c in raw["clauses"]),
            barred_by=tuple(bar if isinstance(bar, str) else _clause_kind(bar) for bar in raw["barredBy"]),
            score=None
            if score is None
            else MuhurtaScore(
                value=score["value"],
                factors=tuple(
                    MuhurtaFactor(
                        dimension=f["dimension"],
                        weight=f["weight"],
                        graha=None if f["graha"] is None else _member(Graha, f["graha"]),
                    )
                    for f in score["factors"]
                ),
                capped_at=score["cappedAt"],
            ),
        )

    return MuhurtaAnswer(
        windows=tuple(window(w) for w in value["windows"]),
        closed=tuple(
            ClosedDay(date=_serde_date(d["date"]), by=tuple(_member(BlackoutKind, k) for k in d["by"]))
            for d in value["closed"]
        ),
        days_judged=value["daysJudged"],
        days_cut=value["daysCut"],
        windows_blacked_out=value["windowsBlackedOut"],
        ranking=value["ranking"],
        unjudged=tuple(MuhurtaUnjudged(what=u["what"], why=u["why"]) for u in value["unjudged"]),
        reasons=tuple(
            MuhurtaReasons(
                line=MuhurtaReasonLine(intent=r["line"]["intent"], params=dict(r["line"]["params"])),
                reasons=tuple(
                    MuhurtaReason(
                        intent=one["intent"],
                        params=dict(one["params"]),
                        side=one["side"],
                        key=one["key"],
                        clause=one.get("clause"),
                    )
                    for one in r["reasons"]
                ),
            )
            for r in value.get("reasons", ())
        ),
        provenance=decode_provenance(envelope["provenance"]),
    )


def _festivals_json(festivals: Optional[FestivalRequest]) -> Optional[str]:
    """The festival rules as the JSON the boundary reads, or nothing for
    none; a member is written as its full key, and the rest is refused by
    the SDK, naming the field from `festivals`."""
    example = "{'rules': 'DHARMASINDHU'}"
    if not isinstance(festivals, Mapping):
        return _record_json(festivals, "festivals", example)
    written: Mapping[str, Any] = _written(festivals)
    return _record_json(written, "festivals", example)


def _festival_extent(raw: Mapping[str, Any]) -> FestivalExtent:
    """One day's extent of a rite's window, as a festival answer writes it."""
    return FestivalExtent(day=_serde_date(raw["day"]), window=_interval(raw["window"]), held=raw["held"])

def _festival_observance(raw: Mapping[str, Any]) -> FestivalObservance:
    """An observance as a festival answer writes it: the festivals section's
    and each side of a festival disagreement's."""
    earlier, later = raw["extents"]
    decided = raw["decidedBy"]
    return FestivalObservance(
        rule=raw["rule"],
        day=_serde_date(raw["day"]),
        tithi=_interval(raw["tithi"]),
        month=_member(Masa, raw["month"]),
        adhika=raw["adhika"],
        case=raw["case"],
        extents=(_festival_extent(earlier), _festival_extent(later)),
        decided_by=FestivalDecided(
            by=decided["by"],
            index=decided.get("index"),
            rule=decided.get("rule"),
            days=decided.get("days"),
            pierced=decided.get("pierced"),
            excess=decided.get("excess"),
        ),
        choice=raw["choice"],
        margin_seconds=float(raw["marginSeconds"]),
        parana=tuple(_vrata_parana(time) for time in raw.get("parana", ())),
        published=_published(raw),
        sait=_sait(raw["sait"]) if raw.get("sait") is not None else None,
        moonrise=_festival_moonrise(raw["moonrise"]) if raw.get("moonrise") is not None else None,
        malamasa=_malamasa(raw["malamasa"]) if raw.get("malamasa") is not None else None,
        begins_after_sunrise=bool(raw.get("beginsAfterSunrise", False)),
    )


def _malamasa(raw: Mapping[str, Any]) -> Malamasa:
    """The month rule an observance carries, as a festival answer writes it."""
    return Malamasa(clause=raw["clause"], source=raw["source"])


def _festival_moonrise(raw: Mapping[str, Any]) -> FestivalMoonrise:
    """An observance's moonrise as a festival answer writes it."""
    place = raw["place"]
    return FestivalMoonrise(
        at=float(raw["at"]),
        place=Observer(
            longitude_deg=Longitude(place["longitude"]),
            latitude_deg=Latitude(place["latitude"]),
            altitude_m=Altitude(place["altitude"]),
        ),
    )


def _sait(raw: Mapping[str, Any]) -> FestivalSait:
    """A sait as a festival answer writes it."""
    def sign(key: Optional[str]) -> Optional[Rashi]:
        return None if key is None else _member(Rashi, key)

    return FestivalSait(
        window=int(raw["window"]),
        within=_interval(raw["within"]),
        candidates=tuple(
            FestivalSaitCandidate(
                span=_interval(c["span"]),
                whole=c["whole"],
                lagna=sign(c.get("lagna")),
                navamsa=sign(c.get("navamsa")),
            )
            for c in raw["candidates"]
        ),
        chosen=raw.get("chosen"),
        at=float(raw["at"]) if raw.get("at") is not None else None,
    )


def _published(holder: Mapping[str, Any]) -> Optional[Published]:
    """What a published entry did to a day, or None when none touched it."""
    raw = holder.get("published")
    return None if raw is None else _published_record(raw)


def _published_record(raw: Mapping[str, Any]) -> Published:
    """A published entry's record as a festival answer writes it."""
    return Published(
        status=raw["status"],
        publisher=raw["publisher"],
        set=raw["set"],
        version=int(raw["version"]),
        source=raw["source"],
        computed=_serde_date(raw["computed"]) if raw.get("computed") is not None else None,
        window=_interval(raw["window"]) if raw.get("window") is not None else None,
    )

def _festival_window(raw: Mapping[str, Any]) -> FestivalWindow:
    """A rite's window as a rule writes it."""
    return FestivalWindow(
        window=raw["window"],
        part=raw.get("part"),
        muhurta=raw.get("muhurta"),
        from_muhurta=raw.get("from"),
        to_muhurta=raw.get("to"),
    )

def _vrata_parana(raw: Mapping[str, Any]) -> VrataParanaTime:
    """A vrata's parana under one reading, as a festival answer writes it."""
    reading = raw["reading"]
    return VrataParanaTime(
        reading=VrataReading(
            kind=reading["kind"],
            nakshatra=_member(Nakshatra, reading["nakshatra"]) if "nakshatra" in reading else None,
            yamas=reading.get("yamas"),
            at=_festival_window(reading["at"]) if "at" in reading else None,
            rite=reading.get("rite"),
            remnant=reading.get("remnant"),
        ),
        day=_serde_date(raw["day"]),
        from_jd=raw["from"],
        from_by=raw["fromBy"],
        to_jd=raw.get("to"),
        to_by=raw.get("toBy"),
    )

def _ekadashi_fast(raw: Mapping[str, Any]) -> EkadashiFast:
    """An Ekadashi fast as a festival answer writes it."""
    tenth, eleventh, twelfth = raw["tithis"]
    first, second = raw["days"]
    return EkadashiFast(
        rule=raw["rule"],
        tithi=_member(Tithi, raw["tithi"]),
        month=_member(Masa, raw["month"]),
        adhika=raw["adhika"],
        tithis=(_interval(tenth), _interval(eleventh), _interval(twelfth)),
        days=(_serde_date(first), _serde_date(second)),
        pierced_at=raw["piercedAt"],
        pierced=raw["pierced"],
        excess=raw["excess"],
        choice=raw["choice"],
        day=_serde_date(raw["day"]),
        margin_seconds=float(raw["marginSeconds"]),
        parana=_parana(raw["parana"]) if raw.get("parana") is not None else None,
        mahadvadashi=_mahadvadashi(raw["mahadvadashi"]) if raw.get("mahadvadashi") is not None else None,
        published=_published(raw),
    )


def _mahadvadashi(raw: Mapping[str, Any]) -> Mahadvadashi:
    """A fast's mahadvadashi as a festival answer writes it."""
    joined = raw.get("joined")
    return Mahadvadashi(
        kind=raw["kind"],
        held=tuple(raw["held"]),
        clause=raw["clause"],
        joined=None
        if joined is None
        else JoinedNakshatra(nakshatra=_member(Nakshatra, joined["nakshatra"]), span=_interval(joined["span"])),
    )


def _parana(raw: Mapping[str, Any]) -> Parana:
    """A fast's parana as a festival answer writes it."""
    kept = raw["kept"]
    return Parana(
        day=_serde_date(raw["day"]),
        tithi=_member(Tithi, raw["tithi"]),
        hari_vasara_ends=raw["hariVasaraEnds"],
        kept=None
        if kept is None
        else ParanaKept(
            span=_interval(kept["span"]),
            at=ParanaWindow(
                window=kept["at"]["window"],
                part=kept["at"].get("part"),
                from_muhurta=kept["at"].get("from"),
                to_muhurta=kept["at"].get("to"),
            ),
            from_by=kept["fromBy"],
            to_by=kept["toBy"],
        ),
        barred=_parana_barred(raw["barred"]) if raw.get("barred") is not None else None,
    )


def _parana_barred(raw: Mapping[str, Any]) -> ParanaBarred:
    """A parana's barred share as a festival answer writes it."""
    bar = raw["bar"]
    portion = bar.get("portion") or {"parts": 1, "which": 1}
    return ParanaBarred(
        bar=NakshatraBar(
            tithi=_member(Tithi, bar["tithi"]),
            month=_member(Masa, bar["month"]),
            nakshatra=_member(Nakshatra, bar["nakshatra"]),
            parts=int(portion["parts"]),
            which=int(portion["which"]),
        ),
        span=_interval(raw["span"]),
        set_aside=bool(raw["setAside"]),
    )


def _anniversary_origin(origin: Mapping[str, Any]) -> AnniversaryOrigin:
    """An anniversary's origin as found, as a festival answer and a first
    year's schedule write it."""
    return AnniversaryOrigin(
        tithi=_member(Tithi, origin["tithi"]),
        month=_member(Masa, origin["month"]),
        kind=origin["kind"],
        half=origin["half"],
        nakshatra=_member(Nakshatra, origin["nakshatra"]) if origin.get("nakshatra") is not None else None,
        at=origin.get("at"),
        assumed_sunrise=bool(origin["assumedSunrise"]),
        candidates=tuple(_member(Tithi, t) for t in origin.get("candidates", ())),
    )


def _anniversary_day(raw: Mapping[str, Any]) -> AnniversaryDay:
    """An anniversary's day as a festival answer writes it."""
    return AnniversaryDay(
        key=raw["key"],
        count=raw.get("count"),
        kind=raw["kind"],
        origin=_anniversary_origin(raw["origin"]),
        month_by=raw["monthBy"],
        day_rule=AnniversaryDayRule(
            tithi=raw["dayRule"]["tithi"],
            at=_festival_window(raw["dayRule"]["at"]),
            clause=raw["dayRule"]["clause"],
            source=raw["dayRule"]["source"],
        ),
        observance=_festival_observance(raw["observance"]),
    )


def _festivals_answer(text: str) -> FestivalAnswer:
    """The `festivals` section: the envelope's value, its dates in this
    binding's shape, with the provenance beside it."""
    envelope = json.loads(text)
    value = envelope["value"]
    return FestivalAnswer(
        observances=tuple(_festival_observance(o) for o in value["observances"]),
        ekadashis=tuple(_ekadashi_fast(f) for f in value["ekadashis"]),
        unjudged=tuple(
            FestivalUnjudged(rule=u["rule"], tithi=_interval(u["tithi"]), why=u["why"]) for u in value["unjudged"]
        ),
        dated=tuple(
            DatedObservance(
                rule=d["rule"], day=_serde_date(d["day"]), on=_serde_date(d["on"]), published=_published(d)
            )
            for d in value.get("dated", ())
        ),
        anniversaries=tuple(_anniversary_day(a) for a in value.get("anniversaries", ())),
        provenance=decode_provenance(envelope["provenance"]),
        added=tuple(
            PublishedAdded(
                key=a["key"],
                day=_serde_date(a["day"]),
                names=dict(a.get("names", {})),
                published=_published_record(a["published"]),
            )
            for a in value.get("added", ())
        ),
        unplaced=tuple(
            PublishedUnplaced(set=u["set"], entry=int(u["entry"]), rule=u["rule"], day=_serde_date(u["day"]))
            for u in value.get("unplaced", ())
        ),
        applied=tuple(
            PublishedApplied(id=a["id"], version=int(a["version"]), publisher=a["publisher"], hash=a["hash"])
            for a in value.get("applied", ())
        ),
        groups=tuple(_group_span(g) for g in value.get("groups", ())),
        holidays=tuple(_kept_holiday(h) for h in value.get("holidays", ())),
    )


def _holiday_document(raw: Mapping[str, Any]) -> HolidayDocument:
    """A notice or a decision as a holiday writes it."""
    return HolidayDocument(
        citation=raw["citation"],
        url=raw.get("url"),
        sha256=raw.get("sha256"),
        retrieved=raw.get("retrieved"),
        decided=raw.get("decided"),
    )


def _kept_holiday(raw: Mapping[str, Any]) -> KeptHoliday:
    """A holiday on its days as a festival answer writes it."""
    listed = raw["holiday"]
    return KeptHoliday(
        basis=raw["basis"],
        follows=raw.get("follows"),
        holiday=Holiday(
            set=listed["set"],
            year=int(listed["year"]),
            notice=HolidayNotice(ne=listed["notice"]["ne"], en=listed["notice"]["en"]),
            clause=listed.get("clause"),
            festivals=tuple(listed["festivals"]),
            group=listed.get("group"),
            scope=_member(HolidayScope, listed["scope"]),
            regions=tuple(listed.get("regions", ())),
            districts=tuple(listed.get("districts", ())),
            communities=tuple(listed.get("communities", ())),
            first=listed.get("first"),
            last=listed.get("last"),
            source=listed["source"],
            changes=tuple(
                HolidayChange(
                    kind=c["kind"],
                    document=_holiday_document(c["document"]),
                    scope_before=_member(HolidayScope, c["scopeBefore"]) if c.get("scopeBefore") is not None else None,
                )
                for c in listed.get("changes", ())
            ),
        ),
        runs=tuple(HolidayRun(first=_serde_date(r["first"]), last=_serde_date(r["last"])) for r in raw["runs"]),
        parted=bool(raw.get("parted", False)),
    )


def _group_span(raw: Mapping[str, Any]) -> GroupSpan:
    """A festival group's span as a festival answer writes it."""
    return GroupSpan(
        group=raw["group"],
        main=raw["main"],
        first=_serde_date(raw["first"]),
        last=_serde_date(raw["last"]),
        members=tuple(
            GroupMember(rule=m["rule"], day=_serde_date(m["day"]) if m.get("day") is not None else None)
            for m in raw["members"]
        ),
        days=tuple(
            GroupDay(day=_serde_date(d["day"]), members=tuple(d["members"]), gap=bool(d["gap"])) for d in raw["days"]
        ),
    )


def _published_reasons_answer(text: str) -> PublishedReasons:
    """`ts_almanac_published_reasons`'s answer as frozen records, dates in
    this binding's shape, with the provenance beside them."""
    envelope = json.loads(text)

    def cause(raw: Mapping[str, Any]) -> PublishedCause:
        return PublishedCause(
            by=raw["by"],
            name=raw.get("name"),
            profile=raw.get("profile"),
            settings_hash=raw.get("settingsHash"),
            pack=raw.get("pack"),
        )

    return PublishedReasons(
        reasons=tuple(
            PublishedReason(
                rule=r["rule"],
                set=r["set"],
                day=_serde_date(r["day"]),
                computed=_serde_date(r["computed"]),
                reason=cause(r["reason"]),
                tried=tuple(
                    PublishedChangeTried(
                        change=cause(t["change"]),
                        day=None if t.get("day") is None else _serde_date(t["day"]),
                        reproduces=t["reproduces"],
                    )
                    for t in r["tried"]
                ),
            )
            for r in envelope["value"]["reasons"]
        ),
        provenance=decode_provenance(envelope["provenance"]),
    )


_DISAGREEMENT_REASONS: Tuple[DisagreementReason, ...] = ("MONTH_DECISION", "LIMB_AT_SUNRISE", "SUNRISE", "MODEL", "RULE")


def _disagreement_reason(raw: str) -> DisagreementReason:
    """A row's reason as the record spells it, refused when it is not one
    of the five this binding knows."""
    for reason in _DISAGREEMENT_REASONS:
        if raw == reason:
            return reason
    raise ValueError(f"a disagreement reason this build does not know: {raw}")


def _disagreements_answer(text: str) -> "Disagreements":
    """`ts_almanac_disagreements`'s answer: each comparison asked as
    frozen records, members as this binding's enums and dates in its own
    shape, with the provenance beside each."""
    answer = json.loads(text)
    limbs = (("tithi", Tithi), ("nakshatra", Nakshatra), ("yoga", Yoga), ("karana", Karana))

    def side(raw: Mapping[str, Any], kind: Any) -> ReckonedLimb:
        change = raw["change"]
        return ReckonedLimb(
            member=_member(kind, raw["member"]),
            span=_interval(raw["span"]),
            sunrise=raw["sunrise"],
            change=None
            if change is None
            else LimbChange(at=change["at"], minutes_from_sunrise=float(change["minutesFromSunrise"])),
        )

    def limb(raw: Optional[Mapping[str, Any]], kind: Any) -> Optional[LimbDisagreement]:
        if raw is None:
            return None
        return LimbDisagreement(
            official=side(raw["official"], kind),
            other=side(raw["other"], kind),
            reason=_disagreement_reason(raw["reason"]),
            margin_minutes=float(raw["marginMinutes"]),
        )

    def reckoned(raw: Mapping[str, Any]) -> ReckonedMonth:
        margin = raw["margin"]
        return ReckonedMonth(
            amanta=_member(Masa, raw["amanta"]),
            kind=_member(MonthKind, raw["kind"]),
            margin=MonthMargin(
                opening=_new_moon_margin(margin["opening"]),
                closing=_new_moon_margin(margin["closing"]),
                marginal=margin["marginal"],
            ),
        )

    def month(raw: Mapping[str, Any]) -> MonthDisagreement:
        return MonthDisagreement(
            first=_serde_date(raw["first"]),
            last=_serde_date(raw["last"]),
            official=reckoned(raw["official"]),
            other=reckoned(raw["other"]),
            reason=_disagreement_reason(raw["reason"]),
            margin_minutes=float(raw["marginMinutes"]),
        )

    def day(raw: Mapping[str, Any]) -> DayDisagreement:
        found = {name: limb(raw[name], kind) for name, kind in limbs}
        return DayDisagreement(date=_serde_date(raw["date"]), **found)

    def maybe(raw: Optional[Mapping[str, Any]], read: Any) -> Any:
        return None if raw is None else read(raw)

    days: Optional[DayDisagreements] = None
    if answer["days"] is not None:
        value = answer["days"]["value"]
        days = DayDisagreements(
            other_profile=value["otherProfile"],
            other_settings_hash=value["otherSettingsHash"],
            compared=value["compared"],
            months=tuple(month(one) for one in value["months"]),
            days=tuple(day(one) for one in value["days"]),
            provenance=decode_provenance(answer["days"]["provenance"]),
        )
    festivals: Optional[FestivalDisagreements] = None
    if answer["festivals"] is not None:
        value = answer["festivals"]["value"]
        festivals = FestivalDisagreements(
            other_profile=value["otherProfile"],
            other_settings_hash=value["otherSettingsHash"],
            compared=value["compared"],
            observances=tuple(
                FestivalDisagreement(
                    rule=one["rule"],
                    month=_member(Masa, one["month"]),
                    adhika=one["adhika"],
                    official=maybe(one["official"], _festival_observance),
                    other=maybe(one["other"], _festival_observance),
                    reason=_disagreement_reason(one["reason"]),
                    margin_minutes=float(one["marginMinutes"]),
                )
                for one in value["observances"]
            ),
            ekadashis=tuple(
                EkadashiDisagreement(
                    rule=one["rule"],
                    tithi=_member(Tithi, one["tithi"]),
                    month=_member(Masa, one["month"]),
                    adhika=one["adhika"],
                    official=maybe(one["official"], _ekadashi_fast),
                    other=maybe(one["other"], _ekadashi_fast),
                    reason=_disagreement_reason(one["reason"]),
                    margin_minutes=float(one["marginMinutes"]),
                )
                for one in value["ekadashis"]
            ),
            provenance=decode_provenance(answer["festivals"]["provenance"]),
        )
    return Disagreements(days=days, festivals=festivals)


def _chart_disagreements_answer(text: str) -> ChartDisagreements:
    """`ts_chart_disagreements`'s answer as frozen records, members as this
    binding's enums, with the provenance beside the record."""
    answer = json.loads(text)
    value = answer["value"]

    def placed(raw: Mapping[str, Any]) -> SignPlacement:
        return SignPlacement(
            sign=_member(Rashi, raw["sign"]),
            longitude_deg=float(raw["longitudeDeg"]),
            degrees_in_sign=float(raw["degreesInSign"]),
        )

    def star(raw: Mapping[str, Any]) -> MoonStar:
        return MoonStar(
            nakshatra=_member(Nakshatra, raw["nakshatra"]), pada=raw["pada"], longitude_deg=float(raw["longitudeDeg"])
        )

    def running(raw: Optional[Mapping[str, Any]]) -> Optional[RunningLord]:
        if raw is None:
            return None
        sign = raw["sign"]
        return RunningLord(
            lord=_member(Graha, raw["lord"]),
            sign=None if sign is None else _member(Rashi, sign),
            interval=_interval(raw["interval"]),
        )

    lagna = value["lagna"]
    nakshatra = value["nakshatra"]
    at = value["at"]
    return ChartDisagreements(
        other_profile=value["otherProfile"],
        other_settings_hash=value["otherSettingsHash"],
        at=None if at is None else float(at),
        compared=value["compared"],
        lagna=None if lagna is None else LagnaDisagreement(first=placed(lagna["first"]), second=placed(lagna["second"])),
        grahas=tuple(
            GrahaDisagreement(graha=_member(Graha, one["graha"]), first=placed(one["first"]), second=placed(one["second"]))
            for one in value["grahas"]
        ),
        nakshatra=None
        if nakshatra is None
        else NakshatraDisagreement(first=star(nakshatra["first"]), second=star(nakshatra["second"])),
        dashas=tuple(
            DashaDisagreement(
                system=one["system"], level=one["level"], first=running(one["first"]), second=running(one["second"])
            )
            for one in value["dashas"]
        ),
        yogas=tuple(
            YogaDisagreement(rule=one["rule"], category=one["category"], first=one["first"], second=one["second"])
            for one in value["yogas"]
        ),
        provenance=decode_provenance(answer["provenance"]),
    )


def _years_answer(text: str) -> LunarYears:
    """The `years` section: the envelope's years as frozen records, with
    the provenance beside them."""
    envelope = json.loads(text)
    return LunarYears(
        value=tuple(_lunar_year(y) for y in envelope["value"]),
        provenance=decode_provenance(envelope["provenance"]),
    )


def _lunar_year(raw: Mapping[str, Any]) -> LunarYear:
    """One lunar year as a JSON answer writes it, as a frozen record."""

    def jovian(one: Mapping[str, Any]) -> JovianYear:
        return JovianYear(
            member=_member(Samvatsara, one["member"]), count=one["count"], from_=one["from"], to=one["to"]
        )

    def reading(one: Mapping[str, Any]) -> RulerReading:
        return RulerReading(
            rule=_member(RulerDayRule, one["rule"]),
            vara=_member(Vara, one["vara"]),
            lord=_member(Graha, one["lord"]),
            day=one["day"],
        )

    def ruler(one: Mapping[str, Any]) -> YearRuler:
        return YearRuler(
            office=_member(YearOffice, one["office"]),
            event=one["event"],
            texts=tuple(_member(RulerText, t) for t in one["texts"]),
            readings=tuple(reading(r) for r in one["readings"]),
        )

    lupta = raw["lupta"]
    return LunarYear(
        samvatsara=_member(Samvatsara, raw["samvatsara"]),
        count=raw["count"],
        vikrama=raw["vikrama"],
        shaka=raw["shaka"],
        kali=raw["kali"],
        vira_nirvana=raw["viraNirvana"],
        opened=raw["opened"],
        began=raw["began"],
        ended=raw["ended"],
        jovian=tuple(jovian(j) for j in raw["jovian"]),
        lupta=None if lupta is None else _member(Samvatsara, lupta),
        rulers=tuple(ruler(r) for r in raw["rulers"]),
        clipped=raw.get("clipped"),
    )


def _new_moon_margin(raw: Mapping[str, Any]) -> "NewMoonMargin":
    """One new moon's margin as the Rust types serialise it."""
    return NewMoonMargin(raw["new_moon"], raw["degrees"], raw["minutes"])


_NO_MONTH_MARGIN: Mapping[str, Any] = {
    "opening": {"new_moon": 0.0, "degrees": 0.0, "minutes": 0.0},
    "closing": {"new_moon": 0.0, "degrees": 0.0, "minutes": 0.0},
    "marginal": False,
}
"""The margin of a month that carries none, as the days blob writes it."""


def _lunar_month(raw: Mapping[str, Any]) -> "Month":
    """A day's lunar month as the Rust types serialise it, members as this
    binding's enums; a month the coverage cuts carries no margin and reads
    as zeros, as the days blob writes it (SR-136)."""
    margin = raw.get("margin") or _NO_MONTH_MARGIN
    return Month(
        month=_member(Masa, raw["month"]),
        amanta=_member(Masa, raw["amanta"]),
        purnimanta=_member(Masa, raw["purnimanta"]),
        paksha=_member(Paksha, raw["paksha"]),
        convention=_member(LunarMonth, raw["convention"]),
        kind=_member(MonthKind, raw["kind"]),
        margin=MonthMargin(
            opening=_new_moon_margin(margin["opening"]),
            closing=_new_moon_margin(margin["closing"]),
            marginal=margin["marginal"],
        ),
    )


def _cells_answer(text: str) -> DayCells:
    """`ts_almanac_cells`'s answer: each cell as a frozen record, members as
    this binding's enums, and the observances when festivals were asked."""
    envelope = json.loads(text)
    value = envelope["value"]
    cells = tuple(
        DayCell(
            date=_serde_date(raw["date"]),
            vara=_member(Vara, raw["vara"]),
            sunrise=raw["sunrise"],
            next_sunrise=raw["nextSunrise"],
            normal=raw["normal"],
            tithi=_member(Tithi, raw["tithi"]),
            paksha=_member(Paksha, raw["paksha"]),
            month=_lunar_month(raw["month"]),
            ends=tuple(
                TithiEnd(tithi=_member(Tithi, end["tithi"]), at=end["at"], kshaya=end["kshaya"])
                for end in raw["ends"]
            ),
            kind=raw["kind"],
            festivals=tuple(raw.get("festivals", ())),
        )
        for raw in value["cells"]
    )
    observances = value.get("observances")
    return DayCells(
        cells=cells,
        observances=None
        if observances is None
        else _festivals_answer(json.dumps({"value": observances, "provenance": envelope["provenance"]})),
        provenance=decode_provenance(envelope["provenance"]),
    )


def _sankalpa_answer(text: str) -> "SankalpaAnswer":
    """`ts_almanac_sankalpa`'s answer: the time recited as a frozen record,
    members as this binding's enums, with the provenance beside it."""
    envelope = json.loads(text)
    raw = envelope["value"]
    month = raw["month"]
    return SankalpaAnswer(
        value=Sankalpa(
            at=raw["at"],
            date=_serde_date(raw["date"]),
            vara=_member(Vara, raw["vara"]),
            sunrise=raw["sunrise"],
            next_sunrise=raw["nextSunrise"],
            year=_lunar_year(raw["year"]),
            ayana=_member(Ayana, raw["ayana"]),
            ayana_reckoning=raw["ayanaReckoning"],
            ritu=_member(Ritu, raw["ritu"]),
            ritu_reckoning=raw["rituReckoning"],
            month=_lunar_month(month),
            paksha=_member(Paksha, raw["paksha"]),
            tithi=_member(Tithi, raw["tithi"]),
            nakshatra=_member(Nakshatra, raw["nakshatra"]),
            yoga=_member(Yoga, raw["yoga"]),
            karana=_member(Karana, raw["karana"]),
            sun=_member(Rashi, raw["sun"]),
            moon=_member(Rashi, raw["moon"]),
            jupiter=_member(Rashi, raw["jupiter"]),
        ),
        provenance=decode_provenance(envelope["provenance"]),
    )


def _ashauch(raw: Mapping[str, Any]) -> Ashauch:
    """One span as the SDK writes it: its days as this binding's dates and
    its tagged parts as written."""
    last_day = raw.get("lastDay")
    return Ashauch(
        key=raw["key"],
        kind=raw["kind"],
        relation=raw["relation"],
        sex=raw.get("sex"),
        start=raw["start"],
        day_one=_serde_date(raw["dayOne"]),
        day_one_by=raw["dayOneBy"],
        end=raw["end"],
        last_day=None if last_day is None else _serde_date(last_day),
        length=raw["length"],
        days=raw.get("days"),
        clause=raw["clause"],
        overlap=raw.get("overlap"),
        rites_from=raw.get("ritesFrom"),
        table=raw["table"],
    )


def _ashauch_answer(text: str) -> "AshauchAnswer":
    """`ts_almanac_ashauch`'s answer: the span as a frozen record, with
    the provenance beside it."""
    envelope = json.loads(text)
    return AshauchAnswer(value=_ashauch(envelope["value"]), provenance=decode_provenance(envelope["provenance"]))


def _household_answer(text: str) -> "HouseholdAnswer":
    """`ts_almanac_household`'s answer: each observer's spans, with the
    provenance beside them."""
    envelope = json.loads(text)
    return HouseholdAnswer(
        value=HouseholdAshauch(
            observers=tuple(
                HouseholdPeriods(
                    key=raw["key"],
                    periods=tuple(_ashauch(period) for period in raw["periods"]),
                    pure_at=raw["pureAt"],
                )
                for raw in envelope["value"]["observers"]
            )
        ),
        provenance=decode_provenance(envelope["provenance"]),
    )


def _death_instant(raw: Mapping[str, Any]) -> DeathInstant:
    """One reading of the death-time check, its members (written in full)
    as this binding's enums."""
    return DeathInstant(
        at=raw["at"],
        nakshatra=_member(Nakshatra, raw["nakshatra"]),
        tithi=_member(Tithi, raw["tithi"]),
        vara=_member(Vara, raw["vara"]),
        moon=_member(Rashi, raw["moon"]),
        panchaka=bool(raw["panchaka"]),
        feet=raw.get("feet"),
        pushkara=raw.get("pushkara"),
    )


def _sky_asked(
    place: Observer,
    at: float,
    grahas: Optional[Sequence[Union[Graha, str]]],
    stars: Optional[Sequence[Union[Star, str]]],
    ecliptic_step_deg: Optional[float],
    horizon_step_deg: Optional[float],
    pressure_hpa: Optional[float],
    temperature_c: Optional[float],
) -> Dict[str, Any]:
    """The sky view's request as `sky_view` and `sky_pose` write it."""
    asked: Dict[str, Any] = {
        "latitudeDeg": place.latitude_deg,
        "longitudeDeg": place.longitude_deg,
        "altitudeM": place.altitude_m,
        "at": at,
    }
    if grahas is not None:
        asked["grahas"] = [_member_key(graha) for graha in grahas]
    if stars is not None:
        asked["stars"] = [_member_key(star) for star in stars]
    for key, value in (
        ("eclipticStepDeg", ecliptic_step_deg),
        ("horizonStepDeg", horizon_step_deg),
        ("pressureHpa", pressure_hpa),
        ("temperatureC", temperature_c),
    ):
        if value is not None:
            asked[key] = value
    return asked


def _sky_view_answer(text: str) -> "SkyViewAnswer":
    """`ts_almanac_sky_view`'s answer, with the provenance beside it."""
    envelope = json.loads(text)
    return SkyViewAnswer(value=_sky_view(envelope["value"]), provenance=decode_provenance(envelope["provenance"]))


def _sky_pose_answer(text: str) -> "SkyPoseAnswer":
    """`ts_almanac_sky_pose`'s answer: the sky as `_sky_view` reads it, the
    pose, and one placement for each of the sky's points."""
    envelope = json.loads(text)
    raw = envelope["value"]
    pose = raw["pose"]
    screen = raw["screen"]

    def placements(key: str) -> Tuple[ScreenPlacement, ...]:
        return tuple(
            ScreenPlacement(in_view=one["inView"], x=one["x"], y=one["y"], off_axis_deg=one["offAxisDeg"])
            for one in screen[key]
        )

    return SkyPoseAnswer(
        value=SkyPose(
            sky=_sky_view(raw["sky"]),
            pose=DevicePose(
                azimuthDeg=pose["azimuthDeg"],
                altitudeDeg=pose["altitudeDeg"],
                rollDeg=pose["rollDeg"],
                horizontalFovDeg=pose["horizontalFovDeg"],
                aspectRatio=pose["aspectRatio"],
            ),
            vertical_fov_deg=raw["verticalFovDeg"],
            screen=SkyScreen(
                grahas=placements("grahas"),
                stars=placements("stars"),
                ecliptic=placements("ecliptic"),
                horizon=placements("horizon"),
            ),
        ),
        provenance=decode_provenance(envelope["provenance"]),
    )


def _limb_index(degrees: float, count: int) -> int:
    """The id of the member of a limb of `count` equal arcs whose arc
    holds an angle: as the SDK reads it, the last one for an angle a
    rounding puts at 360."""
    return min(int(degrees // (360.0 / count)), count - 1)


def _limb_angles_answer(text: str) -> "LimbAnglesAnswer":
    """`ts_almanac_limb_angles`'s answer, with the provenance beside it."""
    envelope = json.loads(text)
    return LimbAnglesAnswer(
        value=tuple(
            LimbAngles(
                at=one["at"],
                sun_deg=one["sunDeg"],
                moon_deg=one["moonDeg"],
                elongation_deg=one["elongationDeg"],
                yoga_deg=one["yogaDeg"],
            )
            for one in envelope["value"]
        ),
        provenance=decode_provenance(envelope["provenance"]),
    )


def _blackouts_answer(text: str) -> "BlackoutsAnswer":
    """`ts_almanac_blackouts`'s answer, each kind resolved."""
    envelope = json.loads(text)
    return BlackoutsAnswer(
        value=tuple(Blackout(kind=_member(BlackoutKind, one["kind"]), at=_interval(one["at"])) for one in envelope["value"]),
        provenance=decode_provenance(envelope["provenance"]),
    )


def _sky_view(raw: Dict[str, Any]) -> "SkyView":
    """A sky view's value, its members resolved."""
    air = raw["atmosphere"]
    return SkyView(
        at=raw["at"],
        sidereal_time_deg=raw["siderealTimeDeg"],
        obliquity_deg=raw["obliquityDeg"],
        pressure_hpa=air["pressureHpa"],
        temperature_c=air["temperatureC"],
        ecliptic_step_deg=raw["eclipticStepDeg"],
        horizon_step_deg=raw["horizonStepDeg"],
        grahas=tuple(
            GrahaSky(
                graha=_member(Graha, one["graha"]),
                ra_deg=one["raDeg"],
                dec_deg=one["decDeg"],
                altitude_deg=one["altitudeDeg"],
                refracted_altitude_deg=one["refractedAltitudeDeg"],
                azimuth_deg=one["azimuthDeg"],
            )
            for one in raw["grahas"]
        ),
        stars=tuple(
            StarSky(
                star=_member(Star, one["star"]),
                nakshatra=None if one["nakshatra"] is None else _member(Nakshatra, one["nakshatra"]),
                magnitude=one["magnitude"],
                ra_deg=one["raDeg"],
                dec_deg=one["decDeg"],
                altitude_deg=one["altitudeDeg"],
                refracted_altitude_deg=one["refractedAltitudeDeg"],
                azimuth_deg=one["azimuthDeg"],
            )
            for one in raw["stars"]
        ),
        ecliptic=tuple(
            EclipticPoint(
                kind=one["kind"],
                longitude_deg=one["longitudeDeg"],
                altitude_deg=one["altitudeDeg"],
                refracted_altitude_deg=one["refractedAltitudeDeg"],
                azimuth_deg=one["azimuthDeg"],
            )
            for one in raw["ecliptic"]
        ),
        horizon=tuple(
            HorizonPoint(
                azimuth_deg=one["azimuthDeg"],
                ra_deg=one["raDeg"],
                dec_deg=one["decDeg"],
                longitude_deg=one["longitudeDeg"],
                latitude_deg=one["latitudeDeg"],
            )
            for one in raw["horizon"]
        ),
    )


def _death_time_answer(text: str) -> "DeathTimeAnswer":
    """`ts_almanac_death_time`'s answer, with the provenance beside it."""
    envelope = json.loads(text)
    raw = envelope["value"]
    cremation = raw.get("cremation")
    return DeathTimeAnswer(
        value=DeathTime(
            death=_death_instant(raw["death"]),
            cremation=None if cremation is None else _death_instant(cremation),
            rites=tuple(DeathRite(rite=one["rite"], clause=one["clause"]) for one in raw["rites"]),
            table=raw["table"],
        ),
        provenance=decode_provenance(envelope["provenance"]),
    )


def _first_year_rite(raw: Mapping[str, Any]) -> FirstYearRite:
    """One rite of a first year as `ts_almanac_first_year` writes it: a
    member the SDK leaves out (`None`, or no bars) is absent."""
    drawn_to = raw.get("drawnTo")
    observance = raw.get("observance")
    return FirstYearRite(
        rite=raw["rite"],
        place=raw.get("place"),
        month=raw.get("month"),
        year=raw.get("year"),
        adhika=bool(raw["adhika"]),
        day=_serde_date(raw["day"]),
        form=raw.get("form"),
        drawn_to=None if drawn_to is None else _serde_date(drawn_to),
        bars=tuple(raw.get("bars", ())),
        observance=None if observance is None else _festival_observance(observance),
        clause=raw["clause"],
    )


def _first_year_answer(text: str) -> "FirstYearAnswer":
    """`ts_almanac_first_year`'s answer: the schedule as frozen records,
    its days as this binding's dates and its members (written in full)
    as this binding's enums, with the provenance beside it."""
    envelope = json.loads(text)
    raw = envelope["value"]
    return FirstYearAnswer(
        value=FirstYearSchedule(
            key=raw["key"],
            origin=_anniversary_origin(raw["origin"]),
            day_one=_serde_date(raw["dayOne"]),
            day_one_by=raw["dayOneBy"],
            eleventh_day=_serde_date(raw["eleventhDay"]),
            sapindana=_serde_date(raw["sapindana"]),
            rites=tuple(_first_year_rite(rite) for rite in raw["rites"]),
        ),
        provenance=decode_provenance(envelope["provenance"]),
    )


def _nepal_sambat_answer(text: str) -> NepalSambatDates:
    """The `nepal_sambat` section: one frozen date a day, with the
    provenance beside them."""
    envelope = json.loads(text)
    return NepalSambatDates(
        value=tuple(
            NepalSambatDate(
                year=raw["year"],
                month=raw["month"],
                kind=_member(MonthKind, raw["kind"]),
                paksha=_member(Paksha, raw["paksha"]),
                day=raw["day"],
            )
            for raw in envelope["value"]
        ),
        provenance=decode_provenance(envelope["provenance"]),
    )


def _sky_answer(text: str) -> DaySkies:
    """The `sky` section: one frozen record a day, with the provenance
    beside them."""
    envelope = json.loads(text)

    def shape(raw: Mapping[str, Any]) -> MoonShape:
        return MoonShape(
            illuminated_fraction=raw["illuminatedFraction"],
            phase_angle_deg=raw["phaseAngleDeg"],
            waxing=raw["waxing"],
            bright_limb_deg=raw["brightLimbDeg"],
            parallactic_angle_deg=raw["parallacticAngleDeg"],
        )

    def point(raw: Mapping[str, Any]) -> SkyPoint:
        moon = raw.get("moon")
        return SkyPoint(
            at=raw["at"],
            kind=raw["kind"],
            altitude_deg=raw["altitudeDeg"],
            refracted_altitude_deg=raw["refractedAltitudeDeg"],
            azimuth_deg=raw["azimuthDeg"],
            moon=None if moon is None else shape(moon),
        )

    def body(raw: Mapping[str, Any]) -> BodySky:
        return BodySky(state=raw["state"], track=tuple(point(item) for item in raw["track"]))

    return DaySkies(
        value=tuple(
            DaySky(
                start=raw["from"],
                end=raw["to"],
                step_minutes=raw["stepMinutes"],
                sun=body(raw["sun"]),
                moon=body(raw["moon"]),
            )
            for raw in envelope["value"]
        ),
        provenance=decode_provenance(envelope["provenance"]),
    )


def _eclipses_answer(text: str) -> Eclipses:
    """The `eclipses` section: the envelope's eclipses as frozen records,
    with the provenance beside them."""
    envelope = json.loads(text)

    def moment(raw: Mapping[str, Any]) -> EclipseMoment:
        return EclipseMoment(at=raw["at"], altitude_deg=raw["altitudeDeg"])

    def reached(raw: Optional[Mapping[str, Any]]) -> Optional[EclipseMoment]:
        return None if raw is None else moment(raw)

    def seen(raw: Optional[Mapping[str, Any]]) -> Optional[EclipseSeen]:
        return None if raw is None else EclipseSeen(from_=raw["from"], to=raw["to"])

    def lunar(raw: Mapping[str, Any]) -> LunarEclipseHere:
        e, h = raw["eclipse"], raw["here"]
        return LunarEclipseHere(
            eclipse=LunarEclipse(
                greatest=e["greatest"],
                kind=_member(LunarEclipseKind, e["kind"]),
                gamma=e["gamma"],
                umbral_magnitude=e["umbralMagnitude"],
                penumbral_magnitude=e["penumbralMagnitude"],
                contacts=LunarContacts(**e["contacts"]),
                shadow=e["shadow"],
            ),
            here=LunarEclipseView(
                p1=moment(h["p1"]),
                u1=reached(h["u1"]),
                u2=reached(h["u2"]),
                greatest=moment(h["greatest"]),
                u3=reached(h["u3"]),
                u4=reached(h["u4"]),
                p4=moment(h["p4"]),
                seen=seen(h["seen"]),
                umbral_seen=seen(h["umbralSeen"]),
                seen_maximum=LunarSeenMaximum(
                    why=h["seenMaximum"]["why"],
                    moment=reached(h["seenMaximum"]["moment"]),
                    umbral_magnitude=h["seenMaximum"]["umbralMagnitude"],
                    penumbral_magnitude=h["seenMaximum"]["penumbralMagnitude"],
                ),
            ),
            vedha=seen(raw["vedha"]),
        )

    def solar(raw: Mapping[str, Any]) -> SolarEclipseHere:
        e, h = raw["eclipse"], raw["here"]
        return SolarEclipseHere(
            eclipse=SolarEclipse(
                greatest=e["greatest"],
                kind=_member(SolarEclipseKind, e["kind"]),
                gamma=e["gamma"],
                magnitude=e["magnitude"],
                point=EclipsePoint(latitude=e["point"]["latitude"], longitude=e["point"]["longitude"]),
            ),
            here=None
            if h is None
            else SolarEclipseView(
                kind=_member(SolarEclipseKind, h["kind"]),
                magnitude=h["magnitude"],
                obscuration=h["obscuration"],
                first=moment(h["first"]),
                second=reached(h["second"]),
                third=reached(h["third"]),
                fourth=moment(h["fourth"]),
                maximum=moment(h["maximum"]),
                seen=seen(h["seen"]),
                seen_maximum=SolarSeenMaximum(
                    why=h["seenMaximum"]["why"],
                    moment=reached(h["seenMaximum"]["moment"]),
                    magnitude=h["seenMaximum"]["magnitude"],
                    obscuration=h["seenMaximum"]["obscuration"],
                ),
            ),
            vedha=seen(raw["vedha"]),
        )

    value = envelope["value"]
    return Eclipses(
        value=EclipsesFound(
            lunar=tuple(lunar(e) for e in value["lunar"]),
            solar=tuple(solar(e) for e in value["solar"]),
        ),
        provenance=decode_provenance(envelope["provenance"]),
    )


def _hits_json(hits: Optional[HitRequest]) -> Optional[str]:
    """The hit list as the JSON the boundary reads, or nothing for none.
    Catalogue members are written as their keys and a `NatalPoint` as the
    answer's `to`, so a caller can hand back what it was given; the rest is
    refused by the SDK, naming the field from `hits`, as in every binding."""
    return _record_json(hits, "hits", "{'from': 2460676.5, 'to': 2461041.5, 'grahas': ['SATURN']}")


def _progressions_json(progressions: Optional[ProgressionsRequest]) -> Optional[str]:
    """The progressions as the JSON the boundary reads, or nothing for none;
    the contacts' members are written as the hit list writes them, and the
    SDK refuses the rest, naming the field from `progressions`."""
    return _record_json(progressions, "progressions", "{'at': 2460676.5, 'year': 'NOON_SIDEREAL_TIME'}")


def _varsha_json(varsha: Optional[VarshaRequest]) -> Optional[str]:
    """The annual charts as the JSON the boundary reads, or nothing for none.

    A residence is taken in the parts `found` takes and written in the
    boundary's words; a word crosses as written, so a wrong one is refused
    by the SDK, by `varsha_json.place`, as in every binding."""
    if not isinstance(varsha, Mapping):
        return _record_json(varsha, "varsha", "{'reading': 'SIDEREAL', 'through': 40}")
    written: Dict[str, Any] = dict(varsha)
    place = written.get("place")
    if isinstance(place, Mapping):
        written["place"] = _annual_place(place, "varsha")
    # The rule records are written in Python's own keys and read in the
    # boundary's, as the place is.
    for snake, camel in (
        ("saham_rules", "sahamRules"),
        ("saham_strength", "sahamStrength"),
        ("harsha_rules", "harshaRules"),
        ("dasha_rules", "dashaRules"),
    ):
        if snake in written:
            written[camel] = written.pop(snake)
    for rules in ("varshesha", "yogas", "sahamRules", "sahamStrength", "harshaRules", "dashaRules"):
        if isinstance(written.get(rules), Mapping):
            written[rules] = _camel_keys(written[rules])
    # A saham crosses as its key, the spelling it is read back in.
    sahams = written.get("sahams")
    if isinstance(sahams, (list, tuple)):
        written["sahams"] = [one.key if isinstance(one, Saham) else one for one in sahams]
    # And a dasha system as its full key, the spelling it is read back in.
    dashas = written.get("dashas")
    if isinstance(dashas, (list, tuple)):
        written["dashas"] = [one.full_key if isinstance(one, DashaSystem) else one for one in dashas]
    return _record_json(written, "varsha", "{'through': 40, 'place': 'birth'}")


def _camel_keys(record: Mapping[str, Any]) -> Dict[str, Any]:
    """A rule record's keys in the boundary's casing, all the way down: the
    values, which are the readings' own words, are left as written. A key
    this does not know is translated all the same, so the SDK refuses it by
    the name it crosses as."""
    def camel(key: str) -> str:
        head, *rest = key.split("_")
        return head + "".join(part[:1].upper() + part[1:] for part in rest)

    return {
        camel(key): _camel_keys(value) if isinstance(value, Mapping) else value
        for key, value in record.items()
    }


def _masa_pravesha_json(asked: Optional[MasaPraveshaRequest]) -> Optional[str]:
    """The month or day charts as the JSON the boundary reads, or nothing
    for none; a residence and the chain's readings are written in the
    boundary's words, as `_varsha_json` writes the year's."""
    example = "{'year': 30, 'month': 4}"
    if not isinstance(asked, Mapping):
        return _record_json(asked, "masaPravesha", example)
    written: Dict[str, Any] = dict(asked)
    if isinstance(written.get("place"), Mapping):
        written["place"] = _annual_place(written["place"], "masa_pravesha")
    masesha = written.get("masesha")
    if isinstance(masesha, Mapping) and isinstance(masesha.get("chain"), Mapping):
        written["masesha"] = {**masesha, "chain": _camel_keys(masesha["chain"])}
    if isinstance(written.get("results"), Mapping):
        written["results"] = _camel_keys(written["results"])
    return _record_json(written, "masaPravesha", example)


def _annual_place(place: Mapping[str, Any], root: str) -> Dict[str, Any]:
    """A residence in the boundary's words. A key this does not know is
    passed through rather than dropped, so the SDK refuses it by name; a
    place with no `Observer` is refused under `root`, the argument it was
    given in."""
    rest = {key: value for key, value in place.items()
            if key not in ("observer", "utc_offset_seconds")}
    observer = place.get("observer")
    if not isinstance(observer, Observer):
        raise TypeError(f"{root}['place']['observer']: expected an Observer")
    return {
        **rest,
        "latitudeDeg": float(observer.latitude_deg),
        "longitudeDeg": float(observer.longitude_deg),
        "altitudeM": float(observer.altitude_m),
        "utcOffsetSeconds": place.get("utc_offset_seconds"),
    }


class _Starts(NamedTuple):
    """Where each row's block starts in each ragged section under the
    annual charts: `starts[row]` to `starts[row + 1]`. Computed once for a
    chart's years rather than once a year, so reading them is linear."""

    claims: List[int]
    yogas: List[int]
    matters: List[int]
    held: List[int]
    legs: List[int]
    sahams: List[int]
    dashas: List[int]
    shares: List[int]
    periods: List[int]

    @staticmethod
    def of(decoded: Any) -> "_Starts":
        def running(counts: Sequence[int]) -> List[int]:
            return [0, *itertools.accumulate(counts)]

        charts = decoded.annual_charts
        return _Starts(
            claims=running(charts.claim_count),
            yogas=running(charts.yoga_count),
            matters=running(charts.matter_count),
            held=running(decoded.year_matters.held_count),
            legs=running(decoded.matter_yogas.leg_count),
            sahams=running(charts.saham_count),
            dashas=running(charts.dasha_count),
            shares=running(decoded.year_dashas.share_count),
            periods=running(decoded.year_dashas.period_count),
        )


def _between(section: Any, k: int, prefix: str = "") -> TajikaBetween:
    """How two planets stand, from a section carrying the pair columns: a
    matter's lords (under `pair_`) or a yoga's legs."""
    def at(name: str) -> Any:
        return getattr(section, prefix + name)

    return TajikaBetween(
        faster=Graha(at("faster")[k]),
        slower=Graha(at("slower")[k]),
        drishti=TajikaDrishti(at("drishti")[k]),
        yoga=TajikaYoga(at("yoga")[k]) if at("yoga_present")[k] == 1 else None,
        orb_deg=at("orb_deg")[k],
        apart_deg=at("apart_deg")[k],
    )


def _members(bits: int, of: Any) -> List[Any]:
    """The members of a bit set over a small closed enum, in id order: bit
    `n` is the member with id `n`."""
    return [member for member in of if bits & (1 << int(member))]


def _matters(decoded: Any, row: int, starts: _Starts) -> List[TajikaMatter]:
    """A year's matters, each with its question, the lords' pair, what it
    could not answer, and every yoga that held — ragged three deep
    (`03-design/tajika-yogas.md`, "Crossing the boundary")."""
    matters = decoded.year_matters
    held = decoded.matter_yogas
    found = []
    for m in range(starts.matters[row], starts.matters[row + 1]):
        between = None if matters.same_lord[m] == 1 else _between(matters, m, "pair_")
        yogas = [
            HeldYearYoga(
                yoga=YearYoga(held.yoga[h]),
                between=between if held.by_pair[h] == 1 else None,
                through=Graha(held.through[h]) if held.through_present[h] == 1 else None,
                entering=Graha(held.entering[h]) if held.entering_present[h] == 1 else None,
                legs=(
                    (_between(decoded.matter_legs, starts.legs[h]),
                     _between(decoded.matter_legs, starts.legs[h] + 1))
                    if held.leg_count[h] == 2
                    else None
                ),
                afflictions=(
                    Afflictions(
                        lagnesha=_members(held.lagnesha_afflictions[h], Affliction),
                        karyesha=_members(held.karyesha_afflictions[h], Affliction),
                    )
                    if held.afflictions_present[h] == 1
                    else None
                ),
            )
            for h in range(starts.held[m], starts.held[m + 1])
        ]
        found.append(
            TajikaMatter(
                house=matters.house[m],
                sign=Rashi(matters.sign[m]),
                lagnesha=Graha(matters.lagnesha[m]),
                karyesha=Graha(matters.karyesha[m]),
                same_lord=matters.same_lord[m] == 1,
                between=between,
                held=yogas,
                unanswered=_members(matters.unanswered[m], YearYoga),
            )
        )
    return found


def _annual_dashas(decoded: Any, row: int, starts: _Starts) -> List[AnnualDasha]:
    """A year's annual dashas, ragged by `dasha_count`, each with its ring
    and its periods ragged under it by `share_count` and `period_count`
    (`03-design/annual-dashas.md`)."""
    rows = decoded.year_dashas
    shares = decoded.year_dasha_shares
    cells = decoded.year_dasha_periods
    found = []
    for k in range(starts.dashas[row], starts.dashas[row + 1]):
        remaining = rows.remaining[k]
        found.append(
            AnnualDasha(
                system=DashaSystem(rows.system[k]),
                seed=Nakshatra(rows.seed[k]) if rows.seeded[k] == 1 else None,
                ring=DashaRing(
                    shares=tuple(
                        AnnualDashaShare(
                            lord=Graha(shares.lord[i]),
                            sign=Rashi(shares.sign[i]) if shares.has_sign[i] == 1 else None,
                            weight=shares.weight[i],
                        )
                        for i in range(starts.shares[k], starts.shares[k + 1])
                    ),
                    first=rows.first[k],
                    remaining=None if math.isnan(remaining) else remaining,
                ),
                year=Interval(from_jd=rows.from_jd[k], to_jd=rows.to_jd[k]),
                periods=_periods(
                    cells,
                    starts.periods[k],
                    rows.period_count[k],
                    lambda i: cells.has_sign[i] == 1,
                ),
            )
        )
    return found


def _sahams(decoded: Any, row: int, starts: _Starts) -> List[TajikaSaham]:
    """A year's sahams, ragged by `saham_count`
    (`03-design/tajika-sahams.md`)."""
    return [
        _saham_at(decoded.year_sahams, decoded.year_saham_seven, k)
        for k in range(starts.sahams[row], starts.sahams[row + 1])
    ]


def _saham_at(cols: Any, seven: Any, k: int) -> TajikaSaham:
    """One saham row, from the years' sections or the births': where it
    fell, its strength clause by clause, and the seven rows under it. One
    decoder for both, so they cannot drift
    (`03-design/tajika-saham-strength.md`)."""
    axis = cols.node_axis[k]
    return TajikaSaham(
        saham=Saham(cols.saham[k]),
        longitude_deg=cols.longitude_deg[k],
        sign=Rashi(cols.sign[k]),
        lord=Graha(cols.lord[k]),
        house=cols.house[k],
        added_sign=cols.added_sign[k] == 1,
        strong=_members(cols.strong[k], SahamStrong),
        weak=_members(cols.weak[k], SahamWeak),
        lord_vishwa=_bala(cols.lord_vishwa[k]),
        lord_harsha=HarshaGrade(cols.lord_harsha[k]),
        # 2 is the boundary's "the chart placed no nodes to read".
        in_node_axis=None if axis == 2 else axis == 1,
        seven=[
            SahamSeven(
                graha=Graha(seven.graha[at]),
                drishti=TajikaDrishti(seven.drishti[at]),
                relation=TajikaRelation(seven.relation[at]),
                company=seven.company[at] == 1,
            )
            for at in range(7 * k, 7 * k + 7)
        ],
    )


def _harsha(decoded: Any, row: int) -> List[HarshaBala]:
    """A founded year's Harsha bala: seven rows a year, fixed, in the
    catalogue's order (`03-design/tajika-harsha.md`)."""
    h = decoded.year_harsha
    return [
        HarshaBala(
            graha=Graha(h.graha[at]),
            house=h.house[at],
            sthana=h.sthana[at] == 1,
            uchcha_swakshetra=h.uchcha_swakshetra[at] == 1,
            stri_purusha=h.stri_purusha[at] == 1,
            dina_ratri=h.dina_ratri[at] == 1,
            total=h.total[at],
            grade=HarshaGrade(h.grade[at]),
        )
        for at in range(7 * row, 7 * row + 7)
    ]


def _annual_chart(decoded: Any, row: int, starts: _Starts) -> Optional[AnnualChart]:
    """Row `row` of `annual_charts`, which runs beside `praveshas` row for
    row or is empty; anything between is a layout this layer cannot pair,
    and it says so rather than giving a year another year's chart."""
    charts = decoded.annual_charts
    if len(charts.lagna_deg) == 0:
        return None
    if len(charts.lagna_deg) != len(decoded.praveshas.year):
        raise RuntimeError(
            f"annual_charts has {len(charts.lagna_deg)} rows beside "
            f"{len(decoded.praveshas.year)} returns; it is all of them or none"
        )
    # The claims are ragged by `claim_count`, as the returns are by
    # `pravesha_count`: this year's block starts where the ones before end.
    start = starts.claims[row]
    count = charts.claim_count[row]
    claims = decoded.year_claims
    yoga_start = starts.yogas[row]
    pairs = decoded.year_yogas
    return AnnualChart(
        lagna_deg=charts.lagna_deg[row],
        by_day=charts.daylight[row] == 1,
        office_bearers=OfficeBearers(
            muntha=Graha(decoded.praveshas.muntha_lord[row]),
            janma_lagna=Graha(charts.janma_lagna_lord[row]),
            varsha_lagna=Graha(charts.varsha_lagna_lord[row]),
            tri_rashi=Graha(charts.tri_rashi_lord[row]),
            dina_ratri=Graha(charts.dina_ratri_lord[row]),
        ),
        year_lord=YearLord(
            graha=Graha(charts.year_lord[row]),
            chosen=VarsheshaChosen(charts.year_lord_chosen[row]),
            vishwa=_bala(charts.year_lord_vishwa[row]),
            moon_passed_over=charts.moon_passed_over[row] == 1,
            claims=[
                YearClaim(
                    graha=Graha(claims.graha[i]),
                    vishwa=_bala(claims.vishwa[i]),
                    portfolios=claims.portfolios[i],
                    aspects_lagna=claims.aspects_lagna[i] == 1,
                )
                for i in range(start, start + count)
            ],
        ),
        yogas=[
            TajikaPair(
                faster=Graha(pairs.faster[i]),
                slower=Graha(pairs.slower[i]),
                drishti=TajikaDrishti(pairs.drishti[i]),
                yoga=TajikaYoga(pairs.yoga[i]),
                orb_deg=pairs.orb_deg[i],
                apart_deg=pairs.apart_deg[i],
            )
            for i in range(yoga_start, yoga_start + charts.yoga_count[row])
        ],
        retrograde=_members(charts.retrograde[row], _SEVEN),
        combust=_members(charts.combust[row], _SEVEN),
        matters=_matters(decoded, row, starts),
        sahams=_sahams(decoded, row, starts),
        harsha=_harsha(decoded, row),
        dashas=_annual_dashas(decoded, row, starts),
    )


#: The seven the Tajika bit sets range over, Sun to Saturn: graha ids 0 to 6.
_SEVEN = [Graha(n) for n in range(7)]
_NINE = [Graha(n) for n in range(9)]


def _bala(sub_sub: int) -> Bala:
    """A strength from the integer sub-sub units the boundary carries."""
    units, rest = divmod(sub_sub, 3600)
    return Bala(units=units, sub_units=rest // 60, sub_sub=rest % 60, total=sub_sub)


def _record_json(value: Optional[Mapping[str, Any]], field: str, example: str) -> Optional[str]:
    """A request option that crosses as a JSON record, written down; nothing
    where it was not given. Anything else is refused here, named and shown,
    rather than across the boundary."""
    if value is None:
        return None
    if isinstance(value, Mapping):
        # Every request crosses through one writer, so a member anywhere in
        # it, however deep, is written as its key: an `IntEnum` left to
        # `json.dumps` would cross as its id.
        return json.dumps(_written(value))
    raise TeistroError(
        Status.INVALID_ARG,
        f"{field} is a request record, such as {example}",
        field=field,
    )


@dataclass(frozen=True)
class Drawing:
    """A chart drawn in a layout (`03-design/chart-geometry.md`)."""

    layout: Union[ChartLayout, str]
    """The layout it is drawn in: a `ChartLayout`, or a layout the context
    registered, by its full key (`chart_layout.ACME_KERALA`)."""

    @property
    def layout_key(self) -> str:
        """The layout's full key, shipped or registered
        (`chart_layout.NORTH_INDIAN`), for a caller that reads either."""
        return self.layout.full_key if isinstance(self.layout, ChartLayout) else self.layout

    varga: Varga
    """Which chart: `Varga.D1` for the founded chart, or a divisional one."""

    cells: list[DrawnCell]
    """The cells, in the layout's order."""

    frame: list[Outline]
    """The lines drawn that hold nothing."""

    marks: list[DrawnMark]
    """Each body at its own degree, on a wheel; empty for a grid."""

    svg: Optional[str] = None
    """The drawing as SVG, in the request's theme and the context's locale;
    `None` when the request gave no theme."""

    hub: Optional[LayoutHub] = None
    """The layout's hub, where the chart's name is written; `None` for a
    layout with none."""

    counts_from: ChartFrame = ChartFrame.LAGNA
    """What its houses count from: the lagna unless the request named the
    Moon, the Sun or the bhavas."""


def _member(kind: Any, key: str) -> Any:
    """A catalogue member by its bare key, or a refusal naming both."""
    found = kind.by_key(key)
    if found is None:
        raise TeistroError(Status.INTERNAL, f"the library drew a {kind.__name__} this build does not know: {key}")
    return found


def _point(raw: Mapping[str, Any]) -> UnitPoint:
    return UnitPoint(x=float(raw["x"]), y=float(raw["y"]))


def _segment(raw: Mapping[str, Any]) -> Segment:
    kind = raw["kind"]
    if kind == "LINE":
        return LineSegment(to=_point(raw["to"]))
    if kind == "QUAD":
        return QuadSegment(control=_point(raw["control"]), to=_point(raw["to"]))
    if kind == "ARC":
        return ArcSegment(centre=_point(raw["centre"]), clockwise=bool(raw["clockwise"]), to=_point(raw["to"]))
    # A step the SDK does not write is refused, never read as an arc.
    raise TeistroError(Status.INTERNAL, f"an outline step of kind {kind!r}", field="segments")


def _outline(raw: Mapping[str, Any]) -> Outline:
    return Outline(start=_point(raw["start"]), segments=[_segment(step) for step in raw["segments"]])


def _layout_of(key: str) -> Union[ChartLayout, str]:
    """A drawn layout: the shipped member, or a registered one's full key."""
    shipped = ChartLayout.by_key(key)
    return shipped if isinstance(shipped, ChartLayout) else f"chart_layout.{key}"


def _drawing(raw: Mapping[str, Any], svg: Optional[str]) -> Drawing:
    placed = raw["placed"]
    return Drawing(
        svg=svg,
        layout=_layout_of(placed["layout"]),
        varga=_member(Varga, raw["varga"]),
        counts_from=_member(ChartFrame, raw.get("counts_from", "LAGNA")),
        cells=[
            DrawnCell(
                outline=_outline(cell["outline"]),
                sign=_member(Rashi, cell["sign"]),
                house=int(cell["house"]),
                lagna=bool(cell["lagna"]),
                ring=int(cell["ring"]),
                label=_point(cell["label"]),
                anchor=_point(cell["anchor"]),
                bodies=list(cell["bodies"]),
            )
            for cell in placed["cells"]
        ],
        frame=[_outline(path) for path in placed["frame"]],
        marks=[
            DrawnMark(
                body=mark["body"],
                ring=int(mark["ring"]),
                at=_point(mark["at"]),
                longitude_deg=float(mark["longitude_deg"]),
            )
            for mark in placed["marks"]
        ],
        hub=_hub(placed.get("hub")),
    )


def _hub(raw: Optional[Mapping[str, Any]]) -> Optional[LayoutHub]:
    return None if raw is None else LayoutHub(centre=_point(raw["centre"]), radius=float(raw["radius"]))


def _placed_fields(columns: Any, i: int) -> dict[str, Any]:
    """Row `i` of a placed-bodies section, every field but the one naming
    the body: what a graha, an outer planet and a Lilith share.
    """
    return dict(
        longitude_deg=columns.longitude_deg[i],
        tropical_deg=columns.tropical_deg[i],
        latitude_deg=columns.latitude_deg[i],
        distance_au=columns.distance_au[i],
        speed_deg_per_day=columns.speed_deg_per_day[i],
        house=Placement(
            bhava=columns.house_bhava[i],
            method=HouseSystem(columns.house_method[i]),
            through=columns.house_through[i],
            from_madhya_deg=columns.house_from_madhya_deg[i],
        ),
        placement=Placement(
            bhava=columns.placement_bhava[i],
            method=HouseSystem(columns.placement_method[i]),
            through=columns.placement_through[i],
            from_madhya_deg=columns.placement_from_madhya_deg[i],
        ),
    )


def _lilith_of(lilith: Optional[Lilith]) -> Lilith:
    """A request's Black Moon Lilith as the boundary names it: `NONE` when
    it asks for none, and a `ValueError` naming `lilith` for anything but
    the two apogees, `NONE` included, since leaving it out says that.
    """
    if lilith is None:
        return Lilith.NONE
    if lilith in (Lilith.MEAN, Lilith.OSCULATING):
        return lilith
    raise ValueError(f"lilith: expected Lilith.MEAN or Lilith.OSCULATING, got {lilith!r}")


def _dasha_ids(dashas: Sequence[Union[DashaSystem, str]], registered: Mapping[str, int]) -> list[int]:
    """The dashas asked for, as the ids the boundary takes: a `DashaSystem`,
    or the `dasha_system.*` key of a system this context registered
    (`03-design/dasha-kernels.md`)."""
    ids = []
    for at, system in enumerate(dashas):
        if isinstance(system, DashaSystem):
            ids.append(int(system))
        elif isinstance(system, str) and system in registered:
            ids.append(registered[system])
        else:
            raise TeistroError(
                Status.INVALID_ARG,
                f"dashas[{at}] is not a DashaSystem, or the dasha_system.* key of a system this "
                "context registered",
                field=f"dashas[{at}]",
            )
    return ids


def _dasha_system(id: int, names: Mapping[int, str]) -> Union[DashaSystem, str]:
    """A dasha row's system: the catalogue's member, or a registered one's key."""
    if id in names:
        return names[id]
    return DashaSystem(id)


DrawingAsk = Union[
    Tuple[Union[ChartLayout, str], Varga],
    Tuple[Union[ChartLayout, str], Varga, ChartFrame],
]
"""A chart to draw: a layout (a `ChartLayout`, or a registered layout's full
key), the chart placed in it (`Varga.D1` for the founded chart), and, third,
what its houses count from: the lagna when left out, or `ChartFrame.MOON`
(the rashi kundali), `ChartFrame.SUN` or `ChartFrame.BHAVA` (the bhava
chalit)."""


def _drawing_bits(drawings: Sequence[DrawingAsk], registered: Mapping[str, int]) -> list[int]:
    """The drawings asked for, as the packed ids the boundary takes:
    `layout << 16 | frame << 8 | varga` each, so a caller names pairs or
    triples and nothing else writes bits (`03-design/chart-geometry.md`).

    A layout is a `ChartLayout`, or a consumer's own by its full key
    (`chart_layout.ACME_KERALA`), from the ids its context resolved when it
    was made (§7f)."""
    bits = []
    for at, asked in enumerate(drawings):
        frame: object = ChartFrame.LAGNA
        if isinstance(asked, tuple) and len(asked) == 3:
            layout, varga, frame = asked
        elif isinstance(asked, tuple) and len(asked) == 2:
            layout, varga = asked
        else:
            layout, varga = None, None
        if isinstance(layout, str):
            member = registered.get(layout, -1)
        elif isinstance(layout, ChartLayout):
            member = int(layout)
        else:
            member = -1
        if member < 0 or not isinstance(varga, Varga) or not isinstance(frame, ChartFrame):
            raise TeistroError(
                Status.INVALID_ARG,
                f"drawings[{at}] is not a (ChartLayout, or the chart_layout.* key of a layout this "
                "context registered, Varga) pair, or that pair and a ChartFrame",
                field=f"drawings[{at}]",
            )
        bits.append((member << 16) | (int(frame) << 8) | int(varga))
    return bits


@dataclass(frozen=True)
class PolarDay:
    """A day with no sunrise or no sunset: which, and what the policy did
    about it."""

    kind: PolarKind
    """Whether the Sun stayed up or stayed down."""

    policy: PolarDayPolicy
    """The policy that put bounds on the day."""


@dataclass(frozen=True)
class Air:
    """An air as it was applied: a part the settings left out is the
    engines' standard at the place, the ICAO atmosphere's pressure at its
    height and 15 degrees Celsius."""

    pressure_hpa: float
    """The pressure at the observer, hectopascals."""

    temperature_c: float
    """The temperature at the observer, degrees Celsius."""


@dataclass(frozen=True)
class LocalDay:
    """A local day, as a chart and an almanac both read it: the civil date,
    its weekday, the sunrise that opened it, its sunset and the sunrise
    that closes it, whether it had a sunrise at all, and by which
    convention. The same record in every binding."""

    date: CalendarDate
    """The civil date, as `calendar.convert` returns one, so it can be
    handed back to it."""

    vara: Vara
    """The weekday, which the sunrise-anchored reckoning keeps from
    sunrise to sunrise."""

    sunrise: float
    """The sunrise that opened the day, or what the polar policy put in its
    place, as a Julian day (UTC)."""

    sunset: float
    """The sunset that closed its daylight, as a Julian day (UTC)."""

    next_sunrise: float
    """The sunrise that closes it, as a Julian day (UTC)."""

    polar: Optional[PolarDay]
    """`None` for a day the Sun rose and set on; what happened instead, for
    one it did not."""

    convention: Optional[Sunrise]
    """The named sunrise convention the day was reckoned by; `None` for a
    custom altitude."""

    custom_altitude_deg: Optional[float]
    """The custom altitude of the Sun's centre, degrees, when `convention`
    is `None`; `None` otherwise."""

    air: Optional[Air]
    """The air the horizon was refracted through, resolved at the place,
    when the settings named one (``{"kind": "ATMOSPHERIC", ...}``);
    `None` for the almanac's fixed 34 arcminutes or no refraction."""


#: The convention column's value for a custom sunrise altitude.
_CUSTOM_SUNRISE = 0xFF


def _local_day(section: Any, i: int) -> LocalDay:
    """One row of a `day` section -- a chart's or an almanac's, which share
    it -- read into the record both layers hand back."""
    custom = section.convention_kind[i] == _CUSTOM_SUNRISE
    polar = DayState(section.state_kind[i]) == DayState.POLAR
    return LocalDay(
        date=CalendarDate(
            calendar=Calendar(section.calendar[i]),
            era=None if section.era[i] == NO_MEMBER else Era(section.era[i]),
            year=section.year[i],
            era_year=section.era_year[i],
            month=section.month[i],
            day=section.day_of_month[i],
            resolution=Resolution(section.resolution[i]),
            computed_month=section.computed_month[i],
            computed_day=section.computed_day[i],
        ),
        vara=Vara(section.vara[i]),
        sunrise=section.sunrise[i],
        sunset=section.sunset[i],
        next_sunrise=section.next_sunrise[i],
        polar=(
            PolarDay(
                kind=PolarKind(section.state_polar_kind[i]),
                policy=PolarDayPolicy(section.state_polar_policy[i]),
            )
            if polar
            else None
        ),
        convention=None if custom else Sunrise(section.convention_kind[i]),
        custom_altitude_deg=section.convention_value[i] if custom else None,
        # No air has a pressure of zero, so a zero says the convention
        # named none.
        air=(
            Air(
                pressure_hpa=section.air_pressure_hpa[i],
                temperature_c=section.air_temperature_c[i],
            )
            if section.air_pressure_hpa[i] > 0
            else None
        ),
    )


@dataclass(frozen=True)
class ChartTiming:
    """Where in its day a chart's moment falls: the ishtakaal and the hora.
    The same record in every binding."""

    ghati: int
    """The ishtakaal's ghatis since sunrise, 0 to 59."""

    pala: int
    """Its palas, 0 to 59."""

    vipala: int
    """Its vipalas, 0 to 59."""

    ghati_reckoning: GhatiReckoning
    """How the ghatis were measured."""

    hora_number: int
    """Which hora of the day holds the instant, 1 to 24."""

    hora_lord: Graha
    """The graha that rules it."""

    hora_start: float
    """When that hora began, as a Julian day (UTC)."""

    hora_end: float
    """When it ends, as a Julian day (UTC)."""


def _member_provenance(batch: Provenance, hashes: str, index: int) -> Provenance:
    """The provenance of one member of a batch handed out alone: the
    batch's, with that member's own `content_hash` from the blob's
    `content_hashes` section — so a chart founded alone carries the hash of
    its own value and not of a list of one."""
    return replace(batch, content_hash=hashes[64 * index : 64 * index + 64])


class Chart:
    """One founded chart: a view over its batch, not a copy.

    Every property reads the batch's columns at this chart's index, so a
    chart costs nothing until something is asked of it, and holding one
    holds the whole blob rather than a copy of a slice of it.
    """

    def __init__(self, batch: "ChartBatch", index: int) -> None:
        self.batch = batch
        """The batch this chart belongs to."""
        self.index = index
        """Where in that batch it sits."""

    @property
    def provenance(self) -> Provenance:
        """What computed this chart, and under what: the batch's provenance
        stamped with this chart's own `content_hash`."""
        return _member_provenance(
            self.batch.provenance, self.batch.decoded.content_hashes, self.index
        )

    @property
    def instant(self) -> float:
        """The instant the chart is cast for, as a Julian day (UTC)."""
        return self.batch.decoded.cast.instant[self.index]

    @property
    def lagna_deg(self) -> float:
        """The lagna at the instant, in the chart's zodiac, degrees."""
        return self.batch.decoded.cast.lagna_deg[self.index]

    @property
    def day_lagna_deg(self) -> float:
        """The lagna at the sunrise that opened the day, degrees."""
        return self.batch.decoded.cast.day_lagna_deg[self.index]

    @property
    def ayanamsha_offset_deg(self) -> float:
        """The ayanamsha applied at this instant, degrees; zero if tropical."""
        return self.batch.decoded.cast.ayanamsha_offset_deg[self.index]

    @property
    def ayanamsha(self) -> Optional[Ayanamsha]:
        """The catalogued ayanamsha this chart was read under, or `None`
        when none was applied -- a tropical chart -- or the settings
        defined their own, which `ayanamsha_custom` says. One for the
        batch, since the frame is the request's."""
        decoded = self.batch.decoded
        return Ayanamsha(decoded.ayanamsha) if decoded.ayanamsha_kind == 1 else None

    @property
    def ayanamsha_custom(self) -> bool:
        """Whether the ayanamsha is one the settings define rather than a
        catalogued one."""
        return self.batch.decoded.ayanamsha_kind == 2

    @property
    def day_part(self) -> DayPart:
        """Which arc of its day the instant falls in.

        This and `day_elapsed` belong to the **instant**, not to the day,
        so they are the chart's rather than the day section's — which is
        what the panchanga blob's arrival settled.
        """
        return DayPart(self.batch.decoded.cast.day_part[self.index])

    @property
    def day_elapsed(self) -> float:
        """How far through that arc the instant is, 0 to 1."""
        return self.batch.decoded.cast.day_elapsed[self.index]

    @property
    def utc_offset_seconds(self) -> int:
        """The clock the chart was founded on, in seconds east of UTC: a
        zone's offset at this birth, which differs between births across a
        clock change, or the offset the request stated
        (`03-design/time-and-timezone.md` §3.4)."""
        return self.batch.decoded.cast.utc_offset_seconds[self.index]

    @property
    def kind(self) -> ChartKind:
        """What kind of chart this is."""
        return self.batch.kind

    @property
    def day(self) -> LocalDay:
        """The day the chart's moment belongs to, which may be the civil
        date before the instant's: its date, weekday and sunrises."""
        return _local_day(self.batch.decoded.day, self.index)

    @property
    def timing(self) -> ChartTiming:
        """Where in its day the moment falls, in the reckonings the settings
        named."""
        t, i = self.batch.decoded.timing, self.index
        return ChartTiming(
            ghati=t.ghati[i],
            pala=t.pala[i],
            vipala=t.vipala[i],
            ghati_reckoning=GhatiReckoning(t.ghati_reckoning[i]),
            hora_number=t.hora_number[i],
            hora_lord=Graha(t.hora_lord[i]),
            hora_start=t.hora_start[i],
            hora_end=t.hora_end[i],
        )

    @property
    def states(self) -> list[GrahaState]:
        """What each graha **is**, as opposed to where it is — or an
        empty list unless `state=True` asked for it.

        The motion is not here: `grahas[j].retrograde` already says it.
        """
        decoded = self.batch.decoded
        columns = decoded.states
        if len(columns.graha) == 0:
            return []
        count = decoded.graha_count
        base = self.index * count

        def members(bits: int) -> list[AvasthaLajjitadi]:
            # `>= 0` skips the generated `UNKNOWN = -1` sentinel every
            # catalogue enum carries: a bit set is over the members the
            # catalogue has, and shifting by a negative is an error
            # rather than a miss.
            return [one for one in AvasthaLajjitadi if one.id >= 0 and bits & (1 << one.id)]

        return [
            GrahaState(
                graha=Graha(columns.graha[i]),
                sign=Rashi(columns.sign[i]),
                house=columns.house[i],
                dignity=Dignity(columns.dignity[i]),
                friendship=Friendship(
                    natural=Relationship(columns.natural[i]),
                    temporary=Relationship(columns.temporary[i]),
                    compound=Relationship(columns.compound[i]),
                    dispositor=Graha(columns.dispositor[i])
                    if columns.has_dispositor[i]
                    else None,
                ),
                combustion=Combustion(
                    burning=Burning(columns.burning[i]),
                    from_sun_deg=columns.from_sun_deg[i] if columns.has_from_sun[i] else None,
                    orb_deg=columns.orb_deg[i] if columns.has_orbs[i] else None,
                    deep_orb_deg=columns.deep_orb_deg[i] if columns.has_deep_orb[i] else None,
                ),
                age=AvasthaBaladi(columns.age[i]),
                wakefulness=AvasthaJagradadi(columns.wakefulness[i]),
                deeptadi=AvasthaDeeptadi(columns.deeptadi[i])
                if columns.has_deeptadi[i]
                else None,
                lajjitadi=Lajjitadi(
                    holding=members(columns.lajjitadi_holding[i]),
                    ruled_out=members(columns.lajjitadi_ruled_out[i]),
                    undecided=members(columns.lajjitadi_undecided[i]),
                ),
                war=War(
                    opponent=Graha(columns.war_opponent[i]),
                    is_winner=bool(columns.war_won[i]),
                    apart_deg=columns.war_apart_deg[i],
                )
                if columns.has_war[i]
                else None,
                sayanadi=Sayanadi(
                    avastha=AvasthaSayanadi(columns.sayanadi[i]),
                    cheshtas=tuple(
                        AvasthaCheshta(column[i])
                        for column in (
                            columns.cheshta_1,
                            columns.cheshta_2,
                            columns.cheshta_3,
                            columns.cheshta_4,
                            columns.cheshta_5,
                        )
                    ),
                )
                if columns.has_sayanadi[i]
                else None,
                pushkara_navamsha=bool(columns.pushkara_navamsha[i])
                if columns.has_pushkara_navamsha[i]
                else None,
                pushkara_bhaga=bool(columns.pushkara_bhaga[i])
                if columns.has_pushkara_bhaga[i]
                else None,
                marana_karaka_sthana=bool(columns.marana_karaka_sthana[i])
                if columns.has_marana_karaka_sthana[i]
                else None,
                boundaries=EdgeDistance(
                    sign_deg=columns.sign_deg[i],
                    nakshatra_deg=columns.nakshatra_deg[i],
                    pada_deg=columns.pada_deg[i],
                ),
            )
            for i in range(base, base + count)
        ]

    @property
    def bhavas(self) -> list[ServiceBhava]:
        """The twelve bhavas as the houses service reads them, or an
        empty list unless `houses=True` asked for them."""
        columns = self.batch.decoded.bhavas
        if len(columns.sign) == 0:
            return []
        base = self.index * 12
        return [
            ServiceBhava(
                number=j + 1,
                sign=Rashi(columns.sign[base + j]),
                lord=Graha(columns.lord[base + j]),
                quadrant=Quadrant(columns.quadrant[base + j]),
            )
            for j in range(12)
        ]

    @property
    def points(self) -> list[DerivedPoint]:
        """The derived points — the upagrahas and the special lagnas — or
        an empty list unless `points=True` asked for them.

        Gulika and Mandi are Saturn's eighth of the day's arc, so they
        are the two a chart with no arc to divide cannot have — which is
        why the section is ragged.
        """
        decoded = self.batch.decoded
        counts = decoded.cast.point_count
        start = sum(counts[i] for i in range(self.index))
        columns = decoded.points
        return [
            DerivedPoint(
                point=Point(columns.point[i]),
                longitude_deg=columns.longitude_deg[i],
                sign=Rashi(columns.sign[i]),
                boundaries=EdgeDistance(
                    sign_deg=columns.sign_deg[i],
                    nakshatra_deg=columns.nakshatra_deg[i],
                    pada_deg=columns.pada_deg[i],
                ),
            )
            for i in range(start, start + counts[self.index])
        ]

    @property
    def sahams(self) -> List[TajikaSaham]:
        """The birth chart's own sahams, each with its strength clause by
        clause — which has no year lord — in the order `varsha["sahams"]`
        named them; empty unless it asked. The source reads a year's
        sahams beside these, and they need no place
        (`03-design/tajika-saham-strength.md`)."""
        decoded = self.batch.decoded
        counts = decoded.cast.natal_saham_count
        start = sum(counts[i] for i in range(self.index))
        return [
            _saham_at(decoded.natal_sahams, decoded.natal_saham_seven, k)
            for k in range(start, start + counts[self.index])
        ]

    @property
    def praveshas(self) -> List[Pravesha]:
        """The annual charts' instants: the Sun's returns to where it stood
        at birth, in year order; empty unless `varsha=` asked for them
        (`03-design/annual-chart.md`).

        The section is **ragged** for a reason of its own: the request
        settles how many returns are *wanted* and the ephemeris settles how
        many there *are*, so read the length rather than the number you
        asked for.

        The place is yours. A return is an instant, and whether the annual
        chart is cast for the birthplace or for a residence is a choice the
        schools differ on, so pass the instant to `found` yourself.
        """
        decoded = self.batch.decoded
        counts = decoded.cast.pravesha_count
        start = sum(counts[i] for i in range(self.index))
        columns = decoded.praveshas
        starts = _Starts.of(decoded)
        return [
            Pravesha(
                year=columns.year[i],
                instant=columns.jd[i],
                muntha=Muntha(
                    sign=Rashi(columns.muntha_sign[i]),
                    lord=Graha(columns.muntha_lord[i]),
                    longitude_deg=columns.muntha_deg[i],
                ),
                annual=_annual_chart(decoded, i, starts),
            )
            for i in range(start, start + counts[self.index])
        ]

    @property
    def aspects(self) -> list[Drishti]:
        """The drishti this chart casts, strongest first among those a
        body casts; empty unless `aspects=True` asked for them.

        The section is **ragged**: a chart's relations depend on where
        the bodies stand rather than on how many there are, so two charts
        of the same nine grahas hold different numbers of them, and
        `cast.aspect_count` is what says where each chart's begin.
        """
        decoded = self.batch.decoded
        counts = decoded.cast.aspect_count
        start = sum(counts[i] for i in range(self.index))
        columns = decoded.aspects
        return [
            Drishti(
                from_graha=Graha(columns.from_[i]),
                to=Graha(columns.to[i]),
                houses=columns.houses[i],
                strength=Strength(columns.strength[i]),
                from_edge=EdgeDistance(
                    sign_deg=columns.from_sign_deg[i],
                    nakshatra_deg=columns.from_nakshatra_deg[i],
                    pada_deg=columns.from_pada_deg[i],
                ),
                to_edge=EdgeDistance(
                    sign_deg=columns.to_sign_deg[i],
                    nakshatra_deg=columns.to_nakshatra_deg[i],
                    pada_deg=columns.to_pada_deg[i],
                ),
            )
            for i in range(start, start + counts[self.index])
        ]

    @property
    def sphuta_drishti(self) -> list[SphutaDrishti]:
        """Each of the seven grahas' sphuta drishti on every other body, by
        degree (crux C45): the looking graha in the weekday order, then the
        body looked at in the foundation's order, a zero included, 56 a
        chart; empty unless `aspects=True` asked for them."""
        decoded = self.batch.decoded
        columns = decoded.sphuta_drishti
        charts = len(decoded.cast.aspect_count)
        per = len(columns.virupas) // charts if charts else 0
        return [
            SphutaDrishti(
                from_graha=Graha(columns.from_[i]),
                to=Graha(columns.to[i]),
                virupas=columns.virupas[i],
            )
            for i in range(self.index * per, (self.index + 1) * per)
        ]

    @property
    def rashi_drishti(self) -> list[RashiDrishti]:
        """Each body's Jaimini rashi drishti, in the foundation's order: the
        three signs its sign aspects; empty unless `aspects=True` asked for
        them."""
        decoded = self.batch.decoded
        columns = decoded.rashi_drishti
        charts = len(decoded.cast.aspect_count)
        per = len(columns.sign) // charts if charts else 0
        return [
            RashiDrishti(
                graha=Graha(columns.graha[i]),
                signs=tuple(Rashi(columns.sign[i + k]) for k in range(3)),
            )
            for i in range(self.index * per, (self.index + 1) * per, 3)
        ]

    @property
    def ashtakavarga(self) -> Optional[Ashtakavarga]:
        """The Ashtakavarga, when `ashtakavarga=True` asked for it."""
        parsed = self.batch._ashtakavargas
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def bhava_bala(self) -> Optional[BhavaBala]:
        """The Bhava bala, when `bhava_bala=True` asked for it."""
        parsed = self.batch._bhava_balas
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def shadbala(self) -> Optional[Shadbala]:
        """The Shadbala, when `shadbala=True` asked for it."""
        parsed = self.batch._shadbalas
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def dasha_phala(self) -> Optional[DashaPhalaReading]:
        """The dasha phala, when `dasha_phala=True` asked for it."""
        parsed = self.batch._dasha_phalas
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def hits(self) -> List[Hit]:
        """The transit hit list, sorted by instant, then graha, then kind;
        empty unless `hits=` asked for it (`03-design/transit-hit-list.md`).
        The sky is searched once for the whole batch, and the section is
        **ragged**: a chart's aspects depend on where its points stand."""
        decoded = self.batch.decoded
        counts = decoded.cast.hit_count
        columns = decoded.hits
        if sum(counts) != len(columns.instant):
            raise ValueError(
                f"hits has {len(columns.instant)} rows and cast.hit_count sums to {sum(counts)}; "
                "it is every chart's list, concatenated"
            )
        start = sum(counts[i] for i in range(self.index))
        return [_hit_at(columns, i) for i in range(start, start + counts[self.index])]

    @property
    def sade_sati(self) -> Optional[SadeSatiReport]:
        """Sade Sati and Saturn's smaller spells, every period reaching into
        the window **whole**; `None` unless `sade_sati=` asked for it
        (`03-design/sade-sati.md`). Saturn is searched once for the whole
        batch."""
        parsed = self.batch._sade_satis
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def kp(self) -> Optional[KpReading]:
        """The chart read as KP — its cusps and planets to the sub-sub lord,
        its significators in Reader VI's order and the ruling planets of its
        moment, under the settings' `kp` group; `None` unless `kp=` asked for
        it (`03-design/kp.md`). A longitude and a lord's span are integers in
        nanoarcseconds, exact; for a horary `number` the cusps are the
        number's and the ruling planets still the moment's own."""
        parsed = self.batch._kps
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def prashna(self) -> Optional[Prashna]:
        """The chart read as a prashna, the chart of the moment a question
        was asked: the verdict's clauses with *Shatpanchashika* I.4's three
        outcomes, whether the matter stays, when, what an unspoken question
        is about, the Tajika links when a house is asked and the Moon's
        weaknesses; the baseline engine's points only under
        `rules={'score': 'BASELINE'}`. `None` unless `prashna=` asked for it
        (`03-design/prashna.md`)."""
        parsed = self.batch._prashnas
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def remedies(self) -> Optional[Remedies]:
        """The chart's remedies: what the lagna's lordships make of the
        seven grahas, whom a remedy is for and why, each subject's
        graha-śānti, the running antardaśā's śānti under `at`, and the
        ishṭa-devatā in both charts. `None` unless `remedies=` asked for
        them (`03-design/remedies.md`)."""
        parsed = self.batch._remedies
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def lalkitab(self) -> Optional[LalKitab]:
        """The chart read as Lal Kitab reads it: the teva's reading, the
        35-year cycle's periods and the year asked for. `None` unless
        `lalkitab=` asked (`03-design/lalkitab.md`)."""
        parsed = self.batch._lalkitabs
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def sarvatobhadra(self) -> Optional[Tuple[Sarvatobhadra, ...]]:
        """The Sarvatobhadra chakra at each of the record's instants, in its
        order: where each transiting graha stands among the chakra's stars,
        the lines it looks along and every cell it strikes, and which of the
        native's points the malefics and benefics strike. `None` unless
        `sarvatobhadra=` asked (`03-design/gochar.md` §8)."""
        parsed = self.batch._sarvatobhadras
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def tithi_pravesha(self) -> Optional[Tuple[TithiPravesha, ...]]:
        """The tithi praveshas of the chart's years, `1` up: each year's
        instant the Moon's elongation from the Sun returns to the birth's,
        chosen around that year's solar return. Fewer than asked for where
        the ephemeris ends first; `None` unless `tithi_pravesha=` asked
        (`03-design/tithi-pravesha.md`)."""
        parsed = self.batch._tithi_praveshas
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def western_configurations(self) -> Optional[Tuple[WesternConfiguration, ...]]:
        """The aspect configurations the chart's planets make, each of
        aspects the chart holds under the request's orbs; `None` unless
        `western_configurations=` asked
        (`03-design/western-configurations.md`)."""
        parsed = self.batch._western_configurations
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def masa_pravesha(self) -> Optional[Tuple[MasaPravesha, ...]]:
        """The year's twelve month charts, each as its first day, or the
        month's thirty day charts: the Sun a sign further each month, a
        degree further each day. Empty where the ephemeris ends first;
        `None` unless `masa_pravesha=` asked (`03-design/annual-chart.md`)."""
        parsed = self.batch._masa_praveshas
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def dossier(self) -> Optional[str]:
        """The chart written as a dossier for a language model: the same
        chart under the same record is the same text. `None` unless
        `dossier=` asked (`03-design/dossier.md`)."""
        parsed = self.batch._dossiers
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def rectification(self) -> Optional[Rectification]:
        """The chart read as a birth time to rectify, its instant the time on
        record: what the purifier of BPHS ch. 2 vv. 67–78 leaves standing of
        the window around it, the conception reports, *Brihat Jataka* ch. V's
        circumstances and the baseline engine's unsourced cascade, each
        `None` unless the request asked for it. `None` unless
        `rectification=` asked for any (`03-design/rectification.md`)."""
        parsed = self.batch._rectifications
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def dignities(self) -> Optional[Dignities]:
        """The seven planets' essential dignities and the chart's sect, with
        everything that made them; `None` unless `dignities=` asked for them
        (`03-design/essential-dignities.md`)."""
        parsed = self.batch._dignities
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def fortitudes(self) -> Optional[Fortitudes]:
        """Both halves of Lilly's table, the essential dignities and the
        accidental fortitudes, with everything that made them; `None`
        unless `fortitudes=` asked for them
        (`03-design/essential-dignities.md` §Accidental fortitudes)."""
        parsed = self.batch._fortitudes
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def lots(self) -> Optional[Lots]:
        """Valens's fourteen lots, with the chart's sect and the rules they
        were read under; `None` unless `lots=` asked for them
        (`03-design/hellenistic-lots.md`)."""
        parsed = self.batch._lots
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def considerations(self) -> Optional[Considerations]:
        """Lilly's considerations before judgement, read from the chart's
        fortitudes and its planetary hour; `None` unless `considerations=`
        asked for them (`03-design/hellenistic-considerations.md`)."""
        parsed = self.batch._considerations
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def perfection(self) -> Optional[Matter]:
        """Whether a horary matter is brought to pass, weighed on the chart's
        fortitudes and searched on the ephemeris; `None` unless
        `perfection=` asked (`03-design/hellenistic-perfection.md`)."""
        parsed = self.batch._perfections
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def progressions(self) -> Optional[Progressions]:
        """The birth read through its progressions: the progressed chart and
        the direction at `at`, the contacts in the window; `None` unless
        `progressions=` asked (`03-design/western-progressions.md`)."""
        parsed = self.batch._progressions
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def western_aspects(self) -> Optional[Tuple[WesternAspectRow, ...]]:
        """The Western aspect table, closest first: Leo's nine under his orbs
        by default (C240); `None` unless `western_aspects=` asked
        (`03-design/western-aspects.md`)."""
        parsed = self.batch._western_aspects
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def declinations(self) -> Optional[Declinations]:
        """The chart's distances from the equator, its planets' and its
        angles'; `None` unless `parallels=` asked
        (`03-design/western-declinations.md`)."""
        parsed = self.batch._declinations[0]
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def parallels(self) -> Optional[Tuple[ParallelRow, ...]]:
        """The parallels among the chart's planets, closest first: each pair
        the same distance from the equator within the orb (Leo's 1° by
        default), on either side of it (C243); `None` unless `parallels=`
        asked."""
        parsed = self.batch._declinations[1]
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def antiscia(self) -> Optional[Antiscia]:
        """The chart's antiscia: each planet's reflection about the
        solstices and the equinoxes, and the pairs standing in one within
        the orbs, Lilly's moieties by default (C244); `None` unless
        `antiscia=` asked (`03-design/western-antiscia.md`)."""
        parsed = self.batch._antiscia
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def matching(self) -> Optional[AshtaKoota]:
        """The chart matched with a partner's birth by the Ashta Koota of
        *Muhurta Chintamani* VI.21–34 (`matching={"partner": ...,
        "partnerRole": "BRIDE"}` asks for it, the chart on the other side):
        each koota's points and what it read, in the verse's order, and the
        total out of 36. Never a verdict: the doshas and their exceptions
        are clauses; `None` unless asked (`03-design/matching.md`)."""
        parsed = self.batch._matchings
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def porutham(self) -> Optional[Porutham]:
        """The chart matched with the same partner by the ten
        considerations of *Kalaprakasika* XIII (`matching=` asks for both
        systems): whether each agrees and what it read, in the chapter's
        order, how many agree, how many of the chief five, and the p. 76
        exception's clauses. Never a verdict; `None` unless asked
        (`03-design/matching.md`)."""
        parsed = self.batch._poruthams
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def kuja(self) -> Optional[Kuja]:
        """The chart's Kuja dosha beside the same partner's (*Manasagari*,
        jāyābhāva v. 4; `matching=` asks for it with both systems): Mars's
        house by sign from the lagna, the Moon and Venus on each side,
        whether each side carries the dosha under the rules and whether
        both do. Nothing is lifted; `None` unless asked
        (`03-design/matching.md`)."""
        parsed = self.batch._kujas
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def marriage_doshas(self) -> Optional[Tuple[MarriageDosha, ...]]:
        """Every marriage dosha the chart's match with the same partner
        carries, as one list in the answers' own order: the Ashta Koota's
        Bhakoot, Nadi, Gana and the lords' enmity, each of the ten that
        disagrees or agrees only by the p. 76 exception, and each side's Kuja
        dosha, each with whether it is lifted. No severity; `None` unless
        `matching=` asked (`03-design/matching.md`)."""
        parsed = self.batch._marriage_doshas
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def harmonic(self) -> Optional[HarmonicChart]:
        """The chart's harmonic chart: each planet, the ascendant and the
        midheaven at its longitude multiplied, in its equal house from the
        harmonic ascendant (C254), and every pair meeting within the orb,
        12° by default (C252), closest first; `None` unless `harmonic=`
        asked (`03-design/western-harmonics.md`)."""
        parsed = self.batch._harmonics
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def western_houses(self) -> Optional[WesternHouses]:
        """The chart's Western houses: the cusps of the asked division,
        else the profile's for the module, else Placidus (C249), and each
        planet's house and whether Leo reads it with the ascendant (C250);
        `None` unless `western_houses=` asked (`03-design/western-houses.md`)."""
        parsed = self.batch._western_houses
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def midpoints(self) -> Optional[Tuple[MidpointRow, ...]]:
        """The chart's equal distances, closest first: each planet within
        the orb of the axis through two others' midpoint, 0.5° by default
        (C245), on the shorter arc's midpoint or opposite it (C246);
        `None` unless `midpoints=` asked (`03-design/western-midpoints.md`)."""
        parsed = self.batch._midpoints
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def synastry(self) -> Optional[Tuple[SynastryRow, ...]]:
        """The Western aspects between this chart and the partner's, closest
        first; `None` unless `synastry=` asked
        (`03-design/western-synastry.md`)."""
        parsed = self.batch._synastries
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def synastry_parallels(self) -> Optional[Tuple[SynastryParallelRow, ...]]:
        """The parallels between this chart and the partner's, closest
        first; `None` unless `synastry=` asked for `parallels`
        (`03-design/western-declinations.md`)."""
        parsed = self.batch._synastry_parallels
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def synastry_antiscia(self) -> Optional[Tuple[AntiscionRow, ...]]:
        """The antiscia between this chart and the partner's, closest first:
        a planet of this chart whose tropical longitude and one of the
        partner's sum to 180°, or 0° for the contrantiscion, within the
        orb read at the conjunction, Lilly's moieties by default (C244);
        `None` unless `synastry=` asked for `antiscia`
        (`03-design/western-antiscia.md`)."""
        parsed = self.batch._synastry_antiscia
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def synastry_midpoints(self) -> Optional[Tuple[SynastryMidpointRow, ...]]:
        """The equal distances between this chart and the partner's, closest
        first: a planet of one chart within the orb of the axis through two
        of the other's, on the shorter arc's midpoint or opposite it, 0.5°
        by default (C245, C246); `None` unless `synastry=` asked for
        `midpoints` (`03-design/western-midpoints.md`)."""
        parsed = self.batch._synastry_midpoints
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def synastry_composite(self) -> Optional[Composite]:
        """The composite of this chart and the partner's: each planet at the
        near midpoint of its two places, moving at the mean of its two
        speeds, the midheaven at the near midpoint of the two, and the
        lagna at theirs, turned by 180° when it stood before the midheaven
        (C247), in the synastry's zodiac; `None` unless `synastry=` asked
        for `composite` (`03-design/western-composites.md`)."""
        parsed = self.batch._synastry_composites
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def synastry_davison(self) -> Optional[DavisonBirth]:
        """The Davison birth of this chart and the partner: the mean of the
        two instants, of the two latitudes and altitudes, of the two
        longitudes the shorter way round, and of the two clocks, this
        chart's read on the request's (C248); `None` unless `synastry=`
        asked for `davison` (`03-design/western-composites.md`)."""
        parsed = self.batch._synastry_davisons
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def gochar(self) -> Tuple[GocharReading, ...]:
        """The transits read against this chart, one reading an instant in the
        order `gochar["instants"]` asked; empty unless asked for."""
        parsed = self.batch._gochars
        return parsed[self.index] if self.index < len(parsed) else ()

    @property
    def jaimini(self) -> Optional[JaiminiReading]:
        """Jaimini's significators, when `jaimini=True` asked for them."""
        parsed = self.batch._jaiminis
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def avakahada(self) -> Optional[Avakahada]:
        """The Moon's avakahada, when `avakahada=True` asked for it; a
        tropical chart refuses it, named `avakahada`."""
        parsed = self.batch._avakahadas
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def moment(self) -> Optional[Moment]:
        """What the instant falls in, when `moment=True` asked for it."""
        parsed = self.batch._moments
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def vaiseshikamsa(self) -> Optional[VaiseshikamsaReading]:
        """The Vaiseshikamsa, when `vaiseshikamsa=True` asked for it."""
        parsed = self.batch._vaiseshikamsas
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def vimshopaka(self) -> Optional[Vimshopaka]:
        """The Vimshopaka, when `vimshopaka=True` asked for it."""
        parsed = self.batch._vimshopakas
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def dashas(self) -> list[Dasha]:
        """The dashas asked for, in the order asked; empty unless `dashas`
        named some (`03-design/dasha-kernels.md`)."""
        parsed = self.batch._dashas
        return parsed[self.index] if self.index < len(parsed) else []

    @property
    def rules(self) -> Optional[RulesReading]:
        """What this chart answers by rule; `None` unless the request named
        rules (`03-design/rules-at-the-boundary.md`)."""
        parsed = self.batch._rules
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def plans(self) -> Optional[Plans]:
        """What this chart has to say, as the composers wrote it: a key per
        composer the request asked for, each a list of `{key, params}`
        holding no words at all — and only those the request named. An
        item's `params` are the mapping `intl.render`
        takes, so it says itself in the context's locale — and the same plan
        says it in any other (`03-design/plans-at-the-boundary.md`). `None`
        unless the request named a composer."""
        parsed = self.batch._plans
        return parsed[self.index] if self.index < len(parsed) else None

    @property
    def drawings(self) -> list[Drawing]:
        """The charts drawn in the layouts asked for, in the order asked;
        empty unless `drawings` named some (`03-design/chart-geometry.md`).

        Each cell carries both the sign and the house it shows, and the
        bodies standing in it; `marks` places each body at its own degree
        on a wheel and is empty for a grid.
        """
        parsed = self.batch._drawings
        return parsed[self.index] if self.index < len(parsed) else []

    @property
    def vargas(self) -> list[VargaChart]:
        """The divisional charts asked for, in the order they were asked.

        Empty unless `vargas` named some: a caller who wants a birth
        chart does not pay for twenty-one of them
        (`03-design/chart-reading.md` §4).
        """
        decoded = self.batch.decoded
        count = decoded.varga_count
        graha_count = decoded.graha_count
        charts = decoded.vargas
        placed = decoded.varga_grahas
        out: list[VargaChart] = []
        for at in range(count):
            row = self.index * count + at
            base = row * graha_count
            out.append(
                VargaChart(
                    varga=Varga(charts.varga[row]),
                    lagna=VargaPlacement(
                        rashi=Rashi(charts.lagna_rashi[row]),
                        part=charts.lagna_part[row],
                        sign=Rashi(charts.lagna_sign[row]),
                    ),
                    grahas=[
                        PlacedInVarga(
                            graha=Graha(decoded.grahas.graha[self.index * graha_count + j]),
                            at=VargaPlacement(
                                rashi=Rashi(placed.rashi[base + j]),
                                part=placed.part[base + j],
                                sign=Rashi(placed.sign[base + j]),
                            ),
                        )
                        for j in range(graha_count)
                    ],
                )
            )
        return out

    @property
    def grahas(self) -> list[PlacedGraha]:
        """The grahas, in the catalogue's order, one object each.

        The columns underneath are views over the blob's bytes, charts
        outermost; this reads this chart's stride out of them into the
        shape an application wants, which is a row.
        """
        return self._placed(self.batch.decoded.grahas, self.batch.decoded.graha_count)

    @property
    def outer(self) -> list[PlacedGraha]:
        """Uranus, Neptune and Pluto, placed as the grahas are, or an empty
        list unless `outer_planets=True` asked for them.

        >>> # chart = ctx.chart.found(..., outer_planets=True)
        >>> # uranus = next(at for at in chart.outer if at.graha == Graha.URANUS)

        The section holds the same number a chart, so the batch's rows
        divided by its charts is this chart's count.
        """
        decoded = self.batch.decoded
        charts = len(decoded.cast.instant)
        rows = len(decoded.outer.graha)
        count, odd = divmod(rows, charts) if charts else (0, 0)
        if odd:
            raise ValueError(f"outer has {rows} rows for {charts} charts")
        return self._placed(decoded.outer, count)

    @property
    def lilith(self) -> Optional[LilithPosition]:
        """The Black Moon Lilith the request's `lilith` named, placed as
        the grahas are; `None` when it named none. The section holds a
        row a chart or none (`03-design/lilith.md`).

        >>> # chart = ctx.chart.found(..., lilith=Lilith.MEAN)
        >>> # sign = int(chart.lilith.longitude_deg // 30)
        """
        decoded = self.batch.decoded
        columns = decoded.lilith
        rows = len(columns.apogee)
        charts = len(decoded.cast.instant)
        if rows == 0:
            return None
        if rows != charts:
            raise ValueError(f"lilith has {rows} rows for {charts} charts; it is one a chart or none")
        i = self.index
        return LilithPosition(apogee=Lilith(columns.apogee[i]), **_placed_fields(columns, i))

    def _placed(self, columns: Any, count: int) -> list[PlacedGraha]:
        """One chart's stride of a placed-bodies section, a row a body."""
        base = self.index * count
        return [
            PlacedGraha(graha=Graha(columns.graha[i]), **_placed_fields(columns, i))
            for i in range(base, base + count)
        ]

    @property
    def houses(self) -> list[Bhava]:
        """The twelve bhavas for "which house is it in", first to twelfth."""
        return self._bhavas(self.batch.decoded.houses)

    @property
    def chalit(self) -> list[Bhava]:
        """The twelve bhavas of the chart's chalit."""
        return self._bhavas(self.batch.decoded.chalit)

    def _bhavas(self, columns: Any) -> list[Bhava]:
        base = self.index * 12
        return [
            Bhava(madhya_deg=columns.madhya_deg[i], sandhi_deg=columns.sandhi_deg[i])
            for i in range(base, base + 12)
        ]


class ChartBatch:
    """A batch of founded charts at one place, read one chart at a time."""

    def __init__(self, decoded: Charts, dasha_names: Optional[Mapping[int, str]] = None) -> None:
        self.decoded = decoded
        """The blob as its generated decoder read it."""
        self.dasha_names: Mapping[int, str] = dasha_names or {}
        """The full key of each dasha system the founding context registered,
        by its id; a batch read without it names such a system by its id."""

    def __len__(self) -> int:
        """How many charts the batch holds."""
        return self.decoded.chart_count

    @cached_property
    def _rules(self) -> list[RulesReading]:
        """Every chart's answers by rule, parsed once; empty when none were asked for."""
        text = self.decoded.rules
        return json.loads(text) if text else []

    @cached_property
    def _plans(self) -> list[Plans]:
        """Every chart's narrative plans, parsed once; empty when no composer
        was asked for."""
        text = self.decoded.plans
        return json.loads(text) if text else []

    @cached_property
    def _drawings(self) -> list[list[Drawing]]:
        """Every chart's drawings, parsed once however many charts read them."""
        text = self.decoded.drawings
        if not text:
            return []
        written: list[list[str]] = json.loads(self.decoded.svgs) if self.decoded.svgs else []
        return [
            [
                _drawing(raw, written[chart][index] if chart < len(written) else None)
                for index, raw in enumerate(drawings)
            ]
            for chart, drawings in enumerate(json.loads(text))
        ]

    @cached_property
    def _ashtakavargas(self) -> list[Ashtakavarga]:
        """Every chart's Ashtakavarga, decoded once; empty when none was asked for."""
        decoded = self.decoded
        rows = decoded.ashtakavarga
        bins = decoded.ashtakavarga_bindus
        sums = decoded.sarvashtakavarga

        def twelve(column: Any, start: int) -> Tuple[int, ...]:
            return tuple(column[start : start + 12])

        out: list[Ashtakavarga] = []
        for chart in range(rows.length // 7):
            grahas = []
            for g in range(7):
                row = chart * 7 + g
                each = Shodhana(rows.shodhana[row]) is Shodhana.EACH_GRAHA
                grahas.append(
                    GrahaAshtakavarga(
                        graha=Graha(rows.graha[row]),
                        bindus=twelve(bins.bindus, row * 12),
                        reduced=twelve(bins.reduced, row * 12) if each else None,
                        rashi_pinda=rows.rashi_pinda[row],
                        graha_pinda=rows.graha_pinda[row],
                        yoga_pinda=rows.yoga_pinda[row],
                    )
                )
            out.append(
                Ashtakavarga(
                    shodhana=Shodhana(rows.shodhana[chart * 7]),
                    ekadhipatya=Ekadhipatya(rows.ekadhipatya[chart * 7]),
                    grahas=tuple(grahas),
                    sarva=twelve(sums.sarva, chart * 12),
                    trikona=twelve(sums.trikona, chart * 12),
                    reduced=twelve(sums.reduced, chart * 12),
                )
            )
        return out

    @cached_property
    def _bhava_balas(self) -> list[BhavaBala]:
        """Every chart's Bhava bala, decoded once; empty when none was asked for."""
        c = self.decoded.bhava_bala
        return [
            BhavaBala(
                bhavas=tuple(
                    BhavaStrength(
                        bhava=h + 1,
                        lord=Graha(c.lord[chart * 12 + h]),
                        adhipati=c.adhipati[chart * 12 + h],
                        dig=c.dig[chart * 12 + h],
                        drishti=c.drishti[chart * 12 + h],
                        special=c.special[chart * 12 + h],
                        virupas=c.virupas[chart * 12 + h],
                    )
                    for h in range(12)
                )
            )
            for chart in range(c.length // 12)
        ]

    @cached_property
    def _shadbalas(self) -> list[Shadbala]:
        """Every chart's Shadbala, decoded once; empty when none was asked for."""
        c = self.decoded.shadbala

        def graha(row: int) -> GrahaShadbala:
            return GrahaShadbala(
                graha=Graha(c.graha[row]),
                sthana=SthanaBala(
                    uchcha=c.uchcha[row],
                    saptavargaja=c.saptavargaja[row],
                    ojayugma=c.ojayugma[row],
                    kendradi=c.kendradi[row],
                    drekkana=c.drekkana[row],
                ),
                dig=c.dig[row],
                kaala=KaalaBala(
                    nathonnatha=c.nathonnatha[row],
                    paksha=c.paksha[row],
                    tribhaga=c.tribhaga[row],
                    abda=c.abda[row],
                    masa=c.masa[row],
                    vara=c.vara[row],
                    hora=c.hora[row],
                    ayana=c.ayana[row],
                    yuddha=c.yuddha[row],
                ),
                cheshta=c.cheshta[row],
                naisargika=c.naisargika[row],
                drik=c.drik[row],
                virupas=c.virupas[row],
                rupas=c.rupas[row],
                required_rupas=c.required_rupas[row],
                strong=c.strong[row] == 1,
                ishta=c.ishta[row],
                kashta=c.kashta[row],
                subha_rashmi=c.subha_rashmi[row],
                ashubha_rashmi=c.ashubha_rashmi[row],
            )

        return [
            Shadbala(grahas=tuple(graha(row) for row in range(chart * 7, chart * 7 + 7)))
            for chart in range(c.length // 7)
        ]

    @cached_property
    def _dasha_phalas(self) -> list[DashaPhalaReading]:
        """Every chart's dasha phala, decoded once; empty when none was asked for."""
        c = self.decoded.dasha_phala
        subhankas = (
            c.subhanka_d1,
            c.subhanka_d2,
            c.subhanka_d3,
            c.subhanka_d7,
            c.subhanka_d9,
            c.subhanka_d12,
            c.subhanka_d30,
        )
        return [
            DashaPhalaReading(
                grahas=tuple(
                    GrahaDashaPhala(
                        graha=Graha(c.graha[row]),
                        subhankas=tuple(column[row] for column in subhankas),
                        subhanka=c.subhanka[row],
                        asubhanka=c.asubhanka[row],
                        nature=Nature(c.nature[row]),
                        phase=DashaPhase(c.phase[row]),
                        favourable=c.favourable[row] == 1,
                        unfavourable=c.unfavourable[row] == 1,
                    )
                    for row in range(chart * 9, chart * 9 + 9)
                )
            )
            for chart in range(c.length // 9)
        ]

    @cached_property
    def _jaiminis(self) -> list[JaiminiReading]:
        """Every chart's Jaimini significators, decoded once; empty when none
        were asked for."""
        c = self.decoded.jaimini
        h = self.decoded.jaimini_grahas
        s = self.decoded.jaimini_sthira_karakas
        kb = self.decoded.jaimini_karaka_bhavas

        def reading(chart: int) -> JaiminiReading:
            outcome = BrahmaOutcome(c.brahma_outcome[chart])
            found = outcome is BrahmaOutcome.FOUND
            return JaiminiReading(
                karakamsha=Karakamsha(
                    atmakaraka=Graha(c.atmakaraka[chart]),
                    sign=Rashi(c.karakamsha[chart]),
                    in_rasi=tuple(h.in_rasi[chart * 9 : chart * 9 + 9]),
                    in_navamsha=tuple(h.in_navamsha[chart * 9 : chart * 9 + 9]),
                ),
                brahma=Brahma(
                    rule=BrahmaRule(c.brahma_rule[chart]),
                    counted_from=Rashi(c.counted_from[chart]),
                    qualified=tuple(_members(c.qualified[chart], _NINE)),
                    graha=Graha(c.brahma[chart]) if found else None,
                    passed_from=(
                        Graha(c.passed_from[chart]) if c.passed_from_present[chart] == 1 else None
                    ),
                    none=None if found else outcome,
                ),
                graha_arudhas=tuple(
                    Rashi(h.arudha[row]) if h.arudha_present[row] == 1 else None
                    for row in range(chart * 9, chart * 9 + 9)
                ),
                sthira_karakas=tuple(
                    SthiraKaraka(
                        signification=Signification(s.signification[row]),
                        candidates=tuple(_members(s.candidates[row], _NINE)),
                        graha=Graha(s.graha[row]),
                        chosen_by=ChosenBy(s.chosen_by[row]),
                    )
                    for row in range(chart * 10, chart * 10 + 10)
                ),
                karaka_bhavas=tuple(
                    KarakaBhava(
                        graha=Graha(kb.graha[row]),
                        house=kb.house[row],
                        signification=Signification(kb.signification[row]),
                        sign=Rashi(kb.sign[row]),
                    )
                    for row in range(chart * 7, chart * 7 + 7)
                ),
            )

        return [reading(chart) for chart in range(c.length)]

    @cached_property
    def _moments(self) -> list[Moment]:
        """Every chart's moment, decoded once; empty when none was asked
        for."""
        c = self.decoded.moment

        return [
            Moment(
                rising=RisingSign(
                    sign=Rashi(c.sign[chart]),
                    rose=_number_or_none(c.rose[chart]),
                    sets=_number_or_none(c.sets[chart]),
                ),
                eclipse=MomentEclipse(
                    kind=BirthEclipse(c.eclipse[chart]),
                    greatest=_number_or_none(c.greatest[chart]),
                ),
                nakshatra=None
                if math.isnan(c.nakshatra_entered[chart])
                else MoonStay(
                    entered=c.nakshatra_entered[chart],
                    leaves=c.nakshatra_leaves[chart],
                    bhayat=GhatiPala(c.bhayat_ghati[chart], c.bhayat_pala[chart], c.bhayat_vipala[chart]),
                    bhabhoga=GhatiPala(c.bhabhoga_ghati[chart], c.bhabhoga_pala[chart], c.bhabhoga_vipala[chart]),
                ),
            )
            for chart in range(c.length)
        ]

    @cached_property
    def _avakahadas(self) -> list[Avakahada]:
        """Every chart's avakahada, decoded once; empty when none was asked
        for."""
        c = self.decoded.avakahada
        text = self.decoded.avakahada_syllables
        syllables = json.loads(text) if text else []
        return [
            Avakahada(
                nakshatra=Nakshatra(c.nakshatra[chart]),
                pada=c.pada[chart],
                rashi=Rashi(c.rashi[chart]),
                nakshatra_lord=Graha(c.nakshatra_lord[chart]),
                rashi_lord=Graha(c.rashi_lord[chart]),
                varna=Varna(c.varna[chart]),
                yoni=Yoni(c.yoni[chart]),
                gana=Gana(c.gana[chart]),
                nadi=Nadi(c.nadi[chart]),
                syllable=BirthSyllable(
                    cell=c.cell[chart],
                    devanagari=syllables[chart][0],
                    iast=syllables[chart][1],
                    varga=NameVarga(c.varga[chart]),
                ),
                ghata=Ghata(
                    chandra=Rashi(c.ghata_chandra[chart]),
                    tithi=TithiClass(c.ghata_tithi[chart]),
                    vara=Vara(c.ghata_vara[chart]),
                    nakshatra=Nakshatra(c.ghata_nakshatra[chart]),
                ),
                paya_by_nakshatra=Paya(c.paya_by_nakshatra[chart]),
                paya_by_house=Paya(c.paya_by_house[chart]),
            )
            for chart in range(c.length)
        ]

    @cached_property
    def _prashnas(self) -> list[Prashna]:
        """Every chart's prashna, parsed once; empty when none was asked
        for."""
        text = self.decoded.prashna
        return [_prashna(raw) for raw in json.loads(text)] if text else []

    @cached_property
    def _remedies(self) -> list[Remedies]:
        """Every chart's remedies, parsed once; empty when none was asked
        for."""
        text = self.decoded.remedies
        return [_remedies(raw) for raw in json.loads(text)] if text else []

    @cached_property
    def _lalkitabs(self) -> list[LalKitab]:
        """Every chart's Lal Kitab, parsed once; empty when none was asked
        for."""
        text = self.decoded.lalkitab
        return [_lalkitab(raw) for raw in json.loads(text)] if text else []

    @cached_property
    def _sarvatobhadras(self) -> list[Tuple[Sarvatobhadra, ...]]:
        """Every chart's Sarvatobhadra readings, parsed once; empty when none
        was asked for."""
        text = self.decoded.sarvatobhadra
        return [tuple(_sarvatobhadra(raw) for raw in chart) for chart in json.loads(text)] if text else []

    @cached_property
    def _dossiers(self) -> list[str]:
        """Every chart's dossier, parsed once; empty when none was asked
        for."""
        text = self.decoded.dossier
        return [str(chart) for chart in json.loads(text)] if text else []

    @cached_property
    def _western_configurations(self) -> list[Tuple[WesternConfiguration, ...]]:
        """Every chart's aspect configurations, parsed once; empty when
        none were asked for."""
        text = self.decoded.western_configurations
        return [tuple(_western_configuration(raw) for raw in chart) for chart in json.loads(text)] if text else []

    @cached_property
    def _masa_praveshas(self) -> list[Tuple[MasaPravesha, ...]]:
        """Every chart's month or day charts, parsed once; empty when none
        was asked for."""
        text = self.decoded.masa_pravesha
        return [tuple(_masa_pravesha(raw) for raw in chart) for chart in json.loads(text)] if text else []

    @cached_property
    def _tithi_praveshas(self) -> list[Tuple[TithiPravesha, ...]]:
        """Every chart's tithi praveshas, parsed once; empty when none was
        asked for."""
        text = self.decoded.tithi_pravesha
        return [tuple(_tithi_pravesha(raw) for raw in chart) for chart in json.loads(text)] if text else []

    @cached_property
    def _rectifications(self) -> list[Rectification]:
        """Every chart's rectification, parsed once; empty when none was
        asked for."""
        text = self.decoded.rectification
        return [_rectification(raw) for raw in json.loads(text)] if text else []

    @cached_property
    def _kps(self) -> list[KpReading]:
        """Every chart's KP reading, parsed once; empty when none was asked
        for."""
        text = self.decoded.kp
        return [_kp_reading(raw) for raw in json.loads(text)] if text else []

    @cached_property
    def _considerations(self) -> list[Considerations]:
        """Every chart's considerations, decoded once; empty when none were
        asked for. `considerations` holds a row a chart,
        `consideration_perfections` two and `consideration_orbs` seven."""
        c = self.decoded.considerations
        p = self.decoded.consideration_perfections
        o = self.decoded.consideration_orbs
        charts = len(self.decoded.cast.instant)
        if c.length == 0:
            return []
        if c.length != charts or p.length != 2 * charts or o.length != 7 * charts:
            raise TeistroError(
                Status.INTERNAL,
                f"considerations has {c.length} rows, consideration_perfections {p.length}"
                f" and consideration_orbs {o.length} for {charts} charts; they are one, two and seven a chart",
            )

        def perfection(row: int) -> Optional[Perfection]:
            if p.present[row] != 1:
                return None
            return Perfection(
                planet=Graha(p.planet[row]),
                aspect=PtolemaicAspect(p.aspect[row]),
                days=p.days[row],
                gap_deg=p.gap_deg[row],
            )

        def read(k: int) -> Considerations:
            return Considerations(
                radicality=Radicality(
                    hour_lord=Graha(c.hour_lord[k]),
                    ascendant_lord=Graha(c.ascendant_lord[k]),
                    grounds=tuple(_members(c.radical_grounds[k], RadicalGround)),
                ),
                ascendant=AscendantClause(
                    sign=Rashi(c.ascendant_sign[k]),
                    degree=c.ascendant_degree[k],
                    early=c.ascendant_early[k] == 1,
                    late=c.ascendant_late[k] == 1,
                    short_ascension=c.short_ascension[k] == 1,
                ),
                moon=MoonClause(
                    sign=Rashi(c.moon_sign[k]),
                    degree=c.moon_degree[k],
                    late=c.moon_late[k] == 1,
                    late_sign=c.moon_late_sign[k] == 1,
                    via_combusta=c.via_combusta[k] == 1,
                    course=MoonCourse(
                        next=perfection(2 * k),
                        within_orb=perfection(2 * k + 1),
                        days_in_sign=c.days_in_sign[k],
                        eased=c.eased[k] == 1,
                    ),
                ),
                seventh=SeventhClause(
                    cusp_deg=c.seventh_cusp_deg[k],
                    lord=Graha(c.seventh_lord[k]),
                    infortunes_in_house=tuple(_members(c.seventh_infortunes[k], _SEVEN)),
                    lord_retrograde=c.seventh_lord_retrograde[k] == 1,
                    lord_combust=c.seventh_lord_combust[k] == 1,
                    lord_in_fall=c.seventh_lord_in_fall[k] == 1,
                    lord_in_infortune_term=c.seventh_lord_in_infortune_term[k] == 1,
                    lord_net=c.seventh_lord_net[k],
                ),
                saturn_house=c.saturn_house[k],
                saturn_retrograde=c.saturn_retrograde[k] == 1,
                ascendant_lord_combust=c.ascendant_lord_combust[k] == 1,
                rules=ConsiderationRules(
                    moon_late_from_deg=c.moon_late_from_deg[k],
                    orbs_deg=tuple(o.orb_deg[7 * k + n] for n in range(7)),
                ),
            )

        return [read(k) for k in range(charts)]

    @cached_property
    def _progressions(self) -> list[Progressions]:
        """Every chart's progressions, decoded once; empty when none were
        asked for. `progressions` holds a row a chart, the progressed and
        directed planets graha-count rows a chart when an instant was asked,
        and the contacts are ragged by the row's count."""
        p = self.decoded.progressions
        g = self.decoded.progressed_grahas
        d = self.decoded.directed_grahas
        c = self.decoded.progressed_contacts
        r = self.decoded.progressed_parallels
        u = self.decoded.progressed_mutual_contacts
        charts = len(self.decoded.cast.instant)
        if p.length == 0:
            return []
        asked = not math.isnan(p.life[0])
        per_chart = g.length // charts if asked else 0
        if (
            p.length != charts
            or d.length != g.length
            or g.length != per_chart * charts
            or c.length != sum(p.contact_count)
            or r.length != sum(p.parallel_count)
            or u.length != sum(p.mutual_count)
        ):
            raise TeistroError(
                Status.INTERNAL,
                f"progressions has {p.length} rows, progressed_grahas {g.length},"
                f" directed_grahas {d.length}, progressed_contacts {c.length},"
                f" progressed_parallels {r.length} and progressed_mutual_contacts {u.length}"
                f" for {charts} charts",
            )
        read: list[Progressions] = []
        contact = 0
        parallel = 0
        mutual_at = 0
        for k in range(charts):
            planets = range(k * per_chart, (k + 1) * per_chart)
            contacts: Optional[Tuple[ProgressedContact, ...]] = None
            if p.contacts_asked[k] == 1:
                rows = range(contact, contact + p.contact_count[k])
                contacts = tuple(
                    ProgressedContact(
                        life=c.life[at],
                        sky=c.sky[at],
                        graha=Graha(c.graha[at]),
                        to=_point_at(c.to_lagna[at], c.to_graha[at], c.to_midheaven[at]),
                        angle=c.angle[at],
                        motion=Motion(c.motion[at]),
                    )
                    for at in rows
                )
            contact += p.contact_count[k]
            parallels: Optional[Tuple[ProgressedParallel, ...]] = None
            if p.parallels_asked[k] == 1:
                parallels = tuple(
                    ProgressedParallel(
                        graha=Graha(r.graha[at]),
                        to=_point_at(r.to_lagna[at], r.to_graha[at], r.to_midheaven[at]),
                        enters=_number_or_none(r.enters[at]),
                        leaves=_number_or_none(r.leaves[at]),
                        closest=r.closest[at],
                        closest_deg=r.closest_deg[at],
                        contrary=r.contrary[at] == 1,
                    )
                    for at in range(parallel, parallel + p.parallel_count[k])
                )
            parallel += p.parallel_count[k]
            mutual: Optional[Tuple[MutualContact, ...]] = None
            if p.mutual_asked[k] == 1:
                mutual = tuple(
                    MutualContact(
                        life=u.life[at],
                        sky=u.sky[at],
                        first=Graha(u.first[at]),
                        second=Graha(u.second[at]),
                        angle=u.angle[at],
                    )
                    for at in range(mutual_at, mutual_at + p.mutual_count[k])
                )
            mutual_at += p.mutual_count[k]
            read.append(
                Progressions(
                    progressed=Progressed(
                        life=p.life[k],
                        sky=p.sky[k],
                        armc_deg=p.armc_deg[k],
                        angles=ProgressedAngles(ascendant_deg=p.ascendant_deg[k], midheaven_deg=p.midheaven_deg[k]),
                        grahas=tuple(
                            ProgressedPlanet(
                                graha=Graha(g.graha[at]),
                                longitude_deg=g.longitude_deg[at],
                                tropical_deg=g.tropical_deg[at],
                                speed_deg_per_day=g.speed_deg_per_day[at],
                            )
                            for at in planets
                        ),
                    )
                    if asked
                    else None,
                    directed=Directed(
                        life=p.life[k],
                        arc_deg=p.arc_deg[k],
                        ascendant_deg=p.directed_ascendant_deg[k],
                        midheaven_deg=p.directed_midheaven_deg[k],
                        planets=tuple(
                            DirectedPlanet(graha=Graha(d.graha[at]), longitude_deg=d.longitude_deg[at])
                            for at in planets
                        ),
                    )
                    if asked
                    else None,
                    contacts=contacts,
                    parallels=parallels,
                    mutual=mutual,
                )
            )
        return read

    def _ragged(self, counts: Sequence[int], rows: int, names: str, read: Callable[[int], T]) -> list[Tuple[T, ...]]:
        """A per-chart table from a count column and the rows it is ragged
        by: each chart's rows, or none at all when the column is empty
        because nothing was asked."""
        return _ragged_in(len(self.decoded.cast.instant), counts, rows, names, read)

    @cached_property
    def _western_aspects(self) -> list[Tuple[WesternAspectRow, ...]]:
        """Every chart's Western aspect table, decoded once; empty when none
        was asked for. `western_aspects` holds a row a chart and
        `western_aspect_rows` is ragged by its count."""
        r = self.decoded.western_aspect_rows
        return self._ragged(
            self.decoded.western_aspects.count,
            r.length,
            "western_aspects and western_aspect_rows",
            lambda at: WesternAspectRow(
                first=Graha(r.first[at]),
                second=Graha(r.second[at]),
                aspect=WesternAspect(r.aspect[at]),
                apart_deg=r.apart_deg[at],
                from_exact_deg=r.from_exact_deg[at],
                orb_deg=r.orb_deg[at],
                applying=r.applying[at] == 1,
            ),
        )

    @cached_property
    def _synastries(self) -> list[Tuple[SynastryRow, ...]]:
        """Every chart's synastry with the partner, decoded once; empty when
        none was asked for. `synastry` holds a row a chart and
        `synastry_rows` is ragged by its count."""
        r = self.decoded.synastry_rows
        return self._ragged(
            self.decoded.synastry.count,
            r.length,
            "synastry and synastry_rows",
            lambda at: SynastryRow(
                first=_point_at(r.first_lagna[at], r.first_graha[at]),
                second=_point_at(r.second_lagna[at], r.second_graha[at]),
                aspect=WesternAspect(r.aspect[at]),
                apart_deg=r.apart_deg[at],
                from_exact_deg=r.from_exact_deg[at],
                orb_deg=r.orb_deg[at],
            ),
        )

    @cached_property
    def _antiscia(self) -> list[Antiscia]:
        """Every chart's antiscia, decoded once; empty when none were asked
        for. `antiscia` holds a row a chart, and `antiscion_points` and
        `antiscion_rows` are ragged by its two counts."""
        row = self.decoded.antiscia
        p = self.decoded.antiscion_points
        r = self.decoded.antiscion_rows
        points = self._ragged(row.point_count, p.length, "antiscia and antiscion_points", lambda at: at)
        pairs = self._ragged(row.pair_count, r.length, "antiscia and antiscion_rows", lambda at: _antiscion_row(r, at))
        c = self.decoded.antiscion_cusp_rows
        on_cusps = self._ragged(
            row.cusp_count,
            c.length,
            "antiscia and antiscion_cusp_rows",
            lambda at: CuspAntiscion(graha=Graha(c.graha[at]), house=c.house[at], contrary=c.contrary[at] == 1),
        )
        return [
            Antiscia(
                points=tuple(
                    Antiscion(
                        graha=Graha(p.graha[at]),
                        antiscion_deg=p.antiscion_deg[at],
                        contrantiscion_deg=p.contrantiscion_deg[at],
                    )
                    for at in rows
                ),
                pairs=pairs[k],
                unpaired=tuple(Graha(p.graha[at]) for at in rows if p.paired[at] == 0),
                on_cusps=on_cusps[k] if on_cusps else (),
                cusp_system=None if row.cusp_system[k] == _NO_HOUSE_SYSTEM else HouseSystem(row.cusp_system[k]),
            )
            for k, rows in enumerate(points)
        ]

    @cached_property
    def _matchings(self) -> list[AshtaKoota]:
        """Every chart's match with the record's partner, decoded once;
        empty when none was asked for."""
        return _matchings_in(self.decoded.matchings, self.decoded.matching_kootas, len(self.decoded.cast.instant))

    @cached_property
    def _poruthams(self) -> list[Porutham]:
        """Every chart's ten considerations with the record's partner,
        decoded once; empty when none was asked for."""
        return _poruthams_in(self.decoded.poruthams, self.decoded.porutham_rows, len(self.decoded.cast.instant))

    @cached_property
    def _kujas(self) -> list[Kuja]:
        """Every chart's Kuja dosha with the record's partner, decoded once;
        empty when none was asked for. `kujas` holds a row a chart."""
        k = self.decoded.kujas
        references: Tuple[Literal["LAGNA", "MOON", "VENUS"], ...] = ("LAGNA", "MOON", "VENUS")

        def side(who: str, at: int) -> KujaSide:
            return KujaSide(
                readings=tuple(
                    KujaReading(
                        reference,
                        getattr(k, f"{who}_{reference.lower()}_house")[at],
                        getattr(k, f"{who}_{reference.lower()}_in_houses")[at] == 1,
                    )
                    for reference in references
                ),
                dosha=getattr(k, f"{who}_dosha")[at] == 1,
                held=KujaLifts.of_bits(getattr(k, f"{who}_held")[at]),
                lifted=getattr(k, f"{who}_lifted")[at] == 1,
            )

        return [Kuja(side("bride", at), side("groom", at), k.both[at] == 1) for at in range(len(k.both))]

    @cached_property
    def _marriage_doshas(self) -> list[Tuple[MarriageDosha, ...]]:
        """Every chart's marriage doshas, decoded once; empty when none was
        asked for. `marriage_doshas` holds a count a chart and
        `marriage_dosha_rows` the entries ragged under it."""
        r = self.decoded.marriage_dosha_rows

        def entry(row: int) -> MarriageDosha:
            system = DoshaSystem(r.system[row])
            kuja = system is DoshaSystem.KUJA
            return MarriageDosha(
                system=system,
                koota=None if kuja else Koota(r.koota[row]),
                side=MatchRole(r.side[row]) if kuja else None,
                lifted=r.lifted[row] == 1,
            )

        return self._ragged(self.decoded.marriage_doshas.count, len(r.system), "marriage_doshas and marriage_dosha_rows", entry)

    @cached_property
    def _harmonics(self) -> list[HarmonicChart]:
        """Every chart's harmonic chart, decoded once; empty when none was
        asked for. `harmonics` holds a row a chart, and `harmonic_points`
        and `harmonic_rows` are ragged by its two counts."""
        h = self.decoded.harmonics
        p = self.decoded.harmonic_points
        r = self.decoded.harmonic_rows
        points = self._ragged(
            h.point_count,
            p.length,
            "harmonics and harmonic_points",
            lambda at: HarmonicPlaced(
                point=_harmonic_point(p.angle[at], p.graha[at]),
                longitude_deg=p.longitude_deg[at],
                house=p.house[at],
            ),
        )
        rows = self._ragged(
            h.row_count,
            r.length,
            "harmonics and harmonic_rows",
            lambda at: HarmonicRow(
                first=_harmonic_point(r.first_angle[at], r.first_graha[at]),
                second=_harmonic_point(r.second_angle[at], r.second_graha[at]),
                apart_deg=r.apart_deg[at],
                multiple=r.multiple[at],
                orb_deg=r.orb_deg[at],
            ),
        )
        return [
            HarmonicChart(harmonic=h.number[k], points=placed, rows=rows[k]) for k, placed in enumerate(points)
        ]

    @cached_property
    def _western_houses(self) -> list[WesternHouses]:
        """Every chart's Western houses, decoded once; empty when none were
        asked for. `western_houses` holds a row a chart, `western_house_cusps`
        twelve a chart, and `western_house_planets` is ragged by its count."""
        h = self.decoded.western_houses
        g = self.decoded.western_house_planets
        cusps = self._ragged(
            [12] * h.length,
            self.decoded.western_house_cusps.length,
            "western_houses and western_house_cusps",
            lambda at: self.decoded.western_house_cusps.cusp_deg[at],
        )
        planets = self._ragged(
            h.planet_count,
            g.length,
            "western_houses and western_house_planets",
            lambda at: WesternHousePlacement(
                graha=Graha(g.graha[at]), house=g.house[at], with_ascendant=g.with_ascendant[at] == 1
            ),
        )
        return [
            WesternHouses(
                system=HouseSystem(h.system[k]),
                cusps_deg=cusps[k],
                ascendant_deg=h.ascendant_deg[k],
                reach_deg=h.reach_deg[k],
                planets=rows,
            )
            for k, rows in enumerate(planets)
        ]

    @cached_property
    def _midpoints(self) -> list[Tuple[MidpointRow, ...]]:
        """Every chart's equal distances, decoded once; empty when none were
        asked for. `midpoints` holds a row a chart and `midpoint_rows` is
        ragged by its count."""
        r = self.decoded.midpoint_rows
        return self._ragged(
            self.decoded.midpoints.count,
            r.length,
            "midpoints and midpoint_rows",
            lambda at: MidpointRow(*_midpoint_cells(r, at)),
        )

    @cached_property
    def _synastry_midpoints(self) -> list[Tuple[SynastryMidpointRow, ...]]:
        """Every chart's equal distances with the partner, decoded once;
        empty when none were asked for. `synastry_midpoints` holds a row a
        chart and `synastry_midpoint_rows` is ragged by its count."""
        r = self.decoded.synastry_midpoint_rows
        return self._ragged(
            self.decoded.synastry_midpoints.count,
            r.length,
            "synastry_midpoints and synastry_midpoint_rows",
            lambda at: SynastryMidpointRow(*_midpoint_cells(r, at), partners_pair=r.partners_pair[at] == 1),
        )

    @cached_property
    def _synastry_antiscia(self) -> list[Tuple[AntiscionRow, ...]]:
        """Every chart's antiscia with the partner, decoded once; empty when
        none were asked for. `synastry_antiscia` holds a row a chart and
        `synastry_antiscion_rows` is ragged by its count."""
        r = self.decoded.synastry_antiscion_rows
        return self._ragged(
            self.decoded.synastry_antiscia.count,
            r.length,
            "synastry_antiscia and synastry_antiscion_rows",
            lambda at: _antiscion_row(r, at),
        )

    @cached_property
    def _synastry_composites(self) -> list[Composite]:
        """Every chart's composite with the partner, decoded once; empty
        when none was asked for. `synastry_composites` holds a row a chart
        and `synastry_composite_rows` is ragged by its count."""
        c = self.decoded.synastry_composites
        r = self.decoded.synastry_composite_rows
        planets = self._ragged(
            c.count,
            r.length,
            "synastry_composites and synastry_composite_rows",
            lambda at: CompositePlanet(
                graha=Graha(r.graha[at]),
                longitude_deg=r.longitude_deg[at],
                speed_deg_per_day=r.speed_deg_per_day[at],
            ),
        )
        u = self.decoded.synastry_composite_cusps
        cusps = self._ragged(
            c.cusp_count, u.length, "synastry_composites and synastry_composite_cusps", lambda at: u.cusp_deg[at]
        )
        return [
            Composite(
                planets=rows,
                lagna_deg=c.lagna_deg[k],
                midheaven_deg=c.midheaven_deg[k],
                lagna_turned=c.lagna_turned[k] == 1,
                cusps_deg=cusps[k] or None,
            )
            for k, rows in enumerate(planets)
        ]

    @cached_property
    def _synastry_davisons(self) -> list[DavisonBirth]:
        """Every chart's Davison birth with the partner, decoded once; empty
        when none was asked for, and a row a chart otherwise."""
        b = self.decoded.synastry_davisons
        charts = len(self.decoded.cast.instant)
        if b.length not in (0, charts):
            raise TeistroError(
                Status.INTERNAL, f"synastry_davisons has {b.length} rows for {charts} charts; it is one a chart or none"
            )
        return [
            DavisonBirth(
                instant=b.instant[k],
                place=Observer(
                    latitude_deg=Latitude(b.latitude_deg[k]),
                    longitude_deg=Longitude(b.longitude_deg[k]),
                    altitude_m=Altitude(b.altitude_m[k]),
                ),
                utc_offset_seconds=b.utc_offset_seconds[k],
            )
            for k in range(b.length)
        ]

    @cached_property
    def _synastry_parallels(self) -> list[Tuple[SynastryParallelRow, ...]]:
        """Every chart's parallels with the partner, decoded once; empty when
        none were asked for. `synastry_parallels` holds a row a chart and
        `synastry_parallel_rows` is ragged by its count."""
        r = self.decoded.synastry_parallel_rows
        return self._ragged(
            self.decoded.synastry_parallels.count,
            r.length,
            "synastry_parallels and synastry_parallel_rows",
            lambda at: SynastryParallelRow(
                first=_point_at(r.first_lagna[at], r.first_graha[at]),
                second=_point_at(r.second_lagna[at], r.second_graha[at]),
                contrary=r.contrary[at] == 1,
                apart_deg=r.apart_deg[at],
                orb_deg=r.orb_deg[at],
            ),
        )

    @cached_property
    def _declinations(self) -> Tuple[list[Declinations], list[Tuple[ParallelRow, ...]]]:
        """Every chart's declinations and parallels, decoded once; both empty
        when none were asked for. `declinations` holds a row a chart, and
        `declination_rows` and `parallel_rows` are ragged by its two
        counts."""
        row = self.decoded.declinations
        rows = self.decoded.declination_rows
        p = self.decoded.parallel_rows
        grahas = self._ragged(
            row.graha_count,
            rows.length,
            "declinations and declination_rows",
            lambda at: Declined(graha=Graha(rows.graha[at]), declination_deg=rows.declination_deg[at]),
        )
        declinations = [
            Declinations(
                obliquity_deg=row.obliquity_deg[k],
                grahas=planets,
                lagna_deg=row.lagna_deg[k],
                midheaven_deg=row.midheaven_deg[k],
            )
            for k, planets in enumerate(grahas)
        ]
        parallels = self._ragged(
            row.parallel_count,
            p.length,
            "declinations and parallel_rows",
            lambda at: ParallelRow(
                first=Graha(p.first[at]),
                second=Graha(p.second[at]),
                contrary=p.contrary[at] == 1,
                apart_deg=p.apart_deg[at],
                orb_deg=p.orb_deg[at],
            ),
        )
        return declinations, parallels

    @cached_property
    def _perfections(self) -> list[Matter]:
        """Every chart's perfection, decoded once; empty when none was asked
        for. `perfection` holds a row a chart, its impediments,
        translations and collections ragged by that row's counts, and
        `perfection_orbs` seven a chart."""
        m = self.decoded.perfection
        i = self.decoded.perfection_impediments
        t = self.decoded.perfection_translations
        c = self.decoded.perfection_collections
        o = self.decoded.perfection_orbs
        charts = len(self.decoded.cast.instant)
        if m.length == 0:
            return []
        if m.length != charts or o.length != 7 * charts:
            raise TeistroError(
                Status.INTERNAL,
                f"perfection has {m.length} rows and perfection_orbs {o.length}"
                f" for {charts} charts; they are one and seven a chart",
            )
        for name, section, counts in (
            ("perfection_impediments", i, m.impediment_count),
            ("perfection_translations", t, m.translation_count),
            ("perfection_collections", c, m.collection_count),
        ):
            if section.length != sum(counts):
                raise TeistroError(
                    Status.INTERNAL,
                    f"{name} has {section.length} rows and the charts count {sum(counts)}",
                )

        def dignity(bits: int) -> EssentialDignity:
            return EssentialDignity(**{flag: bool(bits >> n & 1) for n, flag in enumerate(_DIGNITY_FLAGS)})

        def impediment(at: int) -> Impediment:
            return Impediment(
                kind=ImpedimentKind(i.kind[at]),
                significator=Graha(i.significator[at]),
                third=Graha(i.third[at]) if i.third_present[at] == 1 else None,
                aspect=PtolemaicAspect(i.aspect[at]),
                days=i.days[at],
            )

        def translation(at: int) -> Translation:
            return Translation(
                translator=Graha(t.translator[at]),
                from_=Graha(t.from_[at]),
                to=Graha(t.to[at]),
                separating=Separation(
                    aspect=PtolemaicAspect(t.separating_aspect[at]),
                    past_deg=t.separating_past_deg[at],
                ),
                aspect=PtolemaicAspect(t.aspect[at]),
                days=t.days[at],
                received=dignity(t.received[at]),
            )

        def collection(at: int) -> Collection:
            return Collection(
                collector=Graha(c.collector[at]),
                from_querent=ContactAhead(
                    aspect=PtolemaicAspect(c.from_querent_aspect[at]), days=c.from_querent_days[at]
                ),
                from_quesited=ContactAhead(
                    aspect=PtolemaicAspect(c.from_quesited_aspect[at]), days=c.from_quesited_days[at]
                ),
                collector_in_querent=dignity(c.collector_in_querent[at]),
                collector_in_quesited=dignity(c.collector_in_quesited[at]),
                querent_in_collector=dignity(c.querent_in_collector[at]),
                quesited_in_collector=dignity(c.quesited_in_collector[at]),
            )

        impediments = [0, *itertools.accumulate(m.impediment_count)]
        translations = [0, *itertools.accumulate(m.translation_count)]
        collections = [0, *itertools.accumulate(m.collection_count)]

        def read(k: int) -> Matter:
            application = None
            if m.application_present[k] == 1:
                application = Application(
                    aspect=PtolemaicAspect(m.application_aspect[k]),
                    days=m.application_days[k],
                    applying=Graha(m.applying[k]),
                    kind=ApplicationKind(m.application_kind[k]),
                    gap_deg=m.gap_deg[k],
                    within_moieties=m.within_moieties[k] == 1,
                )
            separation = None
            if m.separation_present[k] == 1:
                separation = Separation(
                    aspect=PtolemaicAspect(m.separation_aspect[k]),
                    past_deg=m.separation_past_deg[k],
                )
            horizon_rule = m.horizon_rule_days[k]
            return Matter(
                querent=Graha(m.querent[k]),
                quesited=Graha(m.quesited[k]),
                application=application,
                separation=separation,
                impediments=tuple(impediment(at) for at in range(impediments[k], impediments[k + 1])),
                translations=tuple(translation(at) for at in range(translations[k], translations[k + 1])),
                collections=tuple(collection(at) for at in range(collections[k], collections[k + 1])),
                ways=Ways(
                    querent=SignificatorPlace(
                        planet=Graha(m.querent[k]),
                        house=m.querent_house[k],
                        dignity=dignity(m.querent_dignity[k]),
                    ),
                    quesited=SignificatorPlace(
                        planet=Graha(m.quesited[k]),
                        house=m.quesited_house[k],
                        dignity=dignity(m.quesited_dignity[k]),
                    ),
                    mutual_by_house=m.mutual_by_house[k] == 1,
                    infortunes_between=tuple(_members(m.infortunes_between[k], _SEVEN)),
                    moon_relays=m.moon_relays[k] == 1,
                    quesited_in_ascendant=m.quesited_in_ascendant[k] == 1,
                    held=tuple(_members(m.ways_held[k], Way)),
                ),
                horizon_days=m.horizon_days[k],
                rules=PerfectionRules(
                    orbs_deg=tuple(o.orb_deg[7 * k + n] for n in range(7)),
                    horizon_days=None if math.isnan(horizon_rule) else horizon_rule,
                    within_sign=m.within_sign_rule[k] == 1,
                ),
            )

        return [read(k) for k in range(charts)]

    @cached_property
    def _lots(self) -> list[Lots]:
        """Every chart's lots, decoded once; empty when none were asked for.
        `lots` holds a row a chart and `lot_places` the catalogue's lots for
        each chart, in its order."""
        c = self.decoded.lots
        p = self.decoded.lot_places
        charts = len(self.decoded.cast.instant)
        if c.length == 0:
            return []
        per = len(Lot)
        if c.length != charts or p.length != per * charts:
            raise TeistroError(
                Status.INTERNAL,
                f"lots has {c.length} rows and lot_places {p.length} for {charts} charts;"
                f" they are one and {per} a chart",
            )

        def placed(row: int) -> PlacedLot:
            return PlacedLot(
                lot=Lot(p.lot[row]),
                place=LotPlace(
                    longitude_deg=p.longitude_deg[row],
                    sign=Rashi(p.sign[row]),
                    lord=Graha(p.lord[row]),
                    house=p.house[row],
                ),
            )

        return [
            Lots(
                sect=Sect(c.sect[chart]),
                request=LotRules(sect_rule=SectRule(c.sect_rule[chart]), fortune=FortuneRule(c.fortune[chart])),
                fortune_reversed=c.fortune_reversed[chart] == 1,
                lots=tuple(placed(row) for row in range(per * chart, per * chart + per)),
            )
            for chart in range(charts)
        ]

    @cached_property
    def _fortitudes(self) -> list[Fortitudes]:
        """Every chart's accidental fortitudes, decoded once; empty when none
        were asked for. `fortitudes` holds a row a chart, `fortitude_houses`
        twelve a chart, `fortitude_planets` seven in the Chaldean order, and
        `fortitude_accidents` each planet's lines, ragged by its
        `accident_count`. The essential half is the batch's dignities."""
        c = self.decoded.fortitudes
        h = self.decoded.fortitude_houses
        p = self.decoded.fortitude_planets
        a = self.decoded.fortitude_accidents
        charts = len(self.decoded.cast.instant)
        if c.length == 0:
            return []
        if c.length != charts or h.length != 12 * charts or p.length != 7 * charts:
            raise TeistroError(
                Status.INTERNAL,
                f"fortitudes has {c.length} rows, fortitude_houses {h.length} and fortitude_planets {p.length}"
                f" for {charts} charts; they are one, twelve and seven a chart",
            )
        if sum(p.accident_count) != a.length:
            raise TeistroError(
                Status.INTERNAL,
                f"fortitude_accidents has {a.length} rows and the planets count {sum(p.accident_count)}",
            )
        starts = [0, *itertools.accumulate(p.accident_count)]
        essential = self._dignities

        def rows(count: int, chart: int) -> range:
            return range(count * chart, count * chart + count)

        def planet(chart: int, k: int) -> PlanetAccidents:
            row = 7 * chart + k
            own = essential[chart].planets[k]
            return PlanetAccidents(
                planet=Graha(p.planet[row]),
                house=p.house[row],
                accidents=tuple(
                    AccidentLine(accident=Accident(a.accident[at]), points=a.points[at])
                    for at in range(starts[row], starts[row + 1])
                ),
                fortitude=p.fortitude[row],
                debility=p.debility[row],
                net=own.score + own.reception + p.fortitude[row] - p.debility[row],
            )

        def almutens(chart: int, planets: Tuple[PlanetAccidents, ...]) -> Almutens:
            seven = [at.planet for at in planets]
            return Almutens(
                rules=AlmutenRules(
                    place=PlaceReading(c.almuten_place[chart]),
                    fortune=FortuneRule(c.almuten_fortune[chart]),
                ),
                fortune_deg=c.fortune[chart],
                figure=Almuten._of(seven, [at.net for at in planets]),
                places=Almuten._of(seven, [p.places[row] for row in rows(7, chart)]),
                houses=tuple(
                    Almuten._of(seven, [getattr(h, f"almuten_{name}")[row] for name in _CHALDEAN_NAMES])
                    for row in rows(12, chart)
                ),
            )

        def one(chart: int) -> Fortitudes:
            planets = tuple(planet(chart, k) for k in range(7))
            return Fortitudes(
                dignities=essential[chart],
                sky=AccidentalSky(
                    houses=HouseSystem(c.houses[chart]),
                    cusps_deg=tuple(h.cusp[row] for row in rows(12, chart)),
                    ascendant_deg=c.ascendant[chart],
                    midheaven_deg=c.midheaven[chart],
                    speeds_deg_per_day=tuple(p.speed[row] for row in rows(7, chart)),
                    north_node_deg=c.north_node[chart],
                    regulus_deg=c.regulus[chart],
                    spica_deg=c.spica[chart],
                    algol_deg=c.algol[chart],
                ),
                rules=AccidentalRules(
                    combustion_deg=c.combustion_orb[chart],
                    combustion_in_sign=c.combustion_in_sign[chart] == 1,
                    beams_deg=c.beams_orb[chart],
                    cazimi_deg=c.cazimi_orb[chart],
                    cusp_orb_deg=c.cusp_orb[chart],
                    star_orb_deg=c.star_orb[chart],
                    partile=Partile(c.partile[chart]),
                    partile_orb_deg=c.partile_orb[chart],
                    siege=Siege(c.siege[chart]),
                    siege_span_deg=c.siege_span[chart],
                    mean_motion_deg=tuple(p.mean_motion[row] for row in rows(7, chart)),
                ),
                scores=AccidentalScores(
                    houses=tuple(h.score[row] for row in rows(12, chart)),
                    **{line: getattr(c, f"score_{line}")[chart] for line in _ACCIDENTAL_LINES},
                ),
                planets=planets,
                almutens=almutens(chart, planets),
            )

        return [one(chart) for chart in range(charts)]

    @cached_property
    def _dignities(self) -> list[Dignities]:
        """Every chart's essential dignities, decoded once; empty when none
        were asked for. `dignities` holds a row a chart, `dignity_planets`
        seven a chart, in the Chaldean order, and `dignity_receptions` each
        chart's receptions, ragged by `dignities.reception_count`."""
        c = self.decoded.dignities
        p = self.decoded.dignity_planets
        r = self.decoded.dignity_receptions
        charts = len(self.decoded.cast.instant)
        if c.length == 0:
            return []
        if c.length != charts or p.length != 7 * charts:
            raise TeistroError(
                Status.INTERNAL,
                f"dignities has {c.length} rows and dignity_planets {p.length} for {charts} charts;"
                " they are one and seven a chart",
            )

        if sum(c.reception_count) != r.length:
            raise TeistroError(
                Status.INTERNAL,
                f"dignity_receptions has {r.length} rows and the charts count {sum(c.reception_count)}",
            )

        def flags(columns: Any, prefix: str, row: int) -> EssentialDignity:
            held = {flag: getattr(columns, prefix + flag)[row] == 1 for flag in _DIGNITY_FLAGS}
            return EssentialDignity(**held)

        def planet(row: int) -> PlanetDignity:
            dignity = flags(p, "", row)
            return PlanetDignity(
                planet=Graha(p.planet[row]),
                longitude_deg=p.longitude[row],
                dignity=dignity,
                peregrine=not any(getattr(dignity, kind) for kind in _DIGNITY_KINDS),
                score=p.score[row],
                reception=p.reception[row],
            )

        def reception(row: int) -> Reception:
            return Reception(
                planets=(Graha(r.first[row]), Graha(r.second[row])),
                first_in=flags(r, "first_in_", row),
                second_in=flags(r, "second_in_", row),
            )

        starts = [0, *itertools.accumulate(c.reception_count)]
        disposed = self._dispositions(charts)

        return [
            Dignities(
                sect=Sect(c.sect[chart]),
                sect_rule=SectRule(c.sect_rule[chart]),
                rules=AppliedDignityRules(terms=Terms(c.terms[chart]), triplicities=Triplicities(c.triplicities[chart])),
                scores=DignityScores(
                    house=c.score_house[chart],
                    exaltation=c.score_exaltation[chart],
                    triplicity=c.score_triplicity[chart],
                    term=c.score_term[chart],
                    face=c.score_face[chart],
                    detriment=c.score_detriment[chart],
                    fall=c.score_fall[chart],
                    peregrine=c.score_peregrine[chart],
                ),
                planets=tuple(planet(row) for row in range(7 * chart, 7 * chart + 7)),
                receptions=tuple(reception(row) for row in range(starts[chart], starts[chart + 1])),
                dispositions=disposed[chart],
            )
            for chart in range(charts)
        ]

    def _dispositions(self, charts: int) -> list[Dispositions]:
        """Every chart's dispositors: `dispositions` a row a chart and
        `dispositor_chains` seven, their steps, ends and end members each
        ragged by the count before it."""
        c = self.decoded.dispositions
        chains = self.decoded.dispositor_chains
        steps = self.decoded.dispositor_steps.graha
        ends = self.decoded.dispositor_ends
        members = self.decoded.dispositor_end_members.graha
        if c.length != charts or chains.length != 7 * charts:
            raise TeistroError(
                Status.INTERNAL,
                f"dispositions has {c.length} rows and dispositor_chains {chains.length} for {charts} charts;"
                " they are one and seven a chart",
            )
        step_at = [0, *itertools.accumulate(chains.step_count)]
        end_at = [0, *itertools.accumulate(c.end_count)]
        member_at = [0, *itertools.accumulate(ends.member_count)]
        if step_at[-1] != len(steps) or end_at[-1] != len(ends.kind) or member_at[-1] != len(members):
            raise TeistroError(Status.INTERNAL, "the dispositor sections hold rows their counts do not reach")

        def end(row: int) -> DispositorEnd:
            return DispositorEnd(
                kind=ChainEnd(ends.kind[row]),
                planets=tuple(Graha(members[k]) for k in range(member_at[row], member_at[row + 1])),
            )

        def one(chart: int) -> Dispositions:
            own = tuple(end(row) for row in range(end_at[chart], end_at[chart + 1]))
            return Dispositions(
                chains=tuple(
                    DispositorChain(
                        planet=Graha(chains.planet[row]),
                        dispositors=tuple(Graha(steps[k]) for k in range(step_at[row], step_at[row + 1])),
                        end=own[chains.end[row]],
                    )
                    for row in range(7 * chart, 7 * chart + 7)
                ),
                ends=own,
                final_dispositor=Graha(c.final_dispositor[chart]) if c.final_present[chart] == 1 else None,
            )

        return [one(chart) for chart in range(charts)]

    @cached_property
    def _sade_satis(self) -> list[SadeSatiReport]:
        """Every chart's Sade Sati report, decoded once; empty when none was
        asked for. `sade_sati` holds a row a chart and `sade_sati_visits`
        each chart's visits, ragged by `cast.sade_sati_visit_count` and
        numbered by `period`: its Sade Satis first (houses 12, 1 and 2), then
        its smaller spells."""
        c = self.decoded.sade_sati
        v = self.decoded.sade_sati_visits
        counts = self.decoded.cast.sade_sati_visit_count
        if c.length == 0:
            return []
        if c.length != len(counts) or sum(counts) != v.length:
            raise TeistroError(
                Status.INTERNAL,
                f"sade_sati has {c.length} rows and sade_sati_visits {v.length} over {len(counts)} charts"
                f" whose counts sum to {sum(counts)}; it is a row a chart and every chart's visits",
            )

        def report(chart: int, start: int) -> SadeSatiReport:
            # A period's rows are adjacent and share `period`; a spell's are
            # the run of one house inside it.
            periods: List[List[Tuple[int, List[SadeSatiVisit]]]] = []
            for row in range(start, start + counts[chart]):
                if v.period[row] == len(periods):
                    periods.append([])
                spells = periods[v.period[row]]
                if not spells or spells[-1][0] != v.house[row]:
                    spells.append((v.house[row], []))
                spells[-1][1].append(SadeSatiVisit(from_=_number_or_none(v.from_[row]), to=_number_or_none(v.to[row])))

            def spell(house: int, visits: List[SadeSatiVisit]) -> SadeSatiSpell:
                return SadeSatiSpell(house=house, visits=tuple(visits))

            # The Sade Sati's houses are 12, 1 and 2; a smaller spell is 3 to 11.
            def is_sade_sati(spells: List[Tuple[int, List[SadeSatiVisit]]]) -> bool:
                return spells[0][0] == 12 or spells[0][0] <= 2

            return SadeSatiReport(
                reference=GocharReference(from_=GocharFrom(c.counted_from[chart]), sign=Rashi(c.reference[chart])),
                reckoning=Reckoning(c.reckoning[chart]),
                sade_sati=tuple(
                    SadeSati(phases=tuple(spell(*one) for one in spells)) for spells in periods if is_sade_sati(spells)
                ),
                spells=tuple(spell(*spells[0]) for spells in periods if not is_sade_sati(spells)),
            )

        starts = [0]
        for count in counts:
            starts.append(starts[-1] + count)
        return [report(chart, starts[chart]) for chart in range(c.length)]

    @cached_property
    def _gochars(self) -> list[Tuple[GocharReading, ...]]:
        """Every chart's transits, decoded once; empty when none were asked
        for. Fixed rather than ragged: the request settles how many instants
        every chart gets, so each chart holds the section's rows over the
        chart count."""
        c = self.decoded.gochar
        g = self.decoded.gochar_grahas
        a = self.decoded.gochar_ashtakavarga
        charts = self.decoded.chart_count
        per_chart, left = divmod(c.length, charts) if charts else (0, 0)
        if left or g.length != c.length * 9:
            raise TeistroError(
                Status.INTERNAL,
                f"gochar has {c.length} rows and {g.length} grahas over {charts} charts;"
                " it is every chart at every instant, nine grahas each",
            )
        judged = a.length > 0
        if judged and a.length != c.length * 7:
            raise TeistroError(
                Status.INTERNAL,
                f"gochar_ashtakavarga has {a.length} rows under {c.length} transits;"
                " it is seven under every one or none",
            )

        def by_bindus(row: int) -> Tuple[AshtakavargaTransit, ...]:
            return tuple(
                AshtakavargaTransit(
                    graha=Graha(a.graha[at]),
                    bindus=a.bindus[at],
                    good=a.good[at] == 1,
                    kakshya=Kakshya(index=a.kakshya[at], lord=KakshyaLord(a.kakshya_lord[at])),
                    kakshya_bindu=a.kakshya_bindu[at] == 1,
                    sarva=a.sarva[at],
                    sarva_standing=SarvaStanding(a.sarva_standing[at]),
                )
                for at in range(row * 7, row * 7 + 7)
            )

        def graha(at: int) -> GrahaGochar:
            return GrahaGochar(
                graha=Graha(g.graha[at]),
                transit=Transit(sign=Rashi(g.sign[at]), degrees=g.degrees[at]),
                house=g.house[at],
                good_house=g.good_house[at] == 1,
                vedha_house=g.vedha_house[at] or None,
                obstructed_by=tuple(_members(g.obstructed_by[at], _NINE)),
                verdict=GocharVerdict(g.verdict[at]),
                fruition=Fruition(g.fruition[at]),
                fruitful_now=g.fruitful_now[at] == 1,
            )

        def reading(row: int) -> GocharReading:
            return GocharReading(
                instant=c.instant[row],
                reference=GocharReference(from_=GocharFrom(c.counted_from[row]), sign=Rashi(c.reference[row])),
                rules=GocharRules(
                    node_vedha=NodeVedha(c.node_vedha[row]),
                    node_obstruction=NodeObstruction(c.node_obstruction[row]),
                    ashtakavarga_good_from=AshtakavargaGoodFrom(c.ashtakavarga_good_from[row]),
                ),
                grahas=tuple(graha(row * 9 + k) for k in range(9)),
                ashtakavarga=by_bindus(row) if judged else None,
            )

        return [
            tuple(reading(chart * per_chart + k) for k in range(per_chart)) for chart in range(charts)
        ]

    @cached_property
    def _vaiseshikamsas(self) -> list[VaiseshikamsaReading]:
        """Every chart's Vaiseshikamsa, decoded once; empty when none was asked for."""
        c = self.decoded.vaiseshikamsa

        def standing(good: memoryview, names: memoryview, row: int) -> VaiseshikamsaStanding:
            count = good[row]
            return VaiseshikamsaStanding(
                good_vargas=count, name=Vaiseshikamsa(names[row]) if count >= 2 else None
            )

        return [
            VaiseshikamsaReading(
                grahas=tuple(
                    GrahaVaiseshikamsa(
                        graha=Graha(c.graha[row]),
                        shadvarga=standing(c.shadvarga_good, c.shadvarga_name, row),
                        saptavarga=standing(c.saptavarga_good, c.saptavarga_name, row),
                        dashavarga=standing(c.dashavarga_good, c.dashavarga_name, row),
                        shodashavarga=standing(c.shodashavarga_good, c.shodashavarga_name, row),
                        impaired=c.impaired[row] == 1,
                    )
                    for row in range(chart * 7, chart * 7 + 7)
                )
            )
            for chart in range(c.length // 7)
        ]

    @cached_property
    def _vimshopakas(self) -> list[Vimshopaka]:
        """Every chart's Vimshopaka, decoded once; empty when none was asked for."""
        rows = self.decoded.vimshopaka
        return [
            Vimshopaka(
                scoring=VimshopakaScoring(rows.scoring[chart * 7]),
                grahas=tuple(
                    GrahaVimshopaka(
                        graha=Graha(rows.graha[row]),
                        shadvarga=rows.shadvarga[row],
                        saptavarga=rows.saptavarga[row],
                        dashavarga=rows.dashavarga[row],
                        shodashavarga=rows.shodashavarga[row],
                    )
                    for row in range(chart * 7, chart * 7 + 7)
                ),
            )
            for chart in range(rows.length // 7)
        ]

    @cached_property
    def _dashas(self) -> list[list[Dasha]]:
        """Every chart's dashas, decoded once however many charts read them.

        The periods are **ragged** by each dasha's `period_count`, so a
        chart's begin where the one before it ends.
        """
        decoded = self.decoded
        per = decoded.dasha_count
        if per == 0:
            return []
        out: list[list[Dasha]] = []
        start = 0
        for chart in range(decoded.dashas.length // per):
            row_dashas: list[Dasha] = []
            for j in range(per):
                row = chart * per + j
                count = decoded.dashas.period_count[row]
                row_dashas.append(_dasha(decoded, row, start, count, self.dasha_names))
                start += count
            out.append(row_dashas)
        return out

    def at(self, index: int) -> Chart:
        """One chart of the batch, by index."""
        if not 0 <= index < len(self):
            raise IndexError(f"chart {index} is outside a batch of {len(self)}")
        return Chart(self, index)

    def __getitem__(self, index: int) -> Chart:
        """The same as `at`, so a batch indexes as well as iterates."""
        return self.at(index)

    def __iter__(self) -> Iterator[Chart]:
        """Every chart, in the order the instants were asked for."""
        return (Chart(self, index) for index in range(len(self)))

    @property
    def kind(self) -> ChartKind:
        """What kind of chart these are."""
        return ChartKind(self.decoded.kind)

    @property
    def place(self) -> Observer:
        """The place they were all founded at."""
        return Observer(
            latitude_deg=Latitude(self.decoded.latitude_deg),
            longitude_deg=Longitude(self.decoded.longitude_deg),
            altitude_m=Altitude(self.decoded.altitude_m),
        )

    @property
    def model(self) -> str:
        """The solar model that reckoned the days, as it describes itself."""
        return self.decoded.model

    @property
    def steps_applied(self) -> list[str]:
        """The completion steps the SDK applied, in order, each
        `name:IMPLEMENTATION`."""
        result: list[str] = json.loads(self.decoded.steps)
        return result

    @cached_property
    def provenance(self) -> Provenance:
        """What computed these, and under what; its `content_hash` is the
        whole batch's."""
        return decode_provenance(json.loads(self.decoded.provenance_json))

    @property
    def provenance_json(self) -> str:
        """The provenance envelope as the canonical JSON the library
        stamped: the bytes to store beside the result, byte-identical in
        every binding."""
        return self.decoded.provenance_json

def _dasha(decoded: Charts, row: int, start: int, count: int, names: Mapping[int, str]) -> Dasha:
    """One dasha row and its periods, in this layer's shape.

    A period's path is its index below the nearest earlier period one level
    up, so it is rebuilt by truncating the path to the level before it.
    """
    rows = decoded.dashas
    cells = decoded.dasha_periods
    seeded = rows.seeded[row] != 0
    signed = rows.signed[row] != 0
    periods = _periods(cells, start, count, lambda _: signed)
    span_from = rows.moon_span_from[row]
    return Dasha(
        system=_dasha_system(rows.system[row], names),
        seed=Nakshatra(rows.seed[row]) if seeded else None,
        first_lord=Graha(rows.first_lord[row]),
        overflow=rows.overflow[row] != 0,
        balance=DashaBalance(
            method=Balance(rows.balance[row]),
            remaining=rows.remaining[row],
            days=rows.balance_days[row],
            written=WrittenBalance(
                years=rows.balance_years[row],
                months=rows.balance_months[row],
                days=rows.balance_day_count[row],
                hours=rows.balance_hours[row],
                minutes=rows.balance_minutes[row],
            ),
        )
        if seeded
        else None,
        moon_span=None if math.isnan(span_from) else Interval(from_jd=span_from, to_jd=rows.moon_span_to[row]),
        depth=rows.depth[row],
        periods=periods,
    )


@dataclass(frozen=True)
class Interval:
    """A span of time, as every almanac row carries one."""

    from_jd: float
    """When it begins, as a Julian day (UTC)."""

    to_jd: float
    """When it ends."""


@dataclass(frozen=True)
class Span(Generic[T]):
    """One member of a limb, with its own bounds and the clipped ones."""

    member: T
    """Which member ran."""

    whole: Interval
    """When the member itself began and ended, inside the day or not."""

    inside: Interval
    """The part inside the day: what an almanac row prints."""

    sunrises: Sunrises
    """Which of the day's two sunrises the member was running at:
    `Sunrises.BOTH` when it names two days (vriddhi), `Sunrises.NEITHER`
    when it names none (kshaya).

    >>> kshaya = [s.member for s in day.tithi if s.sunrises is Sunrises.NEITHER]  # doctest: +SKIP
    """

    ends: GhatiPala
    """When the member ended, in ghati-pala from the day's sunrise under
    `day.ghati_reckoning`; a member outlasting the day reads as the day's
    whole count."""

    margin_minutes: float
    """How close the member's end came to deciding which day it names: the
    minutes from the nearer of the day's two sunrises (its own and the
    next) to `whole.to_jd`, positive when it ends after that sunrise and
    negative before it (SR-95).

    >>> close = [s.member for s in day.tithi if abs(s.margin_minutes) <= 2]  # doctest: +SKIP
    """


@dataclass(frozen=True)
class GhatiPala:
    """A count from sunrise in ghatis of sixty palas of sixty vipalas."""

    ghati: int
    """Ghatis, 0 to 59 (60 when a civil day outlasts twenty-four hours)."""

    pala: int
    """Palas, 0 to 59."""

    vipala: int
    """Vipalas, 0 to 59."""


@dataclass(frozen=True)
class NewMoonMargin:
    """The Sun at one of a lunar month's two new moons, against the nearest
    sign boundary."""

    new_moon: float
    """The new moon, as a Julian day (UTC)."""

    degrees: float
    """The Sun's sidereal longitude less the nearest sign boundary, degrees,
    -15 to 15: positive when the Sun had passed it, negative when short of
    it."""

    minutes: float
    """The new moon less the nearest sankranti, minutes, with the same
    sign."""


@dataclass(frozen=True)
class MonthMargin:
    """How near a lunar month came to another kind: the Sun against the
    nearest sign boundary at each of its two new moons."""

    opening: NewMoonMargin
    """At the new moon that opened the month."""

    closing: NewMoonMargin
    """At the new moon that closes it."""

    marginal: bool
    """Whether either new moon fell nearer a sankranti than
    `calendars.marginal_month_minutes`."""


@dataclass(frozen=True)
class Month:
    """The lunar month a day falls in, under both conventions."""

    month: Masa
    """The month under the profile's own convention."""

    amanta: Masa
    """The amanta month: new moon to new moon."""

    purnimanta: Masa
    """The purnimanta month: full moon to full moon."""

    paksha: Paksha
    """Which fortnight the day opens in."""

    convention: LunarMonth
    """Which convention `month` leads with."""

    kind: MonthKind
    """Whether the month is ordinary, intercalary or omitted.

    The name above needs no case for the intercalary one — an adhika
    month and the nija month after it take the same name — so this is the
    mark beside the name.
    """

    margin: MonthMargin
    """How near the month came to another kind (SR-92)."""


@dataclass(frozen=True)
class KaalaPeriod:
    """One inauspicious eighth of the daylight."""

    kaala: Kaala
    """Which one."""

    at: Interval
    """When it runs."""


@dataclass(frozen=True)
class TimesUncertainty:
    """A day's times' ± band from Delta T (SR-104): the Delta T the day
    was reckoned under and the one-sigma band, in seconds, each kind of
    time takes on from its uncertainty."""

    delta_t_seconds: float
    """Delta T, TT less UT1, at the middle of the day's window, seconds."""

    band: DeltaTBand
    """Where its uncertainty comes from."""

    limbs_seconds: Optional[float]
    """A limb's end, a sankranti or a lunation: Delta T's whole band;
    `None` when Delta T states none."""

    sunrise_seconds: Optional[float]
    """The sunrise and sunset and every period divided from them: a 365th
    of it."""

    moonrise_seconds: Optional[float]
    """The moonrise and moonset: a 26th of it."""


@dataclass(frozen=True)
class GowriPeriod:
    """One Gowri of the Gowri panchangam, of the daylight or of the night."""

    gowri: Gowri
    """Which Gowri, which carries its lord and whether it is auspicious."""

    at: Interval
    """When it runs."""

    daytime: bool
    """Whether it is one of the eight of the daylight."""


@dataclass(frozen=True)
class VelaPeriod:
    """One of a day's vara vela, kaala vela and kaala ratri (#533)."""

    vela: Vela
    """Which stretch."""

    at: Interval
    """When it runs: an eighth of the daylight or of the night."""

    daytime: bool
    """Whether it is an eighth of the daylight."""


@dataclass(frozen=True)
class ChoghadiyaPeriod:
    """One choghadiya, of the daylight or of the night."""

    choghadiya: Choghadiya
    """Which choghadiya."""

    lord: Graha
    """The graha that rules it."""

    at: Interval
    """When it runs."""

    daytime: bool
    """Whether it is one of the eight of the daylight."""


@dataclass(frozen=True)
class Hora:
    """One hora, from sunrise."""

    number: int
    """Its number, 1 to 24."""

    lord: Graha
    """The graha that rules it."""

    start: float
    """When it begins, as a Julian day (UTC)."""

    end: float
    """When it ends."""


@dataclass(frozen=True)
class Muhurta:
    """One of the thirty muhurtas."""

    at: Interval
    """When it runs."""

    daylight: bool
    """Whether it is one of the fifteen of the daylight."""

    durmuhurta: bool
    """Whether the day's vara censures it under `panchanga.durmuhurta`
    (crux C398)."""


@dataclass(frozen=True)
class MoonEvent:
    """A moonrise or a moonset."""

    rise: bool
    """True for a rise, false for a set."""

    instant: float
    """When, as a Julian day (UTC)."""


@dataclass(frozen=True)
class HeldYoga:
    """A muhurta yoga that held, and what made it hold."""

    yoga: MuhurtaYoga
    """Which yoga."""

    at: Interval
    """While it held, clipped to the day."""

    vara: Vara
    """The vara that makes it; every cause has one."""

    tithi: Optional[Tithi]
    """The tithi that makes it, or `None` when the cause has none."""

    nakshatra: Nakshatra
    """The nakshatra that makes it."""


@dataclass(frozen=True)
class Abhijit:
    """Abhijit, with whether it is effective."""

    at: Interval
    """When it runs."""

    effective: bool
    """True on every day but a Wednesday."""


class AlmanacDay:
    """One day of an almanac: a view over its batch, not a copy."""

    def __init__(self, batch: "Almanac", index: int) -> None:
        self.batch = batch
        """The batch this day belongs to."""
        self.index = index
        """Where in that batch it sits."""

    @property
    def provenance(self) -> Provenance:
        """What computed this day, and under what: the batch's provenance
        stamped with this day's own `content_hash`."""
        return _member_provenance(
            self.batch.provenance, self.batch.decoded.content_hashes, self.index
        )

    @property
    def day(self) -> LocalDay:
        """The day itself: its date, weekday and sunrises."""
        return _local_day(self.batch.decoded.day, self.index)

    @property
    def window(self) -> Interval:
        """What the spans are clipped to."""
        days = self.batch.decoded.days
        return Interval(days.window_from[self.index], days.window_to[self.index])

    @property
    def month(self) -> Month:
        """The lunar month, under both conventions."""
        days = self.batch.decoded.days
        return Month(
            month=Masa(days.month[self.index]),
            amanta=Masa(days.amanta[self.index]),
            purnimanta=Masa(days.purnimanta[self.index]),
            paksha=Paksha(days.paksha[self.index]),
            convention=LunarMonth(self.batch.decoded.lunar_month),
            kind=MonthKind(days.month_kind[self.index]),
            margin=MonthMargin(
                opening=NewMoonMargin(
                    days.opening_new_moon[self.index],
                    days.opening_margin_deg[self.index],
                    days.opening_margin_minutes[self.index],
                ),
                closing=NewMoonMargin(
                    days.closing_new_moon[self.index],
                    days.closing_margin_deg[self.index],
                    days.closing_margin_minutes[self.index],
                ),
                marginal=days.month_marginal[self.index] != 0,
            ),
        )

    @property
    def ayana(self) -> Ayana:
        """Which half of the year the day falls in."""
        return Ayana(self.batch.decoded.days.ayana[self.index])

    @property
    def ritu(self) -> Ritu:
        """Which season the day falls in, under `panchanga.ritu`: by default
        the season of the sidereal solar month the day belongs to, its first
        day placed by `panchanga.solar_month_start`
        (`03-design/ritu-measured.md`)."""
        return Ritu(self.batch.decoded.days.ritu[self.index])

    @property
    def utc_offset_seconds(self) -> int:
        """The clock the day was read on, in seconds east of UTC: a zone's
        offset at the day's opening, which moves across a clock change, or
        the offset the caller stated."""
        return self.batch.decoded.days.utc_offset_seconds[self.index]

    @property
    def disha_shool(self) -> Direction:
        """The direction not to travel in, which is the vara's."""
        return Direction(self.batch.decoded.days.disha_shool[self.index])

    @property
    def sankranti(self) -> Optional[float]:
        """When the Sun entered a new sign inside the day, or `None`."""
        days = self.batch.decoded.days
        if not days.has_sankranti[self.index]:
            return None
        return days.sankranti[self.index]

    @property
    def abhijit(self) -> Optional[Abhijit]:
        """Abhijit; `None` on a day with no daylight."""
        days = self.batch.decoded.days
        if not days.has_abhijit[self.index]:
            return None
        return Abhijit(
            at=Interval(days.abhijit_from[self.index], days.abhijit_to[self.index]),
            effective=bool(days.abhijit_effective[self.index]),
        )

    @property
    def brahma(self) -> Optional[Interval]:
        """Brahma muhurta; `None` when the night before is not known."""
        days = self.batch.decoded.days
        if not days.has_brahma[self.index]:
            return None
        return Interval(days.brahma_from[self.index], days.brahma_to[self.index])

    @property
    def tithi(self) -> list[Span[Tithi]]:
        """The tithis that touch the day."""
        return self._spans("tithi", self.batch.decoded.tithi, Tithi)

    @property
    def nakshatra(self) -> list[Span[Nakshatra]]:
        """The nakshatras the Moon was in."""
        return self._spans("nakshatra", self.batch.decoded.nakshatra, Nakshatra)

    @property
    def yoga(self) -> list[Span[Yoga]]:
        """The nitya yogas."""
        return self._spans("yoga", self.batch.decoded.yoga, Yoga)

    @property
    def karana(self) -> list[Span[Karana]]:
        """The karanas: half-tithis, so three or four on an ordinary day."""
        return self._spans("karana", self.batch.decoded.karana, Karana)

    @property
    def panchaka(self) -> list[Span[Panchaka]]:
        """Panchaka, while the Moon is in the last five nakshatras."""
        return self._spans("panchaka", self.batch.decoded.panchaka, Panchaka)

    @property
    def varjyam(self) -> list[Span[Nakshatra]]:
        """The varjyam: each nakshatra's four ghatis of poison, placed by `panchanga.varjyam` (crux C165).

        A span's ``whole`` is the window itself and ``inside`` the part of it
        in the day; empty under ``NONE``.
        """
        return self._spans("varjyam", self.batch.decoded.varjyam, Nakshatra)

    @property
    def amrit_kalam(self) -> list[Span[Nakshatra]]:
        """The amrita kalam: each nakshatra's four auspicious ghatis, placed by `panchanga.amrit_kalam` (crux C677).

        A span's ``whole`` is the window itself and ``inside`` the part of it
        in the day; empty under ``NONE``.
        """
        return self._spans("amrit_kalam", self.batch.decoded.amrit_kalam, Nakshatra)

    @property
    def lagnas(self) -> list[Span[Rashi]]:
        """The lagna table, when `lagnas=True` asked for it: each sign rising from sunrise to the next sunrise, from the ascendant `panchanga.lagna_table` names (crux C680).

        A span's ``whole`` is the sign's rising, which for the first and
        the last can begin before sunrise or end after the next, and
        ``inside`` the part of it in the day (C681); empty when not asked
        for.
        """
        return self._spans("lagnas", self.batch.decoded.lagnas, Rashi)

    @property
    def nakshatra_shool(self) -> list[Span[Direction]]:
        """The nakshatra shool: while the Moon is in one of the four
        nakshatras that block a direction, that direction (Muhurta
        Chintamani, Yatra Prakarana v. 10, crux C402).

        Empty on a day the Moon crosses none of them. The vara's own
        direction is ``disha_shool``.
        """
        return self._spans("nakshatra_shool", self.batch.decoded.nakshatra_shool, Direction)

    @property
    def chandra_vasa(self) -> list[Span[Direction]]:
        """The chandra vasa: the direction the Moon dwells in, by the sign
        she stands in (crux C403)."""
        return self._spans("chandra_vasa", self.batch.decoded.chandra_vasa, Direction)

    @property
    def chandrashtama(self) -> list[Span[Rashi]]:
        """Whose chandrashtama the day holds (Kalaprakasika, crux C404).

        Each member is a **natal** Moon sign, and its intervals the Moon's
        own run through the eighth sign from it.
        """
        return self._spans("chandrashtama", self.batch.decoded.chandrashtama, Rashi)

    @property
    def agni_vasa(self) -> list[Span[AgniVasa]]:
        """Where fire dwells for a kamya homa, one span for each tithi the
        day held, read with the day's vara (Muhurta Chintamani,
        Nakshatra-prakarana v. 36, crux C748).

        ``AgniVasa.PRITHVI``, the earth, is the favourable one; the sky
        and below the earth are not.
        """
        return self._spans("agni_vasa", self.batch.decoded.agni_vasa, AgniVasa)

    @property
    def ashubha_yogas(self) -> list[Span[AshubhaYoga]]:
        """The inauspicious yogas the day's tithis and nakshatras make with
        its vara (Muhurta Chintamani, Shubhashubha-prakarana vv. 8-9, crux
        C760).

        Dagdha, visha and hutashana come of the tithi, yamaghanta of the
        nakshatra, each span the limb's own.
        """
        return self._spans(
            "ashubha_yogas", self.batch.decoded.ashubha_yogas, AshubhaYoga
        )

    @property
    def bhadra_vasa(self) -> list[Span[BhadraVasa]]:
        """Where Bhadra dwells while the vishti karana holds, by the sign the
        Moon stands in (Muhurta Chintamani, Shubhashubha-prakarana v.
        45, crux C820); only `MARTYA`, the earth, is harmful, and a
        sign change in Bhadra splits it.
        """
        return self._spans("bhadra_vasa", self.batch.decoded.bhadra_vasa, BhadraVasa)

    @property
    def shiva_vasa(self) -> list[Span[ShivaVasa]]:
        """Where Shiva dwells, one span for each tithi the day held: a printed
        convention with no text behind it, chosen by
        `panchanga.shiva_vasa` and named in the provenance's
        `applied_conventions` (crux C750).
        """
        return self._spans("shiva_vasa", self.batch.decoded.shiva_vasa, ShivaVasa)

    @property
    def named_panchaka(self) -> list[Span[Panchaka]]:
        """The panchaka the day holds, named by the vara it began on (Sunday
        Roga, Monday Raja, Tuesday Agni, Friday Chora, Saturday
        Mrityu): a printed convention, chosen by
        `panchanga.panchaka_name` and named in the provenance's
        `applied_conventions` (crux C821). At most one; `whole` runs
        from the panchaka's first instant to the Moon's leaving
        Revati.
        """
        return self._spans("named_panchaka", self.batch.decoded.named_panchaka, Panchaka)

    @property
    def rahu_vasa(self) -> list[Span[Direction]]:
        """Rahu's direction over the daylight, an eighth of sunrise to
        sunset each from the east (Jyotirnibandha p. 337, crux C749).

        None after sunset, and none on a day with no daylight.
        """
        return self._spans("rahu_vasa", self.batch.decoded.rahu_vasa, Direction)

    @property
    def punya_kala(self) -> list[Span[Rashi]]:
        """The punya kala of a sankranti, when the day's daylight holds one
        (Dharmasindhu pp. 2-3, crux C752): the sign the Sun entered,
        ``whole`` the ghatis ``panchanga.punya_kala`` gives or the half day
        a night's entry makes meritorious, ``inside`` the window itself.

        Empty on all but some twelve days a year.
        """
        return self._spans("punya_kala", self.batch.decoded.punya_kala, Rashi)

    @property
    def maha_punya_kala(self) -> list[Span[Rashi]]:
        """The maha punya kala inside ``punya_kala``, on the same day
        (Dharmasindhu, the Pausha chapter, crux C2421): the five ghatis of
        the window nearest the sankranti, or the whole window when it is
        shorter; ``whole`` and ``inside`` are both the five ghatis.
        """
        return self._spans("maha_punya_kala", self.batch.decoded.maha_punya_kala, Rashi)

    @property
    def homa_ahuti(self) -> list[Span[Graha]]:
        """The homa ahuti, when `homa_ahuti=True` asked for it: the graha
        whose mouth an oblation falls in, by the Moon's nakshatra counted
        from the Sun's in threes (Muhurta Chintamani, Nakshatra-prakarana
        v. 35, crux C751).

        One span for each stretch the two stars both held; empty when not
        asked for.
        """
        return self._spans("homa_ahuti", self.batch.decoded.homa_ahuti, Graha)

    @property
    def markers(self) -> list[Span[DayMarker]]:
        """The day's markers from the Moon alone, when `markers=True` asked
        for them (`03-design/day-markers.md` §3): `GANDA_MULA` over each
        of the six junction stars, `GANDANTA` over two ghatis each side of
        a junction (Muhurta Chintamani, Vivaha-prakarana v. 41) and
        `VINCHUDO` while the Moon is in Scorpio, in the order they begin.

        Ganda mula's whole star and vinchudo are printed readings (crux
        C1051). Empty when not asked for.
        """
        return self._spans("markers", self.batch.decoded.markers, DayMarker)

    @property
    def moon_signs(self) -> list[Span[Rashi]]:
        """The signs the Moon stood in."""
        return self._spans("moon_signs", self.batch.decoded.moon_signs, Rashi)

    @property
    def sun_signs(self) -> list[Span[Rashi]]:
        """The signs the Sun stood in; two only on a sankranti day."""
        return self._spans("sun_signs", self.batch.decoded.sun_signs, Rashi)

    @property
    def kaalas(self) -> list[KaalaPeriod]:
        """The inauspicious eighths of the daylight."""
        columns = self.batch.decoded.kaalas
        return self._rows(
            "kaalas",
            lambda i: KaalaPeriod(
                kaala=Kaala(columns.kaala[i]),
                at=Interval(columns.from_[i], columns.to[i]),
            ),
        )

    @property
    def choghadiya(self) -> list[ChoghadiyaPeriod]:
        """Eight choghadiya of the daylight and eight of the night."""
        columns = self.batch.decoded.choghadiya
        return self._rows(
            "choghadiya",
            lambda i: ChoghadiyaPeriod(
                choghadiya=Choghadiya(columns.choghadiya[i]),
                lord=Graha(columns.lord[i]),
                at=Interval(columns.from_[i], columns.to[i]),
                daytime=bool(columns.daytime[i]),
            ),
        )

    @property
    def uncertainty(self) -> Optional[TimesUncertainty]:
        """The day's times' ± band from Delta T, when `uncertainty=True`
        asked for it (SR-104, `03-design/time-and-timezone.md` §3.5): a
        limb's end takes on Delta T's whole uncertainty, a sunrise a 365th
        of it and a moonrise a 26th. `None` when not asked for.
        """
        columns = self.batch.decoded.uncertainty

        def band(i: int) -> TimesUncertainty:
            stated = bool(columns.stated[i])
            return TimesUncertainty(
                delta_t_seconds=columns.delta_t_seconds[i],
                band=DeltaTBand(columns.band[i]),
                limbs_seconds=columns.limbs_seconds[i] if stated else None,
                sunrise_seconds=columns.sunrise_seconds[i] if stated else None,
                moonrise_seconds=columns.moonrise_seconds[i] if stated else None,
            )

        rows = self._rows("uncertainty", band)
        return rows[0] if rows else None

    @property
    def gowri(self) -> list[GowriPeriod]:
        """The Gowri panchangam, when `gowri=True` asked for it
        (`03-design/gowri-panchangam.md`): eight Gowri of the daylight and
        eight of the night, each an eighth of its arc, a printed reading
        (crux C1052). Empty when not asked for.
        """
        columns = self.batch.decoded.gowri
        return self._rows(
            "gowri",
            lambda i: GowriPeriod(
                gowri=Gowri(columns.gowri[i]),
                at=Interval(columns.from_[i], columns.to[i]),
                daytime=bool(columns.daytime[i]),
            ),
        )

    @property
    def velas(self) -> list[VelaPeriod]:
        """The vara vela, kaala vela and kaala ratri, when `velas=True`
        asked for them (#533, crux C2448), in the order they run: each an
        eighth of the daylight or of the night, in which nothing auspicious
        is begun. Empty when not asked for.
        """
        columns = self.batch.decoded.velas
        return self._rows(
            "velas",
            lambda i: VelaPeriod(
                vela=Vela(columns.vela[i]),
                at=Interval(columns.from_[i], columns.to[i]),
                daytime=bool(columns.daytime[i]),
            ),
        )

    @property
    def horas(self) -> list[Hora]:
        """The twenty-four horas, from sunrise."""
        columns = self.batch.decoded.horas
        return self._rows(
            "horas",
            lambda i: Hora(
                number=columns.number[i],
                lord=Graha(columns.lord[i]),
                start=columns.start[i],
                end=columns.end[i],
            ),
        )

    @property
    def muhurtas(self) -> list[Muhurta]:
        """The thirty muhurtas: fifteen of the daylight, then of the night."""
        columns = self.batch.decoded.muhurtas
        return self._rows(
            "muhurtas",
            lambda i: Muhurta(
                at=Interval(columns.from_[i], columns.to[i]),
                daylight=bool(columns.daylight[i]),
                durmuhurta=bool(columns.durmuhurta[i]),
            ),
        )

    @property
    def moon_events(self) -> list[MoonEvent]:
        """Every moonrise and moonset inside the day's moon window."""
        columns = self.batch.decoded.moon_events
        return self._rows(
            "moon_events",
            lambda i: MoonEvent(
                rise=columns.kind[i] == 0, instant=columns.instant[i]
            ),
        )

    @property
    def muhurta_yogas(self) -> list[HeldYoga]:
        """The muhurta yogas that held, with what made each hold."""
        columns = self.batch.decoded.muhurta_yogas
        return self._rows(
            "muhurta_yogas",
            lambda i: HeldYoga(
                yoga=MuhurtaYoga(columns.yoga[i]),
                at=Interval(columns.from_[i], columns.to[i]),
                vara=Vara(columns.because_vara[i]),
                # A VARA_NAKSHATRA cause has no tithi, and the blob leaves
                # the column at nought rather than at a tithi that did not
                # make it.
                tithi=None
                if columns.because_kind[i] == 0
                else Tithi(columns.because_tithi[i]),
                nakshatra=Nakshatra(columns.because_nakshatra[i]),
            ),
        )

    def _rows(self, list_name: str, build: Any) -> list[Any]:
        start, end = self.batch.range(list_name, self.index)
        return [build(i) for i in range(start, end)]

    def _spans(self, list_name: str, columns: Any, member: Any) -> list[Any]:
        return self._rows(
            list_name,
            lambda i: Span(
                member=member(columns.member[i]),
                whole=Interval(columns.whole_from[i], columns.whole_to[i]),
                inside=Interval(columns.inside_from[i], columns.inside_to[i]),
                sunrises=Sunrises(columns.sunrises[i]),
                ends=GhatiPala(
                    columns.ends_ghati[i], columns.ends_pala[i], columns.ends_vipala[i]
                ),
                margin_minutes=columns.margin_minutes[i],
            ),
        )


class Almanac:
    """A batch of daily panchangas at one place, read one day at a time.

    Every per-day list is concatenated across the batch, so a day's rows
    are found by adding up every earlier day's count. That sum is done
    **once**, when the batch is built, rather than per access: the
    alternative is quadratic over a year of days, which is the shape an
    almanac is actually asked for.
    """

    def __init__(self, decoded: Panchanga) -> None:
        self.decoded = decoded
        """The blob as its generated decoder read it."""
        counts = decoded.counts
        self._starts: dict[str, list[int]] = {}
        for name in (
            "tithi",
            "nakshatra",
            "yoga",
            "karana",
            "panchaka",
            "moon_signs",
            "sun_signs",
            "kaalas",
            "choghadiya",
            "horas",
            "muhurtas",
            "moon_events",
            "muhurta_yogas",
            "varjyam",
            "nakshatra_shool",
            "chandra_vasa",
            "chandrashtama",
            "amrit_kalam",
            "lagnas",
            "agni_vasa",
            "rahu_vasa",
            "punya_kala",
            "homa_ahuti",
            "ashubha_yogas",
            "bhadra_vasa",
            "shiva_vasa",
            "named_panchaka",
            "markers",
            "gowri",
            "uncertainty",
            "maha_punya_kala",
            "velas",
        ):
            column = getattr(counts, name)
            starts = [0] * (len(column) + 1)
            for i, count in enumerate(column):
                starts[i + 1] = starts[i] + count
            self._starts[name] = starts

    def __len__(self) -> int:
        """How many days the batch holds."""
        return self.decoded.day_count

    def at(self, index: int) -> AlmanacDay:
        """One day of the batch, by index."""
        if not 0 <= index < len(self):
            raise IndexError(f"day {index} is outside a batch of {len(self)}")
        return AlmanacDay(self, index)

    def __getitem__(self, index: int) -> AlmanacDay:
        """The same as `at`, so a batch indexes as well as iterates."""
        return self.at(index)

    def __iter__(self) -> Iterator[AlmanacDay]:
        """Every day, in the order the range runs."""
        return (AlmanacDay(self, index) for index in range(len(self)))

    def range(self, list_name: str, index: int) -> tuple[int, int]:
        """Where day `index`'s rows of a per-day list begin and end."""
        starts = self._starts[list_name]
        return starts[index], starts[index + 1]

    @property
    def place(self) -> Observer:
        """The place they were all founded at."""
        return Observer(
            latitude_deg=Latitude(self.decoded.latitude_deg),
            longitude_deg=Longitude(self.decoded.longitude_deg),
            altitude_m=Altitude(self.decoded.altitude_m),
        )

    @property
    def calendar(self) -> Calendar:
        """The civil calendar the days' dates are read in."""
        return Calendar(self.decoded.calendar)

    @property
    def model(self) -> str:
        """The solar model that reckoned the days, as it describes itself."""
        return self.decoded.model

    @cached_property
    def provenance(self) -> Provenance:
        """What computed these, and under what; its `content_hash` is the
        whole batch's."""
        return decode_provenance(json.loads(self.decoded.provenance_json))

    @cached_property
    def muhurta(self) -> Optional[MuhurtaAnswer]:
        """The muhurta search `muhurta=` asked for over these days, or `None`
        when it asked for none (`03-design/muhurta-at-the-boundary.md`): the
        windows judged clause by clause, the days the season closed, and
        what computed it. Parsed once."""
        text = self.decoded.muhurta
        return _muhurta_answer(text) if text else None

    @cached_property
    def festivals(self) -> Optional[FestivalAnswer]:
        """The days the rules `festivals=` asked for fall on over these days,
        or `None` when it asked for none (`03-design/festival-rules.md` §7):
        each observance with the case between its tithi's two days and the
        guard that decided. Parsed once."""
        text = self.decoded.festivals
        return _festivals_answer(text) if text else None

    @cached_property
    def years(self) -> Optional[LunarYears]:
        """The lunar years these days fall in, or `None` when `years=True`
        was not asked (`03-design/calendar-indian-lunisolar.md` §10): each
        with the samvatsara it carries, its bounds from one Chaitra Shukla
        Pratipada's sunrise to the next, the Jovian years that ran in it
        and the one it expunged. Parsed once."""
        text = self.decoded.years
        return _years_answer(text) if text else None

    @cached_property
    def eclipses(self) -> Optional[Eclipses]:
        """The eclipses whose greatest moment falls in these days, or `None`
        when `eclipses=True` was not asked (`03-design/eclipses.md`): each
        lunar and solar eclipse with its contacts and how the place sees
        it, the stretch above its horizon or `None`. Parsed once."""
        text = self.decoded.eclipses
        return _eclipses_answer(text) if text else None

    @cached_property
    def nepal_sambat(self) -> Optional[NepalSambatDates]:
        """Each day's Nepal Sambat date, or `None` when `nepal_sambat=True`
        was not asked (`03-design/calendar-indian-lunisolar.md` §11): one a
        day in the days' order, with its year, its month counted from
        Kachhala, the month's kind (adhika is Anala) and its half. Parsed
        once."""
        text = self.decoded.nepal_sambat
        return _nepal_sambat_answer(text) if text else None

    @property
    def sky(self) -> Optional[DaySkies]:
        """Each day's sky, or `None` when `sky=True` was not asked
        (`03-design/day-sky.md`)."""
        text = self.decoded.sky
        return _sky_answer(text) if text else None

    @property
    def provenance_json(self) -> str:
        """The provenance envelope as the canonical JSON the library
        stamped: the bytes to store beside the result, byte-identical in
        every binding."""
        return self.decoded.provenance_json


class PositionGrid:
    """A decoded positions blob, with the grid read cell by cell."""

    def __init__(self, decoded: Positions) -> None:
        self.decoded = decoded
        """The blob as its generated decoder read it."""

    @property
    def jd_count(self) -> int:
        """How many instants the grid covers."""
        return self.decoded.jd_count

    @property
    def body_count(self) -> int:
        """How many bodies the grid covers."""
        return self.decoded.body_count

    @property
    def cell_count(self) -> int:
        """How many cells there are."""
        return self.decoded.cells.length

    @property
    def time_scale(self) -> TimeScale:
        """The scale the instants are on."""
        return TimeScale(self.decoded.scale)

    @property
    def body_keys(self) -> list[Body]:
        """The bodies, in the order the cells run."""
        return [Body(identifier) for identifier in self.decoded.bodies.body]

    @property
    def steps_applied(self) -> list[Step]:
        """The completion steps the SDK applied, in order."""
        return [decode_step(step) for step in json.loads(self.decoded.steps)]

    @cached_property
    def provenance(self) -> Provenance:
        """What computed these, and under what; its `content_hash` is the
        whole batch's."""
        return decode_provenance(json.loads(self.decoded.provenance_json))

    @property
    def provenance_json(self) -> str:
        """The provenance envelope as the canonical JSON the library
        stamped: the bytes to store beside the result, byte-identical in
        every binding."""
        return self.decoded.provenance_json

    def frame(self, teistro: Teistro) -> Frame:
        """The frame the values are in."""
        return teistro.unpack_frame(self.decoded.frame_bits)

    def at(self, instant: int, body: int) -> Cell:
        """One cell of the grid."""
        if not 0 <= instant < self.jd_count or not 0 <= body < self.body_count:
            raise IndexError(
                f"({instant}, {body}) is outside a "
                f"{self.jd_count}x{self.body_count} grid"
            )
        index = instant * self.body_count + body
        cells = self.decoded.cells
        return Cell(
            longitude=cells.lon[index],
            latitude=cells.lat[index],
            distance=cells.dist[index],
            longitude_speed=cells.lon_speed[index],
            latitude_speed=cells.lat_speed[index],
            distance_speed=cells.dist_speed[index],
            status=cells.status[index],
            source=cells.source[index],
        )


class _Renderer:
    """What the typed message accessors reach the engine through."""

    def __init__(self, context: Context) -> None:
        self._context = context

    def render(self, key: str, params: Mapping[str, object] = {}) -> str:
        return self._context.intl.render(key, params).text

    def entity(self, key: str) -> intl.EntityForms:
        return self._context.intl.entity(key)


def date(calendar: Calendar, year: int, month: int, day: int, leap: Optional[Leap] = None) -> CalendarDate:
    """A date in a calendar, without naming the fields a call fills in.

    The era and the era year are what the call resolves them to, and the
    resolution is `DEFINED`, which is what a date a caller states means.
    `leap` marks the first of a repeated month or day, in a calendar that
    repeats them (the Tibetan); every other calendar refuses it.

    ```python
    date(Calendar.GREGORIAN, 2015, 4, 14)
    date(Calendar.TIBETAN_PHUGPA, 2000, 1, 1, Leap.MONTH)
    ```
    """
    return CalendarDate(
        calendar=calendar,
        year=year,
        era_year=0,
        month=month,
        day=day,
        resolution=Resolution.DEFINED,
        computed_month=0,
        computed_day=0,
        leap=leap,
    )


def at(
    day: CalendarDate,
    *,
    hour: int = 0,
    minute: int = 0,
    second: int = 0,
    nanos: int = 0,
) -> CivilDateTime:
    """A date at a time of day.

    ```python
    at(date(Calendar.GREGORIAN, 1986, 1, 1), hour=0, minute=20)
    ```
    """
    return CivilDateTime(
        date=day,
        time=CivilTime(
            hour=hour, minute=minute, second=second, has_time=True, nanos=nanos
        ),
    )


def when_unknown(day: CalendarDate) -> CivilDateTime:
    """A date whose time of day is unknown.

    Nothing guesses one. Unless the profile sets ``time.unknown_time``, a
    resolution refuses it by name and the hint says what to choose; under
    ``NOON`` it resolves with ``time_known`` false and a
    ``TIME_UNKNOWN_FALLBACK`` warning, and under ``SUNRISE`` it needs the
    place and a solar model.
    """
    return CivilDateTime(
        date=day,
        time=CivilTime(hour=0, minute=0, second=0, has_time=False, nanos=0),
    )


def tithi_month_number(tithi: Tithi) -> int:
    """A tithi's number in the lunar month, 1 for Shukla Pratipada to 30 for
    Amavasya. A tithi is named by its number in the paksha; this is the count
    through the month, the catalogue's id and one."""
    return tithi.id + 1


def iana_zone(name: str) -> ZoneSpec:
    """A zone of the embedded database, by its IANA name."""
    return ZoneSpec(
        kind=ZoneKind.IANA,
        offset_seconds=0,
        longitude_deg=Longitude(0),
        zone=name,
    )


def fixed_zone(offset_seconds: int) -> ZoneSpec:
    """A fixed offset from UTC, in seconds east."""
    return ZoneSpec(
        kind=ZoneKind.FIXED,
        offset_seconds=offset_seconds,
        longitude_deg=Longitude(0),
    )


def local_mean_zone(longitude_deg: Longitude) -> ZoneSpec:
    """Local mean time at a longitude east of Greenwich, which is what a
    chart from before the zone existed is cast in."""
    return ZoneSpec(
        kind=ZoneKind.LOCAL_MEAN,
        offset_seconds=0,
        longitude_deg=longitude_deg,
    )


def _module_version() -> str:  # pragma: no cover — read by tooling
    return GENERATED_SDK_VERSION


__version__ = GENERATED_SDK_VERSION

if sys.version_info < (3, 11):  # pragma: no cover — the floor is declared
    raise RuntimeError("the Teistro SDK needs Python 3.11 or later")
