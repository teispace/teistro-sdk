# Festival classification

Status: `research`, 2026-10-21. Cruxes C600, C613, C614, C617, C619, C622 to C623, C685 to C694, C696, C1600 to C1603, C1650 to C1665, C1700 to C1702 and C1800 to C1812
(`01-research/feature-universe/19-verification-cruxes.md`). The rules this
page counts as shipped are `festival-rules.md` §9 and §10. The forms it
counts as needed are `festival-rule-language.md`.

A consumer that keeps Nepal's festivals asked which of them the SDK can
reckon, and how. This page answers for every festival in that consumer's
list. Each is named by an SDK key and its names, and sorted by what decides
its day:

| class | what decides the day |
|---|---|
| **rule, shipped** | a festival rule in a pack the SDK ships (`NEPAL` or `NEPAL_PANCHANGA`) |
| **rule, not yet shipped** | a tithi in a month, which the language holds today, that no pack carries: the print does not confirm it, or its source's rule is not one rule |
| **rule, needs a form** | a rule the language cannot say yet, or a rule the evidence does not settle (`festival-rule-language.md` §4) |
| **solar** | a day of the solar month, or a sankranti (C619) |
| **fixed civil** | a Bikram Sambat or Gregorian date fixed by law, an institution or an organisation |
| **community** | a day one community sets each year, with no rule in hand |
| **published only** | a day an authority announces: a moon sighting, a government holiday, a one-off event |

The community column names who keeps a festival when it is one
community's. A blank means the festival is kept across communities, or
that the community is not known here.

## 1. What "663" counts

The consumer's name map holds 663 lines: a header and 662 event names, as
its source spells them. Of the 662, 565 map to a festival, and several
names may map to one, so the 565 name 502 festivals. The other 97 map to
none. The festival list holds the same 502. So "about 663 IDs" counts
names and not festivals: **502 festivals, and 97 names that are not one**.
§5 classifies the 97.

## 2. Against track 04's counts

Track 04 counted the 502 by the kind of rule the source gives: 295 lunar
(57 not reproducible), 68 Bikram Sambat, 113 Gregorian, 2 both and 24 with
no rule. This page's classes split each of those counts:

| track 04 | count | this page |
|---|---|---|
| lunar | 295 | rule, shipped 275; rule, not yet shipped 6; rule, needs a form 14 |
| Bikram Sambat | 68 | solar 24; fixed civil 44 |
| Gregorian | 113 | fixed civil 113 |
| both | 2 | solar 1 (Guriya parva, printed on Shrawan 1 in both editions, C621); rule, shipped 1 (Walke parva, printed on Bhadra 1 in both editions) |
| no rule | 24 | rule, shipped 3; fixed civil 8; solar 1; community 5; published only 5; rule, needs a form 2 |

Where the two counts differ, and why:

- **"57 not reproducible" is not a lunar count.** It counts the reviewed
  table's 57 excluded rows. Only 39 of them have a lunar rule in the source.
  Of the rest, 14 have no rule, 2 are Bikram Sambat dates, 1 is Gregorian
  and 1 is both.
- **The table's excluded rows are not all excluded here.** Janmashtami is
  among them, and the SDK ships the text's nirnaya rule for it (C616). It is
  counted as shipped.
- **The "no rule" festivals are not all unreckonable.** The reviewed table
  gives a computable rule to ten of the 24. Two of those are now shipped:
  the Nepal Sambat new year, Kachhala's first day at sunrise (C2423), and the start
  of Vaishakha's bathing, on Chaitra's full moon. Five are Gregorian weekday or date
  rules, and three are Bikram Sambat dates.

Total: 502 festivals: rule, shipped 283; rule, not yet shipped 6; rule, needs a form 12; solar 26; fixed civil 165; community 5; published only 5.

## 3. The festivals, by class


### Rule, shipped (283)

The key is the shipped rule's. `NEPAL_PANCHANGA` holds `NEPAL`, so every key below is in it.

