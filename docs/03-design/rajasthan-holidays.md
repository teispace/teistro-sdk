# Rajasthan's public holidays

Status: `built`, 2026-11-13. SR-03, the thirteenth state set, after Maharashtra's
(`maharashtra-holidays.md`), West Bengal's (`west-bengal-holidays.md`), Kerala's
(`kerala-holidays.md`), Tamil Nadu's (`tamil-nadu-holidays.md`), Assam's
(`assam-holidays.md`), Karnataka's (`karnataka-holidays.md`), Telangana's
(`telangana-holidays.md`), Gujarat's (`gujarat-holidays.md`), Andhra Pradesh's
(`andhra-pradesh-holidays.md`), Uttar Pradesh's (`uttar-pradesh-holidays.md`),
Odisha's (`odisha-holidays.md`) and Bihar's (`bihar-holidays.md`). Cruxes C1610
to C16xx (TODO: the last crux once written; none is written yet) (`01-research/feature-universe/19-verification-cruxes.md`).
Measured in `festival-measured.md` §23.

## 1. The source

The General Administration (Group-6) Department (सामान्य प्रशासन (ग्रुप-6)
विभाग) of the Government of Rajasthan issues one notification (विज्ञप्ति) each
October or November, `No. P.6(1)सा.प्र.वि./6/<year>`, from Jaipur, for the
calendar year after. It holds:

- **The public holidays** (सार्वजनिक अवकाश), some thirty a year, for the
  whole state.
- **The optional holidays** (ऐच्छिक अवकाश), some twenty a year, of which an
  employee takes two (note 5).
- **Seven notes**, the same every year: every Saturday and Sunday is a holiday;
  the Finance (Ways and Means) Department publishes the banks' days apart; each
  district collector declares two local holidays (in 2019 and 2020 a district
  of the Scheduled Area a third); **in Kota district the day after Janmashtami
  is the holiday in its place** (note 4); **the Muslim holidays depend on the
  moon being seen** (note 6, and "(चाँद से)" on the Idul Fitr, Moharram and
  Barawafat rows); and the order binds only government offices.

Each row prints the national (Saka) date, the Gregorian date and the weekday,
and **no tithi**. The notification goes to three almanac makers of the state
(Shri Shiv Shakti Panchang, Hindaun; Pt. Bansidhar Jyotish Digdarshan Kendra
and the Akhil Bharatiya Prachya Jyotish Shodh Sansthan, Jaipur), none of which
is read. All eight years were read from the department's own signed or
e-signed file, as the Internet Archive keeps it from `gad.rajasthan.gov.in`,
which does not answer from here (C1610):

| year | notification | capture |
|---|---|---|
| 2019 | No. P.6(1)सा.प्र./6/2018, 2 November 2018, Shikhar Agrawal | `details/Govt_Holidays_2019_02112018.pdf`, 20190303193845 |
| 2020 | No. P.6(1)सा.प्र./6/2019, 22 November 2019, Bhawani Singh Detha | `writereaddata/OLDWEBDATA/PDF/Govt_Holidays_2020_22112019.pdf`, 20251213151547 |
| 2021 | No. P.6(1)सा.प्र.वि./6/2020, 26 October 2020, Dr Mohan Lal Yadav | `details/holiday_calender_2021_gr6_26102020.pdf`, 20201127175838 |
| 2022 | No. P.6(1)सा.प्र.वि./6/2021, 21 October 2021, Gayatri Rathore | `details/Govt_holidays_list_21_10_2021.pdf`, 20220426005320 |
| 2023 | No. P.6(1)सा.प्र.वि./6/2022, 16 November 2022, Jitendra Kumar Upadhyay | `writereaddata/OLDWEBDATA/PDF/Govt_holidays_list_16_11_2022.pdf`, 20251213151559 |
| 2024 | No. P.6(1)सा.प्र.वि./6/2022-2480, 9 October 2023, Dinesh Kumar | `details/Calendar_2024_09102023.pdf`, 20240101184209 |
| 2025 | No. P.6(1)सा.प्र.वि./6/2024-3592, 8 October 2024, Dr Joga Ram (e-signed) | `writereaddata/OrdersCirculars/202411211241335328466Holidayorder-2025.pdf`, 20250103181856 |
| 2026 | No. P.6(1)सा.प्र.वि./6/2024-4471, 16 October 2025, Dr Joga Ram (e-signed) | `writereaddata/OrdersCirculars/202510160241503725523NotificationRegardingPublicandRestrictedHolidaysfortheyear2026.pdf`, 20251025232019 |

Five later orders were read (C1611): the notification of 24 January 2020,
which renames 2020's Ramdev Jayanti row to add Khejarli Shaheed Diwas on the
same day; that of 17 August 2021, which moves 2021's Moharram from 19 to 20
August; that of 27 January 2023 (No. ...-0600), which makes 2023's Devnarayan
Jayanti, 28 January, a public holiday in place of an optional one; the half
day for Janmashtami of 31 August 2021 in Jaipur city (27 August 2021); and the
added public holiday of 1 November 2024 for Deepawali (30 October 2024). The
orders for Teej and Gangaur, which add days no list holds, were not read.

