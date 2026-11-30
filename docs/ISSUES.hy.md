# ASTROLABIU. առաջին տասը խնդիրները

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · **Հայերեն** · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Ստեղծեք դրանք GitHub-ում `scripts/create-issues.sh OWNER/REPO` հրամանով։ Խնդիրը վերցնելու համար մեկնաբանություն թողեք դրա տակ։

1. **Julian Day ↔ օրացույց՝ բացասական տարիներ և 1582 թ. անցումը, ավելի շատ թեստային վեկտորներ** — `good first issue`, `tests`, `area:time`
   Ընդլայնել `julian_day` / `calendar_date` թեստերը Meeus-ի մշակված օրինակներով և մ.թ.ա. ամսաթվերով։ Ընդունման չափանիշ՝ ≥ 20 վեկտոր, բոլորն անցնում են. փաստաթղթավորել պրոլեպտիկ կանոնները `docs/`-ում։

2. **ΔT = TT − UT բազմանդամ (Espenak–Meeus) −1999…3000-ի համար** — `help wanted`, `area:time`
   Իրականացնել `delta_t(year_fraction)`՝ հրապարակված կտոր առ կտոր բազմանդամներով, ստուգիչ արժեքների աղյուսակով և փաստաթղթավորված սխալի միջակայքով։

3. **Ժամանակային սանդղակներ՝ UTC, TAI, TT՝ նահանջ վայրկյանների աղյուսակով՝ որպես տվյալ** — `help wanted`, `data`, `area:time`
   Ավելացնել `time::scales` փոխարկումներով և `data/leap_seconds.csv` ֆայլ, որը բեռնվում է կոմպիլացիայի պահին (առանց ցանցի)։ Ներառել թեստ 2016-12-31-ի նահանջ վայրկյանի շուրջ։

4. **Արև՝ երևացող երկայնություն և թեքում (Meeus, գլ. 25, ցածր ճշտություն)** — `help wanted`, `area:sun`
   Իրականացնել ցածր ճշտության շարքը՝ նշված ճշտությամբ (≈0.01°)։ Ստուգել 5 հրապարակված արժեքների դեմ։

5. **Լուսին՝ երկայնություն/լայնություն կրճատված պարբերական անդամների շարքից (Meeus, գլ. 47)** — `help wanted`, `area:moon`
   Անդամների աղյուսակները դնել `data/`-ում որպես պարզ տեքստ և Rust-ը գեներացնել կառուցման պահին։ Ստուգել գրքի մշակված օրինակի դեմ։

6. **Լուսնի փուլեր՝ հաջորդ նորալուսինը/լիալուսինը/քառորդը (Meeus, գլ. 49)** — `good first issue`, `area:moon`
   Իրականացնել `next_phase(jd, Phase)`. թեստ՝ 2027-ի նորալուսինները՝ հրապարակված ալմանախի դեմ։

7. **Ծագում, մայրամուտ, անցում և աղջամուղջ տրված լայնության/երկայնության համար** — `help wanted`, `area:riseset`
   Արև և Լուսին. ներառել բեկման հաստատունը և բևեռային օրվա/գիշերվա դեպքերը։ Վերադարձնել `Option` ժամանակներ, երբեք չանել panic։

8. **Արևի խավարման հանգամանքներ՝ Բեսելյան տարրեր, մեծություն, տևողություն** — `help wanted`, `area:eclipse`
   Հաշվարկել տրված խավարման համար. ստուգել 2027 թ. օգոստոսի 2-ի լրիվ խավարման վրա՝ հրապարակված NASA/IMCCE թվերի դեմ (աղբյուրը նշել թեստում)։

9. **Օրացույցներ՝ մեկ PR յուրաքանչյուր օրացույցի համար (Julian, Hebrew, Islamic tabular, Persian, ISO week)** — `good first issue`, `area:calendars`
   Ստեղծել `calendars/<name>.rs`՝ `from_jd` / `to_jd`-ով և յուրաքանչյուրի համար ≥ 10 round-trip թեստով։ Ընտրեք մեկ օրացույց և նշեք issue-ում։

10. **`PlanetProvider` trait և WebAssembly կառուցում՝ ցուցադրական էջով** — `help wanted`, `area:wasm`
   Սահմանել trait-ը. տրամադրել ոչինչ չանող թեստային provider. կառուցել `wasm32-unknown-unknown`. ավելացնել ստատիկ էջ `docs/demo/`-ում, որը կանչում է `julian_day`։