| key | name | नाम | community | pack |
|---|---|---|---|---|
| `ACHALA_SAPTAMI` | Achala Saptami | अचला सप्तमी |  | NEPAL_PANCHANGA |
| `ADUKHA_NAVAMI` | Adukha Navami | अदुःख नवमी | Newar | NEPAL_PANCHANGA |
| `AJA_EKADASHI` | Aja Ekadashi | अजा एकादशी |  | NEPAL_PANCHANGA |
| `AKHILBALI_PURTI` | Akhilbali Purti | अखिलबलि पूर्ति |  | NEPAL_PANCHANGA |
| `AKSHAYA_TRITIYA` | Akshaya Tritiya | अक्षय तृतीया |  | NEPAL_PANCHANGA |
| `AMALAKI_EKADASHI` | Amalaki Ekadashi | आमलकी एकादशी |  | NEPAL_PANCHANGA |
| `AMAVASYA_SHRADDHA` | Aunsi Shraddha | औँसी श्राद्ध |  | NEPAL_PANCHANGA |
| `AMUKTABHARANA_SAPTAMI` | Amuktabharana Saptami | अमुक्ताभरण सप्तमी |  | NEPAL_PANCHANGA |
| `ANALA_PUNHI` | Anala Punhi | अनला पुन्ही |  | NEPAL_PANCHANGA |
| `ANANTA_CHATURDASHI` | Ananta Chaturdashi | अनन्त चतुर्दशी |  | NEPAL_PANCHANGA |
| `ANNAPURNA_JATRA` | Annapurna Jatra | अन्नपूर्ण जात्रा |  | NEPAL_PANCHANGA |
| `APARA_EKADASHI` | Apara Ekadashi | अपरा एकादशी |  | NEPAL_PANCHANGA |
| `ARGHA_SARAI_PARVA` | Argha Sarai Parva | अर्घा सराय पर्व |  | NEPAL_PANCHANGA |
| `ARJUNDHARA_MELA` | Arjundhara Mela | अर्जुनधारा मेला |  | NEPAL_PANCHANGA |
| `ARYAGHAT_MADHAV_NARAYAN_MELA` | Aryaghat Madhav Narayan Mela | आर्यघाट माधवनारायण मेला |  | NEPAL_PANCHANGA |
| `ASHTAMI_SHRADDHA` | Ashtami Shraddha | अष्टमी श्राद्ध |  | NEPAL_PANCHANGA |
| `BAHIDYO_BOYEGU` | Bahidyo Boyegu | बहीद्यः बोयेगु | Newar | NEPAL_PANCHANGA |
| `BAISAKH_SNAN_ENDS` | Baisakh Snan Ends | वैशाख स्नान समाप्ति |  | NEPAL_PANCHANGA |
| `BAKHUMADA` | Bakhumada | बखुमद |  | NEPAL_PANCHANGA |
| `BALAJU_BAISDHARA_MELA` | Balaju Baisdhara Mela | बालाजु बाइसधारा मेला |  | NEPAL_PANCHANGA |
| `BALAMBU_MAHALAXMI_JATRA` | Balambu Mahalaxmi Jatra | बलम्बु महालक्ष्मी जात्रा | Newar | NEPAL_PANCHANGA |
| `BALA_CHATURDASHI` | Bala Chaturdashi | बाला चतुर्दशी |  | NEPAL_PANCHANGA |
| `BALA_CHATURDASHI_BALA` | Bala Charhe | बाला चह्रे | Newar | NEPAL_PANCHANGA |
| `BALI_PRATIPADA` | Bali Puja | बलि पूजा |  | NEPAL |
| `BASANTA_PANCHAMI` | Basanta Panchami | वसन्त पञ्चमी |  | NEPAL_PANCHANGA |
| `BHAKTAPUR_CHANDI_BHAGAWATI_JATRA` | Bhaktapur Chandi Bhagawati Jatra | भक्तपुर चण्डी भगवती जात्रा | Newar | NEPAL_PANCHANGA |
| `BHAKTAPUR_SIDDHA_POKHARI_MELA` | Bhaktapur Siddha Pokhari Mela | भक्तपुर सिद्धपोखरी मेला |  | NEPAL_PANCHANGA |
| `BHAL_BHAL_ASHTAMI` | Bhal Bhal Ashtami | भलभल अष्टमी | Newar | NEPAL_PANCHANGA |
| `BHIMA_EKADASHI` | Bhima Ekadashi | भीमा एकादशी |  | NEPAL_PANCHANGA |
| `BHISHMASHTAMI` | Bhishmashtami | भीष्माष्टमी |  | NEPAL_PANCHANGA |
| `BHISHMA_DWADASHI` | Bhishma Dwadashi | भीष्म द्वादशी |  | NEPAL_PANCHANGA |
| `BHISHMA_PANCHAKA_ARAMBHA` | Bhishma Panchak Begins | भीष्मपञ्चक आरम्भ |  | NEPAL_PANCHANGA |
| `BILVA_NIMANTRAN` | Bilva Nimantran | बिल्व निमन्त्रण |  | NEPAL_PANCHANGA |
| `BIRUDA_PANCHAMI` | Biruda Panchami | बिरुडा पञ्चमी |  | NEPAL_PANCHANGA |
| `BISHALNAGAR_VAISHNAVI_DEVI_JATRA` | Bishalnagar Vaishnavi Devi Jatra | विशालनगर वैष्णवी देवी जात्रा | Newar | NEPAL_PANCHANGA |
| `BUDDHAVATAR` | Buddhavatar | बुद्धावतार |  | NEPAL_PANCHANGA |
| `BUDDHA_JAYANTI` | Buddha Jayanti | बुद्ध जयन्ती | Buddhist | NEPAL_PANCHANGA |
| `CHAALA` | Chaala | चाँल |  | NEPAL_PANCHANGA |
| `CHAITE_DASHAIN` | Chaite Dashain | चैते दसैँ |  | NEPAL_PANCHANGA |
| `CHAMPA_SHASHTHI` | Champa Shashthi | चम्पा षष्ठी |  | NEPAL_PANCHANGA |
| `CHANDI_PURNIMA` | Chandi Purnima | चण्डी पूर्णिमा |  | NEPAL_PANCHANGA |
| `CHANDRA_SHASHTHI` | Chandra Shashthi | चन्द्र षष्ठी |  | NEPAL_PANCHANGA |
| `CHANGUNARAYAN_AKHANDA_DEEP_DARSHAN` | Changunarayan Akhanda Deep Darshan | चाँगुनारायण अखण्ड दीप दर्शन |  | NEPAL_PANCHANGA |
| `CHANGUNARAYAN_CHHINNAMASTA_KILESHWOR_MULRATH_JATRA` | Changunarayan Chhinnamasta Kileshwor Mulrath Jatra | चाँगुनारायण छिन्नमस्ता किलेश्वर मूलरथ जात्रा | Newar | NEPAL_PANCHANGA |
| `CHANGUNARAYAN_KALASH_JATRA` | Changunarayan Kalash Jatra | चाँगुनारायण कलश जात्रा | Newar | NEPAL_PANCHANGA |
| `CHANGU_MADHAV_NARAYAN_MELA` | Changu Madhav Narayan Mela | चाँगु माधवनारायण मेला |  | NEPAL_PANCHANGA |
| `CHATHA` | Chatha | चथा | Newar | NEPAL_PANCHANGA |
| `CHATURDASHI_SHRADDHA` | Chaturdashi Shraddha | चतुर्दशी श्राद्ध |  | NEPAL_PANCHANGA |
| `CHATURMAS_BEGINS` | Chaturmas Begins | चतुर्मास आरम्भ |  | NEPAL_PANCHANGA |
| `CHATURMAS_ENDS` | Chaturmas Ends | चतुर्मास समाप्ति |  | NEPAL_PANCHANGA |
| `CHATURTHI_SHRADDHA` | Chaturthi Shraddha | चतुर्थी श्राद्ध |  | NEPAL_PANCHANGA |
| `CHHATH` | Chhath | छठ पर्व | Maithil and Bhojpuri | NEPAL_PANCHANGA |
| `CHIR_SWAYEGU` | Chir Swayegu | चीर स्वायेगु | Newar | NEPAL_PANCHANGA |
| `CHONAM_PARVA` | Chonam Parva | चोनाम पर्व | Chepang | NEPAL_PANCHANGA |
| `DAKSHINAMURTI_PUJA` | Dakshinamurti Puja | दक्षिणामूर्ति पूजा |  | NEPAL_PANCHANGA |
| `DAR_KHANE_DIN` | Dar Khane Din | दर खाने दिन |  | NEPAL_PANCHANGA |
| `DASHAHARA_SNANA_ARAMBHA` | Dashahara Snan Begins | दशहरा स्नान आरम्भ |  | NEPAL_PANCHANGA |
| `DASHAMI_SHRADDHA` | Dashami Shraddha | दशमी श्राद्ध |  | NEPAL_PANCHANGA |
| `DATTATREYA_JAYANTI` | Dattatreya Jayanti | दत्तात्रेय जयन्ती |  | NEPAL_PANCHANGA |
| `DEOPATAN_GANGAMAI_RATH_JATRA` | Deopatan Gangamai Rath Jatra | देवपाटन गङ्गामाई रथ जात्रा | Newar | NEPAL_PANCHANGA |
| `DEOPATAN_TRISHUL_JATRA` | Deopatan Trishul Jatra | देवपाटन त्रिशूल जात्रा | Newar | NEPAL_PANCHANGA |
| `DEVI_VISARJAN` | Devi Visarjan | देवी विसर्जन |  | NEPAL_PANCHANGA |
| `DHANTERAS` | Dhanteras | धनतेरस |  | NEPAL_PANCHANGA |
| `DHANVANTARI_JAYANTI` | Dhanvantari Jayanti | धन्वन्तरि जयन्ती |  | NEPAL_PANCHANGA |
| `DHANYA_PURNIMA` | Dhanya Purnima | धान्य पूर्णिमा |  | NEPAL_PANCHANGA |
| `DHAPAKHEL_NAGDAHA` | Dhapakhel Nagdaha | धापाखेल नागदह |  | NEPAL_PANCHANGA |
| `DILA_CHARHE` | Dila Charhe | दिला चह्रे | Newar | NEPAL_PANCHANGA |
| `DILLA_PUNHI` | Dilla Punhi | दिल्ला पुन्ही | Newar | NEPAL_PANCHANGA |
| `DISHI_CHARHE` | Dishi Charhe | दिशी चह्रे | Newar | NEPAL_PANCHANGA |
| `DRONA_NAVAMI` | Drona Navami | द्रोण नवमी |  | NEPAL_PANCHANGA |
| `DURVA_ASHTAMI` | Durva Ashtami | दूर्वाष्टमी |  | NEPAL_PANCHANGA |
| `DVAPARA_YUGADI` | Dwaparyugadi | द्वापरयुगादि |  | NEPAL_PANCHANGA |
| `DWADASHI_SHRADDHA` | Dwadashi Shraddha | द्वादशी श्राद्ध |  | NEPAL_PANCHANGA |
| `DWITIYA_SHRADDHA` | Dwitiya Shraddha | द्वितीया श्राद्ध |  | NEPAL_PANCHANGA |
| `EKADASHI_SHRADDHA` | Ekadashi Shraddha | एकादशी श्राद्ध |  | NEPAL_PANCHANGA |
| `FAGU_PURNIMA` | Fagu Purnima | फागु पूर्णिमा |  | NEPAL_PANCHANGA, on the Holika day, from the gazette notices (C693) |
| `FULKHARKA_GANGAJAMUNA_MELA` | Fulkharka Gangajamuna Mela | फूलखर्क गङ्गाजमुना मेला |  | NEPAL_PANCHANGA |
| `GAIDU_PUJA` | Gaidu Puja | गैडु पूजा |  | NEPAL_PANCHANGA |
| `GAI_JATRA` | Gai Jatra | गाईजात्रा | Newar | NEPAL_PANCHANGA |
| `GANESHA_CHATURTHI` | Ganesh Chaturthi | गणेश चतुर्थी |  | NEPAL_PANCHANGA |
| `GANGA_DASHAHARA` | Ganga Dashahara | गङ्गा दशहरा |  | NEPAL_PANCHANGA |
| `GANGA_PUJA` | Ganga Puja | गङ्गा पूजा |  | NEPAL_PANCHANGA |
| `GANGA_SAPTAMI` | Ganga Saptami | गङ्गा सप्तमी |  | NEPAL_PANCHANGA |
| `GATHAMUGA_CHARHE` | Gathamuga Charhe | गथाँमुग चह्रे | Newar | NEPAL_PANCHANGA |
| `GATILA` | Gatila | गातिला |  | NEPAL_PANCHANGA |
| `GAURA_PARVA` | Gaura Parva | गौरा पर्व |  | NEPAL_PANCHANGA |
| `GAURA_SAPTAMI` | Gaura Saptami | गौरा सप्तमी |  | NEPAL_PANCHANGA |
| `GAURI_VRAT` | Gauri Vrat | गौरी व्रत |  | NEPAL_PANCHANGA |
| `GAYA_MAUNI_AUNSI` | Gaya Mauni Aunsi | गया मौनी औँसी |  | NEPAL_PANCHANGA |
| `GHANTAKARNA_CHATURDASHI` | Ghantakarna Chaturdashi | घण्टाकर्ण चतुर्दशी |  | NEPAL_PANCHANGA |
| `GHODE_JATRA` | Ghode Jatra | घोडेजात्रा | Newar | NEPAL_PANCHANGA |
| `GITA_JAYANTI` | Gita Jayanti | गीता जयन्ती |  | NEPAL_PANCHANGA |
| `GOPASHTAMI` | Gopashtami | गोपाष्टमी |  | NEPAL_PANCHANGA |
| `GORAKHNATH_JAYANTI` | Gorakhnath Jayanti | गोरखनाथ जयन्ती |  | NEPAL_PANCHANGA |
| `GOSAIKUNDA_SNANA_ARAMBHA` | Gosaikunda Snan Begins | गोसाइँकुण्ड स्नान आरम्भ |  | NEPAL_PANCHANGA |
| `GOSAIKUNDA_SNANA_SAMAPTI` | Gosaikunda Snan Ends | गोसाइँकुण्ड स्नान समाप्ति |  | NEPAL_PANCHANGA |
| `GOVARDHAN_PUJA` | Govardhan Puja | गोवर्धन पूजा |  | NEPAL_PANCHANGA |
| `GOVATSA_DWADASHI` | Govatsa Dwadashi | गोवत्स द्वादशी |  | NEPAL_PANCHANGA |
| `GOVINDA_DWADASHI` | Govinda Dwadashi | गोविन्द द्वादशी |  | NEPAL_PANCHANGA |
| `GUGA_NAVAMI` | Guga Navami | गुगा नवमी |  | NEPAL_PANCHANGA |
| `GUHYESHWARI_JATRA` | Guhyeshwari Jatra | गुह्येश्वरी जात्रा | Newar | NEPAL_PANCHANGA |
| `GUNLA_BEGINS` | Gunla Begins | गुँला पर्व आरम्भ | Newar | NEPAL_PANCHANGA |
| `GUNLA_ENDS` | Gunla Ends | गुँला पर्व समाप्ति | Newar | NEPAL_PANCHANGA |
| `GURU_NANAK_JAYANTI` | Guru Nanak Jayanti | गुरु नानक जयन्ती | Sikh | NEPAL_PANCHANGA |
| `GURU_PADMASAMBHAVA_JAYANTI` | Guru Padmasambhava Jayanti | गुरु पद्मसम्भव जयन्ती | Buddhist | NEPAL_PANCHANGA |
| `GURU_PURNIMA` | Guru Purnima | गुरु पूर्णिमा |  | NEPAL_PANCHANGA |
| `GYALPO_LHOSAR` | Gyalpo Lhosar | ग्याल्पो ल्होसार | Sherpa | NEPAL_PANCHANGA |
| `HALI_TIHAR` | Hali Tihar | हलि तिहार |  | NEPAL_PANCHANGA |
| `HANUMAN_JAYANTI` | Hanuman Jayanti | हनुमान जयन्ती |  | NEPAL_PANCHANGA |
| `HARIBODHINI_EKADASHI` | Haribodhini Ekadashi | हरिबोधिनी एकादशी |  | NEPAL_PANCHANGA |
| `HARIPARIVARTINI_EKADASHI` | Hariparivartini Ekadashi | हरिपरिवर्तिनी एकादशी |  | NEPAL_PANCHANGA |
| `HARISHAYANI_EKADASHI` | Harishayani Ekadashi | हरिशयनी एकादशी |  | NEPAL_PANCHANGA |
| `HARITALIKA` | Haritalika Teej | हरितालिका तीज |  | NEPAL |
| `HATYAMOCHANA_SNANA` | Hatyamochan Snan | हत्यामोचन स्नान |  | NEPAL_PANCHANGA |
| `HAYAGRIVA_JAYANTI` | Hayagriva Jayanti | हयग्रीव जयन्ती |  | NEPAL_PANCHANGA |
| `HETAUDA_KUSHMANDA_SAROBAR_MELA` | Hetauda Kushmanda Sarobar Mela | हेटौडा कुष्माण्ड सरोवर मेला |  | NEPAL_PANCHANGA |
| `HILE_JATRA` | Hile Jatra | हिले जात्रा |  | NEPAL_PANCHANGA |
| `HOLI_HILLS` | Holi (Hills) | होली (पहाड) |  | NEPAL |
| `HOLI_TERAI` | Holi (Terai) | होली (तराई) |  | NEPAL |
| `INDIRA_EKADASHI` | Indira Ekadashi | इन्दिरा एकादशी |  | NEPAL_PANCHANGA |
| `INDRADAHA_SNAN` | Indradaha Snan | इन्द्रदह स्नान | Newar | NEPAL_PANCHANGA |
| `INDRADHWAJA_PATAN` | Indradhwaja Patan | इन्द्रध्वज पातन | Newar | NEPAL_PANCHANGA |
| `INDRADHWAJA_UTTHAN` | Indradhwaja Utthan | इन्द्रध्वज उत्थान | Newar | NEPAL_PANCHANGA |
| `INDRA_JATRA` | Indra Jatra | इन्द्रजात्रा | Newar | NEPAL_PANCHANGA |
| `JAGANNATH_RATH_JATRA` | Jagannath Rath Jatra | जगन्नाथ रथ जात्रा |  | NEPAL_PANCHANGA |
| `JANMASHTAMI` | Krishna Janmashtami | कृष्ण जन्माष्टमी |  | NEPAL; excluded by the consumer at 12 of 14 (C616) |
| `JITIYA` | Jitiya | जितिया पर्व | Tharu and Maithil | NEPAL_PANCHANGA |
| `JUGA_CHARHE` | Juga Charhe | जुगः चह्रे | Newar | NEPAL_PANCHANGA |
| `JYAPU_DIWAS` | Jyapu Diwas | ज्यापु दिवस | Newar | NEPAL_PANCHANGA |
| `JYA_PUNHI` | Jya Punhi | ज्या पुन्ही | Newar | NEPAL_PANCHANGA |
| `KABIR_JAYANTI` | Kabir Jayanti | कबीर जयन्ती |  | NEPAL_PANCHANGA |
| `KAG_TIHAR` | Kag Tihar | काग तिहार |  | NEPAL_PANCHANGA |
| `KALI_YUGADI` | Kaliyugadi | कलियुगादि |  | NEPAL_PANCHANGA |
| `KALKI_JAYANTI` | Kalki Jayanti | कल्कि जयन्ती |  | NEPAL_PANCHANGA |
| `KAMADA_EKADASHI` | Kamada Ekadashi | कामदा एकादशी |  | NEPAL_PANCHANGA |
| `KAMIKA_EKADASHI` | Kamika Ekadashi | कामिका एकादशी |  | NEPAL_PANCHANGA |
| `KARTIK_SNAN_BEGINS` | Kartik Snan Begins | कार्तिक स्नान आरम्भ |  | NEPAL_PANCHANGA |
| `KARTIK_SNAN_ENDS` | Kartik Snan Ends | कार्तिक स्नान समाप्ति |  | NEPAL_PANCHANGA |
| `KASHI_BADA_GANESH_UTSAV` | Kashi Bada Ganesh Utsav | काशी बडागणेश उत्सव |  | NEPAL_PANCHANGA |
| `KATIN_PUNHI` | Katin Punhi | कतिं पुन्ही | Newar | NEPAL_PANCHANGA |
| `KAYA_ASHTAMI` | Kaya Ashtami | कायः अष्टमी | Newar | NEPAL_PANCHANGA |
| `KHADGA_JATRA` | Khadga Jatra | खड्ग जात्रा | Newar | NEPAL_PANCHANGA |
| `KHANCHI_SARAI_PARVA` | Khanchi Sarai Parva | खाँचीमा सराय पर्व |  | NEPAL_PANCHANGA |
| `KIRTIPUR_INDRAYANI_JATRA` | Kirtipur Indrayani Jatra | कीर्तिपुर इन्द्रायणी जात्रा | Newar | NEPAL_PANCHANGA |
| `KOJAGRAT_PURNIMA` | Kojagrat Purnima | कोजाग्रत पूर्णिमा |  | NEPAL_PANCHANGA |
| `KOKA_KAUSHIKI_SANGAM_MELA` | Koka Kaushiki Sangam Mela | कोका कौशिकी सङ्गम मेला |  | NEPAL_PANCHANGA |
| `KOKHAJA_BIYE` | Kokhaja Biye | कोखजा बिये |  | NEPAL_PANCHANGA |
| `KUCHHI_BHOYE` | Kuchhi Bhoye | कुछिभ्वय् | Newar | NEPAL_PANCHANGA |
| `KUKUR_TIHAR` | Kukur Tihar | कुकुर तिहार |  | NEPAL_PANCHANGA |
| `KUMARA_JATRA` | Kumar Jatra | कुमार जात्रा | Newar | NEPAL_PANCHANGA |
| `KUMAR_SHASHTHI` | Kumar Shashthi | कुमार षष्ठी |  | NEPAL_PANCHANGA |
| `KURMA_JAYANTI` | Kurma Jayanti | कूर्म जयन्ती |  | NEPAL_PANCHANGA |
| `KUSHE_AUNSI` | Kushe Aunsi | कुशे औँसी |  | NEPAL_PANCHANGA |
| `KUSHMANDA_NAVAMI` | Kushmanda Navami | कूष्माण्ड नवमी |  | NEPAL_PANCHANGA |
| `KWATI_PUNHI` | Kwati Punhi | क्वाति पुन्ही | Newar | NEPAL_PANCHANGA |
| `LAI_CHARHE` | Lai Charhe | लै चह्रे | Newar | NEPAL_PANCHANGA |
| `LAKSHMI_PUJA` | Laxmi Puja | लक्ष्मी पूजा |  | NEPAL |
| `LALITPUR_NARSINGH_JATRA` | Lalitpur Narsingh Jatra | ललितपुर नृसिंह जात्रा | Newar | NEPAL_PANCHANGA |
| `LAXMI_PRASAD_DEVKOTA_JAYANTI` | Laxmi Prasad Devkota Jayanti | महाकवि लक्ष्मीप्रसाद देवकोटा जयन्ती |  | NEPAL_PANCHANGA |
| `MAGHA_SHRADDHA` | Magha Shraddha | मघा श्राद्ध |  | NEPAL_PANCHANGA |
| `MAGH_SNAN_BEGINS` | Magh Snan Begins | माघ स्नान आरम्भ |  | NEPAL_PANCHANGA |
| `MAGH_SNAN_ENDS` | Magh Snan Ends | माघ स्नान समाप्ति |  | NEPAL_PANCHANGA |
| `MAHALAXMI_VRAT_BEGINS` | Mahalaxmi Vrat Begins | महालक्ष्मी व्रत आरम्भ |  | NEPAL_PANCHANGA |
| `MAHALAXMI_VRAT_ENDS` | Mahalaxmi Vrat Ends | महालक्ष्मी व्रत समाप्ति |  | NEPAL_PANCHANGA |
| `MAHAVIR_JAYANTI` | Mahavir Jayanti | महावीर जयन्ती | Jain | NEPAL_PANCHANGA |
| `MAHA_ASHTAMI` | Maha Ashtami | महाअष्टमी |  | NEPAL_PANCHANGA |
| `MAHA_NAVAMI` | Maha Navami | महानवमी |  | NEPAL_PANCHANGA |
| `MASTA_PURNIMA` | Masta Purnima | मष्ट पूर्णिमा |  | NEPAL_PANCHANGA |
| `MATATI_CHARHE` | Matati Charhe | माताति चह्रे | Newar | NEPAL_PANCHANGA |
| `MATA_TIRTHA_AUNSI` | Mata Tirtha Aunsi | मातातीर्थ औँसी |  | NEPAL_PANCHANGA |
| `MATSYANARAYANA_MELA` | Machhenarayan Mela | मच्छेनारायण मेला |  | NEPAL_PANCHANGA |
| `MATSYA_JAYANTI` | Matsya Jayanti | मत्स्य जयन्ती |  | NEPAL_PANCHANGA |
| `MHA_PUJA` | Mha Puja | म्हः पूजा | Newar | NEPAL_PANCHANGA |
| `MOHINI_EKADASHI` | Mohini Ekadashi | मोहिनी एकादशी |  | NEPAL_PANCHANGA |
| `MOKSHADA_EKADASHI` | Mokshada Ekadashi | मोक्षदा एकादशी |  | NEPAL_PANCHANGA |
| `MOTIRAM_JAYANTI` | Motiram Jayanti | मोतीराम जयन्ती |  | NEPAL_PANCHANGA |
| `MUKHA_ASHTAMI` | Mukha Ashtami | मुखः अष्टमी | Newar | NEPAL_PANCHANGA |
| `MUSYADULI` | Musyaduli | मुस्याडुली |  | NEPAL_PANCHANGA |
| `NAG_PANCHAMI` | Nag Panchami | नाग पञ्चमी |  | NEPAL_PANCHANGA |
| `NAKWA_DISHI` | Nakwa Dishi | नक्वः दिसि | Newar | NEPAL_PANCHANGA |
| `NALASWANE_CHARHE` | Nalaswane Charhe | नःलास्वने चह्रे | Newar | NEPAL_PANCHANGA |
| `NALA_MACHHINDRANATH_RATH_JATRA` | Nala Machhindranath Rath Jatra | नाला मच्छिन्द्रनाथ रथ जात्रा | Newar | NEPAL_PANCHANGA |
| `NANICHAYA` | Nanichaya | नानिचाया |  | NEPAL_PANCHANGA |
| `NARAK_CHATURDASHI` | Narak Chaturdashi | नरक चतुर्दशी |  | NEPAL_PANCHANGA |
| `NARASIMHA_JAYANTI` | Narasimha Jayanti | नृसिंह जयन्ती |  | NEPAL_PANCHANGA |
| `NAVAMI_SHRADDHA` | Navami Shraddha | नवमी श्राद्ध |  | NEPAL_PANCHANGA |
| `NAVARATRA_ARAMBHA` | Ghatasthapana | घटस्थापना |  | NEPAL |
| `NEPALI_ARMY_DAY` | Nepali Army Day | नेपाली सेना दिवस |  | NEPAL_PANCHANGA |
| `NEPAL_SAMBAT_NEW_YEAR` | Nepal Sambat New Year | नेपाल संवत् नयाँ वर्ष | Newar | NEPAL_PANCHANGA |
| `NIRJALA_EKADASHI` | Nirjala Ekadashi | निर्जला एकादशी |  | NEPAL_PANCHANGA |
| `NUWAKOT_DUPCHESHWAR_MELA` | Nuwakot Dupcheshwar Mela | नुवाकोट दुप्चेश्वर मेला |  | NEPAL_PANCHANGA |
| `PACHALI_BHAIRAV_JATRA` | Pachali Bhairav Jatra | पचली भैरव जात्रा | Newar | NEPAL_PANCHANGA |
| `PADMINI_EKADASHI` | Padmini Ekadashi | पद्मिनी एकादशी |  | NEPAL_PANCHANGA |
| `PAHAN_CHARHE` | Pahan Charhe | पाहाँ चह्रे | Newar | NEPAL_PANCHANGA |
| `PANAUTI_JATRA` | Panauti Jatra | पनौती जात्रा | Newar | NEPAL_PANCHANGA |
| `PANAUTI_SNAN_MELA` | Panauti Snan Mela | पनौती स्नान मेला |  | NEPAL_PANCHANGA |
| `PANCHAMI_SHRADDHA` | Panchami Shraddha | पञ्चमी श्राद्ध |  | NEPAL_PANCHANGA |
| `PANGA_VAISHNAVI_DEVI_JATRA` | Panga Vaishnavi Devi Jatra | पाँगा वैष्णवी देवी जात्रा | Newar | NEPAL_PANCHANGA |
| `PAPANKUSHA_EKADASHI` | Papankusha Ekadashi | पापाङ्कुशा एकादशी |  | NEPAL_PANCHANGA |
| `PAPMOCHANI_EKADASHI` | Papmochani Ekadashi | पापमोचनी एकादशी |  | NEPAL_PANCHANGA |
| `PARAMA_EKADASHI` | Parama Ekadashi | परमा एकादशी |  | NEPAL_PANCHANGA |
| `PARASHURAMA_JAYANTI` | Parashuram Jayanti | परशुराम जयन्ती |  | NEPAL_PANCHANGA |
| `PASHUPATINATH_DAMAN_PUSHPARPAN` | Pashupatinath Daman Pushparpan | पशुपतिनाथमा दमन पुष्पार्पण |  | NEPAL_PANCHANGA |
| `PASHUPATI_HALESI_MELA` | Pashupatinath and Halesi Mahadev Mela | पशुपतिनाथ तथा हलेसी महादेव मेला |  | NEPAL_PANCHANGA |
| `PAUSHA_PUTRADA_EKADASHI` | Paush Putrada Ekadashi | पौष पुत्रदा एकादशी |  | NEPAL_PANCHANGA |
| `PHULPATI` | Phulpati | फूलपाती |  | NEPAL_PANCHANGA |
| `PISHACHAMOCHANA_SHRADDHA` | Pishachmochan Shraddha | पिशाचमोचन श्राद्ध |  | NEPAL_PANCHANGA |
| `PRATIPADA_SHRADDHA` | Pratipada Shraddha | प्रतिपदा श्राद्ध |  | NEPAL_PANCHANGA |
| `PUNCHALI_BHUJA` | Punchali Bhuja | पुञ्चली भुजा |  | NEPAL_PANCHANGA |
| `RADHASHTAMI` | Radhashtami | राधाष्टमी |  | NEPAL_PANCHANGA |
| `RAKSHABANDHAN` | Raksha Bandhan | रक्षाबन्धन |  | NEPAL |
| `RAMA_EKADASHI` | Rama Ekadashi | रमा एकादशी |  | NEPAL_PANCHANGA |
| `RAMA_NAVAMI` | Ram Navami | राम नवमी |  | NEPAL |
| `RAMESHWAR_PUJA` | Rameshwar Puja | रामेश्वर पूजा |  | NEPAL_PANCHANGA |
| `RATO_MACHHINDRANATH_RATHAROHAN` | Rato Machhindranath Ratharohan | रातो मच्छिन्द्रनाथ रथारोहण | Newar | NEPAL_PANCHANGA |
| `RATO_MACHHINDRANATH_RATH_JATRA_BEGINS` | Rato Machhindranath Rath Jatra Begins | रातो मच्छिन्द्रनाथ रथ जात्रा आरम्भ | Newar | NEPAL_PANCHANGA |
| `RISHI_PANCHAMI` | Rishi Panchami | ऋषिपञ्चमी |  | NEPAL_PANCHANGA |
| `ROPAI_JATRA` | Ropai Jatra | रोपाइँ जात्रा |  | NEPAL_PANCHANGA |
| `SAFALA_EKADASHI` | Safala Ekadashi | सफला एकादशी |  | NEPAL_PANCHANGA |
| `SAKWO_CHANGU_WONE` | Sakwo Changu Wone | सक्व चाँगु वने | Newar | NEPAL_PANCHANGA |
| `SAMVATSARA_ARAMBHA` | Samvatsara Arambha | संवत्सरारम्भ |  | NEPAL_PANCHANGA |
| `SANSKRIT_DAY` | Sanskrit Day | संस्कृत दिवस |  | NEPAL_PANCHANGA |
| `SAPTAMI_SHRADDHA` | Saptami Shraddha | सप्तमी श्राद्ध |  | NEPAL_PANCHANGA |
| `SATYAYUGADI` | Satyayugadi | सत्ययुगादि |  | NEPAL_PANCHANGA |
| `SETO_MACHHINDRANATH_JATRA` | Seto Machhindranath Rath Jatra | सेतो मच्छिन्द्रनाथ रथ जात्रा | Newar | NEPAL_PANCHANGA |
| `SETO_MACHHINDRANATH_SNAN` | Seto Machhindranath Snan | सेतो मच्छिन्द्रनाथ स्नान | Newar | NEPAL_PANCHANGA |
| `SHADANANDA_JAYANTI` | Shadananda Jayanti | षडानन्द जयन्ती |  | NEPAL_PANCHANGA |
| `SHALYA_DASHAMI` | Shalya Dashami | शल्य दशमी |  | NEPAL_PANCHANGA |
| `SHANI_JAYANTI` | Shani Jayanti | शनि जयन्ती |  | NEPAL_PANCHANGA |
| `SHANKARACHARYA_JAYANTI` | Shankaracharya Jayanti | शङ्कराचार्य जयन्ती |  | NEPAL_PANCHANGA |
| `SHASHTHI_SHRADDHA` | Shashthi Shraddha | षष्ठी श्राद्ध |  | NEPAL_PANCHANGA |
| `SHATTILA_EKADASHI` | Shattila Ekadashi | षट्तिला एकादशी |  | NEPAL_PANCHANGA |
| `SHILA_CHARHE` | Sila Charhe | सिला चह्रे | Newar | NEPAL_PANCHANGA |
| `SHITALASHTAMI` | Shitalashtami | शीतलाष्टमी |  | NEPAL_PANCHANGA |
| `SHIVARATRI` | Maha Shivaratri | महाशिवरात्रि |  | NEPAL |
| `SHIVA_BAIKUNTHA_CHATURDASHI` | Shiva Baikuntha Chaturdashi | शिव बैकुण्ठ चतुर्दशी |  | NEPAL_PANCHANGA |
| `SHIVA_PAVITRAROPAN` | Shiva Pavitraropan | शिव पवित्रारोपण |  | NEPAL_PANCHANGA |
| `SHRAWAN_PUTRADA_EKADASHI` | Shrawan Putrada Ekadashi | श्रावण पुत्रदा एकादशी |  | NEPAL_PANCHANGA |
| `SHREEGHA_JATRA` | Shreegha Jatra | श्रीघः जात्रा | Newar | NEPAL_PANCHANGA |
| `SHREE_BALLABH_JAYANTI` | Shree Ballabh Jayanti | श्री बल्लभ जयन्ती |  | NEPAL_PANCHANGA |
| `SILANGA_MAHARUDRA_KOTIHOM_MELA` | Silanga Maharudra Kotihom Mela | सिलङ्गा महारुद्र कोटिहोम मेला |  | NEPAL_PANCHANGA |
| `SITA_NAVAMI` | Sita Jayanti | सीता जयन्ती |  | NEPAL_PANCHANGA |
| `SITHI_CHARHE` | Sithi Charhe | सिथि चह्रे | Newar | NEPAL_PANCHANGA |
| `SITHI_NAKHA` | Sithi Nakha | सिथि नखः | Newar | NEPAL_PANCHANGA |
| `SI_PUNHI` | Si Punhi | सिपुन्ही | Newar | NEPAL_PANCHANGA |
| `SKANDA_SHASHTHI` | Skanda Shashthi | स्कन्द षष्ठी |  | NEPAL_PANCHANGA |
| `SONAM_LHOSAR` | Sonam Lhosar | सोनम ल्होसार | Tamang | NEPAL_PANCHANGA |
| `SORHA_SHRADDHA_ARAMBHA` | Sorha Shraddha Begins | सोह्र श्राद्ध आरम्भ |  | NEPAL_PANCHANGA |
| `SURYA_PUJA` | Surya Puja | सूर्य पूजा |  | NEPAL_PANCHANGA |
| `SURYA_SHASHTHI` | Surya Shashthi | सूर्य षष्ठी |  | NEPAL_PANCHANGA |
| `SWASTHANI_VRAT_BEGINS` | Swasthani Vrat Begins | स्वस्थानी व्रत आरम्भ |  | NEPAL_PANCHANGA |
| `SWASTHANI_VRAT_ENDS` | Swasthani Vrat Ends | स्वस्थानी व्रत समाप्ति |  | NEPAL_PANCHANGA |
| `SWONTI_CHARHE` | Swonti Charhe | स्वन्ति चह्रे | Newar | NEPAL_PANCHANGA |
| `SYAKWA_TYAKWA` | Syakwa Tyakwa | स्याक्वत्याक्व | Newar | NEPAL_PANCHANGA |
| `THANKOT_MAHALAXMI_JATRA` | Thankot Mahalaxmi Jatra | थानकोट महालक्ष्मी जात्रा | Newar | NEPAL_PANCHANGA |
| `TILAKUNDA_CHATURTHI` | Tilkunda Chaturthi | तिलकुन्द चतुर्थी |  | NEPAL_PANCHANGA |
| `TOL_LHOSAR` | Tol Lhosar | तोल ल्होसार |  | NEPAL_PANCHANGA |
| `TRAYODASHI_SHRADDHA` | Trayodashi Shraddha | त्रयोदशी श्राद्ध |  | NEPAL_PANCHANGA |
| `TRETAYUGADI` | Tretayugadi | त्रेतायुगादि |  | NEPAL_PANCHANGA |
| `TRITIYA_SHRADDHA` | Tritiya Shraddha | तृतीया श्राद्ध |  | NEPAL_PANCHANGA |
| `TULASI_VIVAHA` | Tulsi Vivah | तुलसी विवाह |  | NEPAL_PANCHANGA |
| `TULSIDAS_JAYANTI` | Tulsidas Jayanti | तुलसीदास जयन्ती |  | NEPAL_PANCHANGA |
| `UBHAULI` | Ubhauli | उभौली | Kirat | NEPAL_PANCHANGA |
| `UDHAULI` | Udhauli | उँधौली | Kirat | NEPAL_PANCHANGA |
| `UPAKARMA_MADHYANDINA` | Janai Purnima | जनै पूर्णिमा |  | NEPAL |
| `UPANGA_LALITA_VRATA` | Upanga Lalita Vrat | उपाङ्ग ललिता व्रत |  | NEPAL_PANCHANGA |
| `UTPATTIKA_EKADASHI` | Utpattika Ekadashi | उत्पत्तिका एकादशी |  | NEPAL_PANCHANGA |
| `VAISHAKHA_SNANA_ARAMBHA` | Baisakh Snan Begins | वैशाख स्नान आरम्भ |  | NEPAL_PANCHANGA |
| `VAMANA_DWADASHI` | Vamana Dwadashi | वामन द्वादशी |  | NEPAL_PANCHANGA |
| `VARAHA_JAYANTI` | Varaha Jayanti | वराह जयन्ती |  | NEPAL_PANCHANGA |
| `VARUTHINI_EKADASHI` | Varuthini Ekadashi | वरुथिनी एकादशी |  | NEPAL_PANCHANGA |
| `VAT_SAVITRI_VRAT` | Vat Savitri Vrat | वटसावित्री व्रत |  | NEPAL_PANCHANGA |
| `VAYU_ASHTAMI` | Vayu Ashtami | वायु अष्टमी |  | NEPAL_PANCHANGA |
| `VIJAYA_DASHAMI` | Bijaya Dashami | विजया दशमी |  | NEPAL |
| `VIJAYA_EKADASHI` | Vijaya Ekadashi | विजया एकादशी |  | NEPAL_PANCHANGA |
| `VIVAH_PANCHAMI` | Vivah Panchami | विवाह पञ्चमी |  | NEPAL_PANCHANGA |
| `WALKE_PARVA` | Walke Parva | वल्के पर्व |  | NEPAL_PANCHANGA |
| `WATU_MAGH_JATRA` | Watu Magh Jatra | वटु माघ जात्रा | Newar | NEPAL_PANCHANGA |
| `YALA_PANCHADAN` | Yala Panchadan | यल पञ्चदान | Newar | NEPAL_PANCHANGA |
| `YAMAPANCHAKA_ARAMBHA` | Yamapanchak Begins | यमपञ्चक आरम्भ |  | NEPAL_PANCHANGA |
| `YAMA_DWITIYA` | Bhai Tika | भाइटीका |  | NEPAL |
| `YOGINI_EKADASHI` | Yogini Ekadashi | योगिनी एकादशी |  | NEPAL_PANCHANGA |
| `YOMARI_PUNHI` | Yomari Punhi | योमरी पुन्ही | Newar | NEPAL_PANCHANGA |