## 2. The pack

TODO: the pack table, once the rule choice is settled.

## 3. The sky

The lunar days are reckoned under the modern sky, the built-in ephemeris with
the default profile, at Jaipur (26.9124 N, 75.7873 E), the seat of the
Secretariat, on India's clock.

## 4. The days printed, not reckoned

`PublishedSet::india_rajasthan` (`in-rj-gad-printed`) carries the six Islamic
days note 6 leaves to the moon, each marked `subjectTo: MOON_SIGHTING` (C1615):

- public: Idul Fitr, Iduzuha, Moharram (Tajia) and Barawafat, as `EID_AL_FITR`,
  `EID_AL_ADHA`, `MUHARRAM` and `MAWLID`;
- optional, `optional`: Shab-e-Barat and Jumatulvida, as `SHAB_E_BARAT` and
  `JUMAT_UL_VIDA`.

That is six days a year, 48 in all, each as its year's notification prints it.
2021's Moharram stands on 19 August, as printed; the order of 17 August 2021
moved it to the 20th (C1611).

## 5. Against the print

TODO: the measured table per year (rows met against rows listed).

The first probe (rj-probe, 14 November 2026) parted 27 of the 302 first
days the notifications list. Each still needs a cause or a better shipped
rule:

- 2019 DEVNARAYAN_JAYANTI: the notice lists (2, 12), the rule gives Some((2, 11))
- 2019 VIJAYA_DASHAMI: the notice lists (10, 8), the rule gives Some((10, 7))
- 2019 DAYANAND_SARASWATI_JAYANTI: the notice lists (3, 1), the rule gives Some((2, 28))
- 2019 GADGE_MAHARAJ_JAYANTI: the notice lists (2, 22), the rule gives Some((2, 23))
- 2020 DEVNARAYAN_JAYANTI: the notice lists (2, 1), the rule gives Some((1, 31))
- 2020 THADRI: the notice lists (8, 10), the rule gives Some((8, 11))
- 2020 MAHA_NAVAMI: the notice lists (10, 24), the rule gives Some((10, 25))
- 2021 DEVNARAYAN_JAYANTI: the notice lists (2, 19), the rule gives Some((2, 17))
- 2021 GURU_PURNIMA: the notice lists (7, 23), the rule gives Some((7, 24))
- 2022 DEVNARAYAN_JAYANTI: the notice lists (2, 7), the rule gives Some((2, 6))
- 2022 RAKSHABANDHAN: the notice lists (8, 11), the rule gives Some((8, 12))
- 2022 VIJAYA_DASHAMI: the notice lists (10, 5), the rule gives Some((10, 4))
- 2022 GOVARDHAN_PUJA: the notice lists (10, 25), the rule gives Some((10, 26))
- 2022 YAMA_DWITIYA: the notice lists (10, 26), the rule gives Some((10, 27))
- 2023 DEVNARAYAN_JAYANTI: the notice lists (1, 28), the rule gives Some((1, 27))
- 2023 CHETI_CHAND: the notice lists (3, 23), the rule gives Some((3, 22))
- 2023 RAKSHABANDHAN: the notice lists (8, 30), the rule gives Some((8, 31))
- 2023 GOVARDHAN_PUJA: the notice lists (11, 13), the rule gives Some((11, 14))
- 2024 DEVNARAYAN_JAYANTI: the notice lists (2, 16), the rule gives Some((2, 15))
- 2024 CHETI_CHAND: the notice lists (4, 10), the rule gives Some((4, 9))
- 2024 LAKSHMI_PUJA: the notice lists (10, 31), the rule gives Some((11, 1))
- 2024 MAHA_NAVAMI: the notice lists (10, 11), the rule gives Some((10, 12))
- 2025 DEVNARAYAN_JAYANTI: the notice lists (2, 4), the rule gives Some((2, 3))
- 2025 VAISAKHI: the notice lists (4, 13), the rule gives Some((4, 14))
- 2026 DEVNARAYAN_JAYANTI: the notice lists (1, 25), the rule gives Some((1, 24))
- 2026 CHETI_CHAND: the notice lists (3, 20), the rule gives Some((3, 19))
- 2026 GOVARDHAN_PUJA: the notice lists (11, 9), the rule gives Some((11, 10))


## 6. What is not here

- **A district's two local holidays**, the Scheduled Area's third, and
  **Kota's day after Janmashtami** (note 4), which is a district's rule
  (C1616).
- **The banks' days**, which the Finance Department publishes apart.
- **Later orders** that add or move a day (C1611). The pack holds the
  notifications.
- **The almanacs' pages** (C1613). The state's own days are held to the
  notifications, and to the Madhya Pradesh gazette's tithi where it prints one.