### Rule, not yet shipped (6)

Each is a tithi in a month that the consumer's source gives, and each note says why no pack carries it: the committee does not print it, or prints another day, or its source's rule is not one rule. The other 165 of the 171 the source reproduces at sunrise are shipped, each gated by the committee's print of both years (`festival-rules.md` §10.2).

| key | name | नाम | community | note |
|---|---|---|---|---|
| `ARYA_DIWAS` | Arya Diwas | आर्य दिवस |  | the committee prints it in neither VS 2082 nor VS 2083 (C685) |
| `JAMARE_AUNSI` | Jamare Aunsi | जमरे औँसी |  | one verified day; VS 2083 does not print it on the sunrise rule's day, 10 October 2026 (C685) |
| `MADHAV_NARAYAN_MAHOTSAV` | Madhav Narayan Mahotsav | माधवनारायण महोत्सव |  | the committee prints it in neither VS 2082 nor VS 2083 (C685) |
| `MATINA_PARU` | Matina Paru | मतिना पारु | Newar | shipped published-only: Margashirsha's dark 1st at sunrise in NEPAL_PANCHANGA, the day Nepal's calendars print all 5 times; the committee prints it in neither edition (C685, C2358) |
| `SANKHU_JATRA` | Sankhu Jatra | साँखु जात्रा | Newar | one verified day; VS 2082 prints it on the sunrise rule's day, 16 April 2025, and on 4 April 2026, a day before it (C689); still held after the sources of 2026-11-14 (C1651) |
| `THAKALI_PHALO_PARVA` | Thakali Phalo Parva | थकाली फालो पर्व | Thakali | its source gives two rules, and VS 2083 prints थकालीफालोपर्व on 21 August 2026, which neither gives (C687); still held after the sources of 2026-11-14 (C1652) |

### Rule, needs a form (12)

`festival-rule-language.md` §4 maps each to the form it needs, or says why none fits.

| key | name | नाम | community | note |
|---|---|---|---|---|
| `DEOPATAN_DESHODDHAR_PUJA` | Deopatan Deshoddhar Puja | देवपाटन देशोद्धार पूजा |  | shipped published-only: Phalguna's dark 12th by the share of the daylight's first four muhurtas in NEPAL_PANCHANGA, 6 of 7 printed days (C1660, C2357) |
| `GAI_TIHAR` | Gai Tihar | गाई तिहार |  | held: no source gives every verified day (C1661) |
| `KRISHNA_RATH_JATRA` | Krishna Rath Jatra | कृष्ण रथ जात्रा |  | held: no source gives every verified day (C1662) |
| `MAJHI_LADI_PUJA` | Majhi Ladi Puja | माझी लदी पूजा | Majhi | held: no source gives every verified day (C1665) |
| `MATSYA_DARSHAN` | Matsya Darshan | मत्स्य दर्शन |  | held: no source gives every verified day (C1655) |
| `NALA_MACHHINDRANATH_SNAN` | Nala Machhindranath Snan | नाला मच्छिन्द्रनाथ स्नान | Newar | shipped: Phalguna's dark 1st at sunrise in NEPAL_PANCHANGA, as three committee editions print it (C1658, C2353) |
| `PASHUPATINATH_CHHAYA_DARSHAN` | Pashupatinath Chhaya Darshan | पशुपतिनाथ छाया दर्शन |  | shipped: Magha's bright 14th at sunrise in NEPAL_PANCHANGA, a kshaya 14th on the day it runs in, as VS 2082 prints 31 January 2026 (C1656, C2347) |
| `PHARPING_HARISHANKAR_JATRA` | Pharping Harishankar Jatra | फर्पिङ हरिशङ्कर जात्रा |  | shipped published-only: on `DWADASHI_SHRADDHA`'s day in NEPAL_PANCHANGA, as both committee editions print it, 4 of 8 printed days (C1659, C2354) |
| `RADHA_KRISHNA_RATH_JATRA` | Radha Krishna Rath Jatra | राधाकृष्ण रथ जात्रा |  | held: no source gives every verified day (C1663) |
| `RAMANUJACHARYA_JAYANTI` | Ramanujacharya Jayanti | रामानुजाचार्य जयन्ती |  | held: no source gives every verified day (C1654) |
| `RATO_MACHHINDRANATH_SNAN` | Rato Machhindranath Snan | रातो मच्छिन्द्रनाथ स्नान | Newar | shipped published-only: Chaitra's dark 1st at sunrise, the later of two, in NEPAL_PANCHANGA, as VS 2082 prints it, 4 of 6 printed days (C1657, C2355) |
| `VISHNU_BAIKUNTHA_CHATURDASHI` | Vishnu Baikuntha Chaturdashi | विष्णु बैकुण्ठ चतुर्दशी |  | held: no source gives every verified day (C1664) |

### Solar (26)

A day of the solar month (C619), a `civilDate` in the Bikram Sambat calendar (`festival-rule-language.md` §3.6). 20 of the 26 are shipped as dated days of `NEPAL_PANCHANGA`, each printed on that day in both of the committee's editions, read with the row's continuation letters followed, and on every day a patro printed in Nepal gives it. Bhumiraj and the Bhumi puja are not a date at all but the Sun's entry into Ardra, and ship in the same pack on that form (`sunEnters`, C696), so 22 of the 26 ship. `YOSIN_UTTHAN` ships too, on the Bikram Sambat year's last day, which VS 2083 alone prints and the press reports kept (C1650), and Bode's tongue-piercing and Thimi's Sindoor jatra on Baisakh 2, which neither edition prints and the press reports kept every year (C1800), so 25 ship; the note says why each other is not.

| key | name | नाम | community | note |
|---|---|---|---|---|
| `BHAKTAPUR_BRAHMAYANI_JATRA` | Bhaktapur Brahmayani Jatra | भक्तपुर ब्रह्मायणी जात्रा | Newar | shipped: a dated day in NEPAL_PANCHANGA, Baisakh 3 |
| `BHAKTAPUR_CHHUMA_GANESH_JATRA` | Bhaktapur Chhuma Ganesh Jatra | भक्तपुर छुमा गणेश जात्रा | Newar | shipped: a dated day in NEPAL_PANCHANGA, Baisakh 4 |
| `BHAKTAPUR_MAHAKALI_MAHALAXMI_JATRA` | Bhaktapur Mahakali Mahalaxmi Jatra | भक्तपुर महाकाली महालक्ष्मी जात्रा | Newar | shipped: a dated day in NEPAL_PANCHANGA, Baisakh 2 |
| `BHUMIRAJ` | Bhumiraj | भूमिरज |  | shipped: `sunEnters` Ardra in NEPAL_PANCHANGA, the civil day of the Sun's entry, which both editions print in the side column beside the row (C696) |
| `BHUMI_PUJA` | Bhumi Puja | भूमि पूजा |  | shipped: `sunEnters` Ardra with `days` 3 in NEPAL_PANCHANGA, both editions' printed day (C696) |
| `BISKET_JATRA_BEGINS` | Bisket Jatra Begins | बिस्केट जात्रा आरम्भ | Newar | shipped: a dated day in NEPAL_PANCHANGA, Chaitra's fourth-last day |
| `BISKET_JATRA_ENDS` | Bisket Jatra Ends | बिस्केट जात्रा समाप्ति | Newar | shipped: a dated day in NEPAL_PANCHANGA, Baisakh 5 |
| `BODE_JIBRO_CHHEDNE_JATRA` | Bode Jibro Chhedne Jatra | बोडे जिब्रो छेड्ने जात्रा | Newar | shipped: a dated day in NEPAL_PANCHANGA, Baisakh 2, which neither edition prints; Kantipur (VS 2079 Chaitra 25, VS 2083 Baisakh 2) reports it kept "प्रत्येक वैशाख २" (C1800) |
| `DEVGHAT_MAKAR_SNAN` | Devghat Makar Snan | देवघाट मकर स्नान |  | shipped: a dated day in NEPAL_PANCHANGA, Magh 1 |
| `GURIYA_PARVA` | Guriya Parva | गुरिया पर्व | Tharu | shipped: a dated day in NEPAL_PANCHANGA, Shrawan 1; the second day the calendars print is the western Tarai's Gurhi, shipped as `GURHI_PARVA` on Nag panchami (C621, C1653, C2349) |
| `KANDAKARAK_PUJA` | Kandakarak Puja | कण्डारक पूजा |  | shipped: a dated day in NEPAL_PANCHANGA, Shrawan 1 |
| `KHEER_KHANE_DIN` | Kheer Khane Din | खीर खाने दिन |  | shipped: a dated day in NEPAL_PANCHANGA, Shrawan 15 |
| `KIRTIPUR_BAGH_BHAIRAV_JATRA` | Kirtipur Bagh Bhairav Jatra | कीर्तिपुर बाघभैरव जात्रा | Newar | shipped: a dated day in NEPAL_PANCHANGA, Bhadra 1 |
| `MAGHE_SANKRANTI` | Maghe Sankranti | माघे सङ्क्रान्ति |  | shipped as `MAKARA_SANKRANTI` in NEPAL_PANCHANGA, whose Nepal names lead with it (C2312) |
| `MAGHI_THARU` | Maghi (Tharu) | माघी | Tharu | shipped: a dated day in NEPAL_PANCHANGA, Magh 1 |
| `MAKAR_SNAN` | Makar Snan | मकर स्नान |  | shipped: a dated day in NEPAL_PANCHANGA, Magh 1 |
| `NEPALI_NEW_YEAR` | Nepali New Year | नव वर्ष |  | shipped as `MESHA_SANKRANTI` in NEPAL_PANCHANGA |
| `SINDOOR_JATRA` | Sindoor Jatra | सिन्दूर जात्रा | Newar | shipped: a dated day in NEPAL_PANCHANGA, Baisakh 2, which neither edition prints; Kantipur (VS 2083 Baisakh 2) reports it kept on Baisakh 2 in Thimi (C1800) |
| `SIRUWA` | Siruwa | सिरुवा पर्व | Maithil, Tharu and Rajbanshi | not printed in either edition |
| `TAMU_LHOSAR` | Tamu Lhosar | तमु ल्होसार | Gurung | shipped: a dated day in NEPAL_PANCHANGA, Poush 15 |
| `THIMI_BALKUMARI_JATRA` | Thimi Balkumari Jatra | ठिमी बालकुमारी जात्रा | Newar | shipped: a dated day in NEPAL_PANCHANGA, Baisakh 2 |
| `TOKHA_CHANDESHWARI_JATRA` | Tokha Chandeshwari Jatra | टोखा चण्डेश्वरी जात्रा | Newar | shipped: a dated day in NEPAL_PANCHANGA, Baisakh 2 |
| `TOKHA_SAPAN_TIRTHA_SNAN` | Tokha Sapan Tirtha Snan | टोखा सपनतीर्थ स्नान |  | shipped: a dated day in NEPAL_PANCHANGA, Baisakh 1 |
| `VISHWAKARMA_PUJA` | Vishwakarma Puja | विश्वकर्मा पूजा |  | shipped: a dated day in NEPAL_PANCHANGA, Asoj 1 |
| `YOSIN_PATAN` | Yosin Patan | योसिं पतन | Newar | shipped: a dated day in NEPAL_PANCHANGA, Baisakh 1 |
| `YOSIN_UTTHAN` | Yosin Utthan | योसिं उत्थान | Newar | shipped: a dated day in NEPAL_PANCHANGA, Chaitra's last day, as VS 2083 prints it (VS 2082 prints no day) and Onlinekhabar (VS 2074) and Kantipur (VS 2083) report the pole raised; a patro printed in Nepal has Baisakh 1, the felling's day, until VS 2079 (C1650) |

### Community (5)

No rule is in hand; the community sets the day.

| key | name | नाम | community | note |
|---|---|---|---|---|
| `BABA_GANINATH_JAYANTI` | Baba Ganinath Jayanti | बाबा गणिनाथ जयन्ती | Kanu (Madhesh) |  |
| `BHOTO_JATRA` | Bhoto Jatra | भोटो जात्रा | Newar |  |
| `DISHI_PUJA` | Dishi Puja | दिशी पूजा | Newar |  |
| `DURA_MHAIPRU_NAKUMA` | Dura Mhaipru Nakuma | दुरा म्हैप्रु नकुमा |  |  |
| `THAKALI_TORANLA_PARVA` | Thakali Toranla Parva | थकाली तोरन्ला पर्व | Thakali |  |

### Published only (5)

An authority announces the day.

| key | name | नाम | community | note |
|---|---|---|---|---|
| `BARAHAKSHETRA_MELA` | Barahakshetra Mela | वराहक्षेत्र मेला |  |  |
| `EID_AL_ADHA` | Eid al-Adha | बकर ईद | Muslim | shipped: a dated day in NEPAL_PANCHANGA, 10 Dhu al-Hijja of HIJRI_SIGHTED |
| `EID_AL_FITR` | Eid al-Fitr | ईद उल फित्र | Muslim | shipped: a dated day in NEPAL_PANCHANGA, 1 Shawwal of HIJRI_SIGHTED |
| `MAWLID` | Mawlid | मोहम्मद जयन्ती | Muslim |  |
| `MUKTAK_DIWAS` | Muktak Diwas | मुक्तक दिवस |  |  |

### Fixed civil (165)

A date in the Bikram Sambat or the Gregorian calendar, fixed by law or by the body that keeps it. These are listed by key and English name only.

185 of them ship as dated days in `NEPAL_PANCHANGA`, 38 on a Bikram Sambat date and 147 on a Gregorian one, six of those on a weekday of the month. 41 were searched for on every page of both editions of the committee's print, and ship only where both editions print them on the same date and every day a patro printed in Nepal verified for them agrees. The six national days came first (`LOKTANTRA_DIWAS`, `CONSTITUTION_DAY`, `PRITHVI_JAYANTI`, `EARTHQUAKE_SAFETY_DAY`, `MARTYRS_DAY`, `DEMOCRACY_DAY`); the other 35 are listed with their pages in `crates/panchanga/src/festival/dated.rs` (`SOLAR_DAYS`, `GREGORIAN_DAYS`), and `crates/sdk/tests/festival.rs` holds each to the Gregorian day both editions print.

Four are printed and still not shipped, because no one date holds:
- `PENSION_DAY`: Bhadra 17 in both editions; the verified day for VS 2082 is Bhadra 27.
- `WORLD_SOIL_CONSERVATION_DAY`: 8 August in both editions; the verified days include 7 and 9 August.
- `RASTRIYA_DHARMA_SABHA_DIWAS`: Bhadra 11 in VS 2082 and Bhadra 29 in VS 2083, beside Teej.
- `SWAMI_PARAMANANDA_MEMORIAL_DAY`: Poush 27 in VS 2082 and Magh 16 in VS 2083.

`SAGARMATHA_DAY` and `INTERNATIONAL_DAY_OF_YOGA` are printed in VS 2083 only, and `SWAMI_SHASHIDHAR_JAYANTI` in VS 2082 only, twice (Baisakh 3 and Chaitra 22), so it follows a tithi. The other 116 are not printed in either edition; a pack of the organisations' own dates would ship them on another source.

28 more ship on a source other than the print, each read before it went into its rule and each agreeing with every day a patro printed in Nepal verified for it (`KEPT_DAYS` and `UN_DAYS` in `dated.rs`; `crates/sdk/tests/festival.rs` holds each to its VS 2082 and 2083 days):
- `GEN_Z_MARTYRS_DAY` on Bhadra 23, from the Ministry of Home Affairs' notice for VS 2083 (§8 ग, a day kept nationally with offices open; C1600).
- Seven national days on a Bikram Sambat date, on their keepers' practice as the press reports it (rank 3, C1601): `BP_SMRITI_DIWAS` (Shrawan 6), `KAMAIYA_MUKTI_DIWAS` (Shrawan 2), `MADAN_ASHRIT_SMRITI_DIWAS` (Jestha 3), `NATIONAL_RECONCILIATION_DAY` (Poush 16), `NATIONAL_SCIENCE_DAY` (Asoj 1), `NATIONAL_TEA_DAY` (Baisakh 15) and `NEPAL_NURSING_DAY` (Magh 15).
- Twenty of the UN's international days on the date the UN's list gives (C1602), `INTERNATIONAL_DAY_OF_YOGA` among them.

56 more ship on a Gregorian date, each source opened again on 2026-11-14 (`MORE_UN_DAYS` and `ORGANISERS_DAYS` in `dated.rs`; `crates/sdk/tests/festival.rs` holds each to its VS 2082 and 2083 days):
- The UN list's other forty international days on the list's dates (C1700). `WORLD_REMEMBRANCE_AND_RECONCILIATION_DAY` is 8 May, the list's date, and gives 2 of the patro's 4 verified days: resolution 59/26 names 8 and 9 May, and the patro keeps both (C1702).
- Sixteen days other bodies keep, on the date each keeper's own page gives (rank 2, C1701): `INTERNATIONAL_CUSTOMS_DAY`, `WORLD_CANCER_DAY`, `INTERNATIONAL_CHILDHOOD_CANCER_DAY`, `WORLD_CONSUMER_RIGHTS_DAY`, `WORLD_ORAL_HEALTH_DAY`, `WORLD_THEATRE_DAY`, `INTERNATIONAL_DANCE_DAY`, `INTERNATIONAL_NURSES_DAY`, `INTERNATIONAL_DAY_OF_ACTION_FOR_WOMEN_S_HEALTH`, `WORLD_MUSIC_DAY`, `WORLD_PHYSIOTHERAPY_DAY`, `WORLD_ALZHEIMER_S_DAY`, `WORLD_RABIES_DAY`, `WORLD_HEART_DAY`, `WORLD_ANIMAL_DAY` and `GLOBAL_HANDWASHING_DAY`.

27 more ship the same way (`MORE_KEPT_DAYS`, `KEPT_GREGORIAN_DAYS` and `KEPT_WEEKDAYS` in `dated.rs`), each source opened on 2026-11-14:
- Nine on a Bikram Sambat date, on their keepers' practice as the press reports it (rank 3, C1800): `NATIONAL_MAGAR_DAY` (Falgun 15), `PASANG_LHAMU_SMRITI_DIWAS` (Baisakh 10), `SOCIAL_SERVICE_DAY` (Asoj 6), `NATIONAL_BHAKKA_DAY` (Poush 29), `NATIONAL_FLAG_DAY` (Poush 1), `NATIONAL_YOGA_DAY` (Magh 1), `NATIONAL_JOURNALISM_DAY` (Baisakh 24, recognised VS 2073), `NATIONAL_FILM_DAY` (Asoj 15, decided VS 2082; the rule answers every year, C1801) and `LANGUAGE_DAY` (Baisakh 24, Bagmati Province's, `GAZETTED` in `NP-P3` by the province's notice, C1802).
- Thirteen on the Gregorian date their keeping body names (C1803): `WORLD_HERITAGE_DAY`, `WORLD_HYPERTENSION_DAY`, `SAGARMATHA_DAY`, `INTERNATIONAL_OLYMPIC_DAY`, `WORLD_PHARMACISTS_DAY`, `NON_RESIDENT_NEPALI_DAY`, `WORLD_STANDARDS_DAY`, `WORLD_RADIOGRAPHY_DAY`, `WORLD_FREEDOM_DAY`, `INTERNATIONAL_STUDENTS_DAY`, `PI_DAY`, and `NATIONAL_DRESS_DAY` and `NATIONAL_TOPI_DAY`, one day of 1 January under two names.
- Two customs no body keeps, on the press's report of them kept in Nepal (C1804): `VALENTINE_S_DAY` and `APRIL_FOOLS_DAY`.
- Three on a weekday of a Gregorian month, as their organisers state it (C1805): `WORLD_FIRST_AID_DAY` (September's second Saturday), `WORLD_SMILE_DAY` (October's first Friday) and `WORLD_SIGHT_DAY` (October's second Thursday).

One more ships in `MORE_KEPT_DAYS` beside them: `CHHONAM` on Bhadra 22, the day the Nepal Chepang Sangh has held its collective Chonam every year since VS 2063, and Bagmati Province's public holiday in Chitwan, Makwanpur and Dhading since its cabinet's decision of Chaitra 9, VS 2081 (Kantipur, rank 3, C2428). The committee's `CHONAM_PARVA` on Bhadra's full moon stays as the print has it; both are the Chepang's (`REGIONAL_ETHNIC`).

17 more ship from SR-145's coverage read of Nepal's calendars (C2345; `LISTED_UN_DAYS`, `KEEPERS_DAYS` and `KEEPERS_WEEKDAYS` in `dated.rs`, each source read 2026-11-23, and `COVERAGE_DAYS` in `crates/sdk/tests/festival.rs`):
- Thirteen of the UN's international days on its list's dates: `WORLD_DAY_FOR_SAFETY_AND_HEALTH_AT_WORK`, `INTERNATIONAL_DAY_OF_INNOCENT_CHILDREN_VICTIMS_OF_AGGRESSION`, `WORLD_ELDER_ABUSE_AWARENESS_DAY`, `INTERNATIONAL_DAY_FOR_THE_ELIMINATION_OF_SEXUAL_VIOLENCE_IN_CONFLICT`, `WORLD_YOUTH_SKILLS_DAY`, `WORLD_HEPATITIS_DAY`, `WORLD_DAY_AGAINST_TRAFFICKING_IN_PERSONS`, `WORLD_BREASTFEEDING_WEEK` (its first day), `INTERNATIONAL_DAY_AGAINST_NUCLEAR_TESTS`, `INTERNATIONAL_DAY_OF_THE_VICTIMS_OF_ENFORCED_DISAPPEARANCES`, `INTERNATIONAL_DAY_FOR_THE_PRESERVATION_OF_THE_OZONE_LAYER`, `INTERNATIONAL_DAY_FOR_UNIVERSAL_ACCESS_TO_INFORMATION` and `INTERNATIONAL_DAY_OF_NEUTRALITY`.
- Two on their keepers' dates: `GLOBAL_TIGER_DAY` (29 July) and `WORLD_SUICIDE_PREVENTION_DAY` (10 September).
- Two on a weekday of the month: `WORLD_LEPROSY_DAY` (January's last Sunday) and `INTERNATIONAL_DAY_OF_COOPERATIVES` (July's first Saturday).

16 more ship from the same read (C2346, the same tables, each source read 2026-11-23):
- Nine of the UN's international days on its list's dates: `INTERNATIONAL_DAY_OF_WOMEN_AND_GIRLS_IN_SCIENCE`, `ZERO_DISCRIMINATION_DAY`, `WORLD_WILDLIFE_DAY`, `WORLD_POETRY_DAY`, `INTERNATIONAL_DAY_OF_HUMAN_SPACE_FLIGHT`, `WORLD_IMMUNIZATION_WEEK` (its first day), `INTERNATIONAL_DAY_OF_FAMILY_REMITTANCES`, `WORLD_PATIENT_SAFETY_DAY` and `WORLD_MEDITATION_DAY`.
- Six on their keepers' dates: `WORLD_NGO_DAY` (27 February), `INTERNATIONAL_TRANSGENDER_DAY_OF_VISIBILITY` (31 March), `WORLD_ART_DAY` (15 April, UNESCO), `INTERSEX_AWARENESS_DAY` (26 October), `WORLD_SCIENCE_DAY_FOR_PEACE_AND_DEVELOPMENT` (10 November, UNESCO) and `WORLD_PNEUMONIA_DAY` (12 November).
- One on a weekday of the month: `WORLD_PHILOSOPHY_DAY` (November's third Thursday, UNESCO).

The other unprinted days wait for a source of their own (C1603): Safer Internet day's kept Tuesdays fit no `civilWeekday` (C1806), and Earthquake memorial, Forest users', Siddhicharan's and UNESCO day lack a source that dates them (C1807 to C1810).

One more ships in `KEEPERS_DAYS`: `WORLD_PHOTOGRAPHY_DAY` on 19 August, the date worldphotographyday.com gives for its next edition (read 2026-12-01, rank 3, the site naming no organiser), and the day all three calendars published in Nepal print it in the years checked, as the consumer keeps it (C2443, which closes C1811).

Two more ship from the last sourced names of that read (#538, each source read 2026-12-22): `PEOPLE_S_WAR_DAY` in `MORE_KEPT_DAYS` on Falgun 1, the day the CPN (Maoist Centre) marks, whose public holiday the Supreme Court annulled on 29 December 2023 (C2449), and `INTERNATIONAL_DIGNIFIED_MENSTRUATION_DAY` in `KEEPERS_DAYS` on 8 December, the date its founding coalition gives (C2450). Neither is a holiday.

`GURU_GOBIND_SINGH_JAYANTI` ships in `KEEPERS_DAYS` on 5 January, 23 Poh of the original Nanakshahi calendar (2003), the day the committee prints in both editions (Poush 21) and all three calendars published in Nepal print in the years checked; the consumer's two days on 4 and 6 January, which kept it out, are its own (C2444). Nepal's group is Sikh, `RELIGIOUS_CULTURAL`: no notice gives it a holiday.

| key | name |
|---|---|
| `APRIL_FOOLS_DAY` | April Fools' Day |
| `ARANIKO_MEMORIAL_DAY` | Araniko Memorial Day |
| `BHANU_JAYANTI` | Bhanu Jayanti |
| `BP_SMRITI_DIWAS` | BP Smriti Diwas |
| `CASTE_BASED_DISCRIMINATION_AND_UNTOUCHABILITY_ELIMINATION_DAY` | Caste-based Discrimination and Untouchability Elimination Day |
| `CHHANDA_DIWAS` | Chhanda Diwas |
| `CHRISTMAS` | Christmas |
| `CIVIL_SERVICE_DAY` | Civil Service Day |
| `CONSTITUTION_DAY` | Constitution Day |
| `DEMOCRACY_DAY` | Democracy Day |
| `EARTHQUAKE_MEMORIAL_DAY` | Earthquake Memorial Day |
| `EARTHQUAKE_SAFETY_DAY` | Earthquake Safety Day |
| `EARTH_DAY` | Earth Day |
| `ELECTION_DAY` | Election Day |
| `FALGUNANDA_JAYANTI` | Falgunanda Jayanti |
| `FOREST_USERS_DAY` | Forest Users' Day |
| `GEN_Z_MARTYRS_DAY` | Gen Z Martyrs' Day |
| `GLOBAL_DAY_OF_PARENTS` | Global Day of Parents |
| `GLOBAL_HANDWASHING_DAY` | Global Handwashing Day |
| `GURU_GOBIND_SINGH_JAYANTI` | Guru Gobind Singh Jayanti |
| `HUMAN_RIGHTS_DAY` | Human Rights Day |
| `INTERNATIONAL_ANTI_CORRUPTION_DAY` | International Anti-Corruption Day |
| `INTERNATIONAL_CHILDHOOD_CANCER_DAY` | International Childhood Cancer Day |
| `INTERNATIONAL_CIVIL_AVIATION_DAY` | International Civil Aviation Day |
| `INTERNATIONAL_CUSTOMS_DAY` | International Customs Day |
| `INTERNATIONAL_DANCE_DAY` | International Dance Day |
| `INTERNATIONAL_DAY_AGAINST_DRUG_ABUSE_AND_ILLICIT_TRAFFICKING` | International Day against Drug Abuse and Illicit Trafficking |
| `INTERNATIONAL_DAY_FOR_BIOLOGICAL_DIVERSITY` | International Day for Biological Diversity |
| `INTERNATIONAL_DAY_FOR_DISASTER_RISK_REDUCTION` | International Day for Disaster Risk Reduction |
| `INTERNATIONAL_DAY_FOR_THE_ABOLITION_OF_SLAVERY` | International Day for the Abolition of Slavery |
| `INTERNATIONAL_DAY_FOR_THE_ELIMINATION_OF_RACIAL_DISCRIMINATION` | International Day for the Elimination of Racial Discrimination |
| `INTERNATIONAL_DAY_FOR_THE_ELIMINATION_OF_VIOLENCE_AGAINST_WOMEN` | International Day for the Elimination of Violence against Women |
| `INTERNATIONAL_DAY_FOR_THE_ERADICATION_OF_POVERTY` | International Day for the Eradication of Poverty |
| `INTERNATIONAL_DAY_FOR_THE_TOTAL_ELIMINATION_OF_NUCLEAR_WEAPONS` | International Day for the Total Elimination of Nuclear Weapons |
| `INTERNATIONAL_DAY_FOR_TOLERANCE` | International Day for Tolerance |
| `INTERNATIONAL_DAY_OF_ACTION_FOR_WOMEN_S_HEALTH` | International Day of Action for Women's Health |
| `INTERNATIONAL_DAY_OF_EDUCATION` | International Day of Education |
| `INTERNATIONAL_DAY_OF_FAMILIES` | International Day of Families |
| `INTERNATIONAL_DAY_OF_HAPPINESS` | International Day of Happiness |
| `INTERNATIONAL_DAY_OF_NON_VIOLENCE` | International Day of Non-Violence |
| `INTERNATIONAL_DAY_OF_OLDER_PERSONS` | International Day of Older Persons |
| `INTERNATIONAL_DAY_OF_PEACE` | International Day of Peace |
| `INTERNATIONAL_DAY_OF_PERSONS_WITH_DISABILITIES` | International Day of Persons with Disabilities |
| `INTERNATIONAL_DAY_OF_RURAL_WOMEN` | International Day of Rural Women |
| `INTERNATIONAL_DAY_OF_SIGN_LANGUAGES` | International Day of Sign Languages |
| `INTERNATIONAL_DAY_OF_SPORT_FOR_DEVELOPMENT_AND_PEACE` | International Day of Sport for Development and Peace |
| `INTERNATIONAL_DAY_OF_THE_WORLD_S_INDIGENOUS_PEOPLES` | International Day of the World's Indigenous Peoples |
| `INTERNATIONAL_DAY_OF_UNITED_NATIONS_PEACEKEEPERS` | International Day of United Nations Peacekeepers |
| `INTERNATIONAL_DAY_OF_YOGA` | International Day of Yoga |
| `INTERNATIONAL_LABOUR_DAY` | International Labour Day |
| `INTERNATIONAL_LITERACY_DAY` | International Literacy Day |
| `INTERNATIONAL_MIGRANTS_DAY` | International Migrants Day |
| `INTERNATIONAL_MOTHER_LANGUAGE_DAY` | International Mother Language Day |
| `INTERNATIONAL_MOUNTAIN_DAY` | International Mountain Day |
| `INTERNATIONAL_NURSES_DAY` | International Nurses Day |
| `INTERNATIONAL_OLYMPIC_DAY` | International Olympic Day |
| `INTERNATIONAL_SPORTS_JOURNALISTS_DAY` | International Sports Journalists Day |
| `INTERNATIONAL_STUDENTS_DAY` | International Students' Day |
| `INTERNATIONAL_VOLUNTEER_DAY` | International Volunteer Day |
| `INTERNATIONAL_WELLNESS_DAY` | International Wellness Day |
| `INTERNATIONAL_WOMEN_S_DAY` | International Women's Day |
| `INTERNATIONAL_YOUTH_DAY` | International Youth Day |
| `JANA_YUDDHA_DIWAS` | Jana Yuddha Diwas |
| `KAMAIYA_MUKTI_DIWAS` | Kamaiya Mukti Diwas |
| `KIRAT_SAMAJ_SUDHAR_DIWAS` | Kirat Samaj Sudhar Diwas |
| `LANGUAGE_DAY` | Language Day |
| `LAW_DAY` | Law Day |
| `LEKHNATH_PAUDYAL_JAYANTI` | Lekhnath Paudyal Jayanti |
| `LOKTANTRA_DIWAS` | Loktantra Diwas |
| `MADAN_ASHRIT_SMRITI_DIWAS` | Madan-Ashrit Smriti Diwas |
| `MARTYRS_DAY` | Martyrs' Day |
| `MICRO_SMALL_AND_MEDIUM_SIZED_ENTERPRISES_DAY` | Micro-, Small and Medium-sized Enterprises Day |
| `NATIONAL_BHAKKA_DAY` | National Bhakka Day |
| `NATIONAL_CHILDREN_S_DAY` | National Children's Day |
| `NATIONAL_DAY_AGAINST_HUMAN_TRAFFICKING` | National Day Against Human Trafficking |
| `NATIONAL_DRESS_DAY` | National Dress Day |
| `NATIONAL_FILM_DAY` | National Film Day |
| `NATIONAL_FLAG_DAY` | National Flag Day |
| `NATIONAL_JOURNALISM_DAY` | National Journalism Day |
| `NATIONAL_MAGAR_DAY` | National Magar Day |
| `NATIONAL_PADDY_DAY` | National Paddy Day |
| `NATIONAL_RECONCILIATION_DAY` | National Reconciliation Day |
| `NATIONAL_SCIENCE_DAY` | National Science Day |
| `NATIONAL_TEA_DAY` | National Tea Day |
| `NATIONAL_TOPI_DAY` | National Topi Day |
| `NATIONAL_YOGA_DAY` | National Yoga Day |
| `NEPAL_NURSING_DAY` | Nepal Nursing Day |
| `NEW_YEAR_S_DAY_AD` | New Year's Day (AD) |
| `NON_RESIDENT_NEPALI_DAY` | Non-Resident Nepali Day |
| `PASANG_LHAMU_SMRITI_DIWAS` | Pasang Lhamu Smriti Diwas |
| `PENSION_DAY` | Pension Day |
| `PI_DAY` | Pi Day |
| `PRITHVI_JAYANTI` | Prithvi Jayanti |
| `RASTRIYA_DHARMA_SABHA_DIWAS` | Rastriya Dharma Sabha Diwas |
| `REPUBLIC_DAY` | Republic Day |
| `SAFER_INTERNET_DAY` | Safer Internet Day |
| `SAGARMATHA_DAY` | Sagarmatha Day |
| `SIDDHICHARAN_SHRESTHA_JAYANTI` | Siddhicharan Shrestha Jayanti |
| `SOCIAL_SERVICE_DAY` | Social Service Day |
| `SWAMI_PARAMANANDA_MEMORIAL_DAY` | Swami Paramananda Memorial Day |
| `SWAMI_SHASHIDHAR_JAYANTI` | Swami Shashidhar Jayanti |
| `UNESCO_DAY` | UNESCO Day |
| `UNITED_NATIONS_DAY` | United Nations Day |
| `VALENTINE_S_DAY` | Valentine's Day |
| `VASTU_DIWAS` | Vastu Diwas |
| `WORLD_AIDS_DAY` | World AIDS Day |
| `WORLD_ALZHEIMER_S_DAY` | World Alzheimer's Day |
| `WORLD_ANIMAL_DAY` | World Animal Day |
| `WORLD_AUTISM_AWARENESS_DAY` | World Autism Awareness Day |
| `WORLD_BEE_DAY` | World Bee Day |
| `WORLD_BICYCLE_DAY` | World Bicycle Day |
| `WORLD_BLOOD_DONOR_DAY` | World Blood Donor Day |
| `WORLD_BOOK_AND_COPYRIGHT_DAY` | World Book and Copyright Day |
| `WORLD_CANCER_DAY` | World Cancer Day |
| `WORLD_CHILDREN_S_DAY` | World Children's Day |
| `WORLD_CITIES_DAY` | World Cities Day |
| `WORLD_CONSUMER_RIGHTS_DAY` | World Consumer Rights Day |
| `WORLD_CULTURE_DAY` | World Culture Day |
| `WORLD_DAY_AGAINST_CHILD_LABOUR` | World Day Against Child Labour |
| `WORLD_DAY_OF_SOCIAL_JUSTICE` | World Day of Social Justice |
| `WORLD_DAY_TO_COMBAT_DESERTIFICATION_AND_DROUGHT` | World Day to Combat Desertification and Drought |
| `WORLD_DEVELOPMENT_INFORMATION_DAY` | World Development Information Day |
| `WORLD_DIABETES_DAY` | World Diabetes Day |
| `WORLD_ENVIRONMENT_DAY` | World Environment Day |
| `WORLD_FIRST_AID_DAY` | World First Aid Day |
| `WORLD_FOOD_DAY` | World Food Day |
| `WORLD_FREEDOM_DAY` | World Freedom Day |
| `WORLD_HEALTH_DAY` | World Health Day |
| `WORLD_HEART_DAY` | World Heart Day |
| `WORLD_HERITAGE_DAY` | World Heritage Day |
| `WORLD_HYPERTENSION_DAY` | World Hypertension Day |
| `WORLD_INTELLECTUAL_PROPERTY_DAY` | World Intellectual Property Day |
| `WORLD_MALARIA_DAY` | World Malaria Day |
| `WORLD_MENTAL_HEALTH_DAY` | World Mental Health Day |
| `WORLD_METEOROLOGICAL_DAY` | World Meteorological Day |
| `WORLD_MUSIC_DAY` | World Music Day |
| `WORLD_NO_TOBACCO_DAY` | World No Tobacco Day |
| `WORLD_OCEANS_DAY` | World Oceans Day |
| `WORLD_ORAL_HEALTH_DAY` | World Oral Health Day |
| `WORLD_PHARMACISTS_DAY` | World Pharmacists Day |
| `WORLD_PHOTOGRAPHY_DAY` | World Photography Day |
| `WORLD_PHYSIOTHERAPY_DAY` | World Physiotherapy Day |
| `WORLD_POPULATION_DAY` | World Population Day |
| `WORLD_POST_DAY` | World Post Day |
| `WORLD_PRESS_FREEDOM_DAY` | World Press Freedom Day |
| `WORLD_RABIES_DAY` | World Rabies Day |
| `WORLD_RADIOGRAPHY_DAY` | World Radiography Day |
| `WORLD_RADIO_DAY` | World Radio Day |
| `WORLD_RED_CROSS_DAY` | World Red Cross Day |
| `WORLD_REFUGEE_DAY` | World Refugee Day |
| `WORLD_REMEMBRANCE_AND_RECONCILIATION_DAY` | World Remembrance and Reconciliation Day |
| `WORLD_SIGHT_DAY` | World Sight Day |
| `WORLD_SMILE_DAY` | World Smile Day |
| `WORLD_SOIL_CONSERVATION_DAY` | World Soil Conservation Day |
| `WORLD_SOIL_DAY` | World Soil Day |
| `WORLD_STANDARDS_DAY` | World Standards Day |
| `WORLD_TEACHERS_DAY` | World Teachers' Day |
| `WORLD_TELECOMMUNICATION_AND_INFORMATION_SOCIETY_DAY` | World Telecommunication and Information Society Day |
| `WORLD_TELEVISION_DAY` | World Television Day |
| `WORLD_THEATRE_DAY` | World Theatre Day |
| `WORLD_TOILET_DAY` | World Toilet Day |
| `WORLD_TOURISM_DAY` | World Tourism Day |
| `WORLD_TUBERCULOSIS_DAY` | World Tuberculosis Day |
| `WORLD_WATER_DAY` | World Water Day |
| `WORLD_WETLANDS_DAY` | World Wetlands Day |

## 4. Communities

The festivals one community keeps, by community. A festival may count in
more than one class above; this table counts it once.

| community | festivals |
|---|---:|
| Newar | 83 |
| Kirat | 4 |
| Muslim | 3 |
| Tharu | 3 |
| Buddhist | 2 |
| Sikh | 2 |
| Thakali | 2 |
| Chepang | 1 |
| Christian | 1 |
| Gurung | 1 |
| Jain | 1 |
| Kanu (Madhesh) | 1 |
| Magar | 1 |
| Maithil and Bhojpuri | 1 |
| Maithil, Tharu and Rajbanshi | 1 |
| Majhi | 1 |
| Sherpa | 1 |
| Tamang | 1 |
| Tharu and Maithil | 1 |

The Newar festivals are named by the words their names carry (charhe,
punhi, jatra in the valley's towns, and the Newar names of the year's
rites). A Newar festival whose name carries none of them is left blank.
Most Newar festivals are lunar and are reckoned like any other. The ones
that fit no rule are the charhe (C614).

## 5. The 97 names that are no festival

These names map to no festival in the consumer's list. Each is classed
here by its name, without the days the list gives it:

| class | what decides the day | names |
|---|---|---|
| none | a name the source left blank | 3 |
| computed, not a festival | the SDK's eclipse search | Khandagras Chandragrahan, Lunar Eclipse, Partial Lunar Eclipse during sunrise (Grastodit Khandagras Lunar Eclipse), khandagrash Solar Eclipse |
| fixed civil | an organisation's own date | Astrology Day, Establishment of Mahila Jyotis Sangh, Nepal Jyotish Parisad Anniversary, Religious Cultural Journalist Society Foundation Day, Spiritual Journalist Society Foundation Day, World Astrology Federation Foundation Day, World Hindu Federation Establishment Day |
| published only | a one-off event | 21 names: sports fixtures, film and theatre festivals, anniversaries, a contest, a gathering |
| published only | no rule in hand | Gorakhakali Pooja, Haalo Saro Garne, Halo Barne, Nishi Barne, Nisi Barne, Saubhagya Surpa Danam, Trijatalai Aadharya Dine, Tulasiko Bijaa  Ropne, Tulasipiye, Tulsi Ropan, Ya:si Mata Bigu |
| published only | set by the government each time | Dashain Holiday, Election Holiday, 2082, Elections 2082 for House of Representatives, Federal and Provincial Election 2079, Gen-Z Martyrs' Mourning Day, Local Election 2079, Public Holiday, Tihar Holiday |
| rule, needs a form | a tithi on a weekday (§3.5) | Bhaumastami, Budhashtami Barta, Mangal Chauthi Brata, Ravi Saptami Brat, Sombare Ausi |
| rule, needs a form | either paksha's 8th (§3.4) | Asthami Barta |
| rule, needs a form | pradosha on either paksha's 13th, and on a weekday (§3.4, §3.5) | Pradosh Brata, Shani Pradosh Brata, Som Pradosh Brata |
| rule, shipped | `PADMINI_EKADASHI`, the adhika month only (§3.7) | Padmini Ekadashi Brata |
| rule, needs a form | the moonrise of the dark 4th (§3.1) | Chandrodaya |
| rule, not yet shipped | a tithi (or nakshatra) of each month or of a named month, which the language holds today | Darsha Shraddha, Manwadi, SaraswatI avahan garne, Snan and Daan Ausi, Snandan Garne Ausi, Yamadip Danam |
| rule, shipped | the monthly full-moon fast | Purnima Brata |
| solar | a sankranti, or a custom of one | Applying oil and eating mango mujura, Applying oil and eating neem leaves, Asar Sankranti, Ashwin Sankranti, Baishakh Sankranti, Bhadra Sankranti, Chaitra Sankranti, Dakshinaya Start, Eating Neem's Leaves, Falgun Sankranti, Jeshta Sankranti, Kartik Sankranti, Luto Falne, Marga Sirsha Sankranti, Poush Sankranti, Shrawane Sankranti, Shree Suryako 1:57 baje mithuna ma jane, Taking an oil bath in the morning, Uttarayana Starts |

Two of these matter beyond their counts:

- The monthly fasts (pradosha, a tithi on a weekday, either paksha's 8th,
  the dark 4th's moonrise) are the commonest names here. They are what
  `festival-rule-language.md` §3.1, §3.4 and §3.5 are for.
- The twelve sankrantis are already found by the solar calendar's
  sankranti search. A festival kept on one needs only a rule that names
  it.

