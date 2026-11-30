# ASTROLABIU — ilk on vazife

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · **Qırımtatarca** · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Olarnı GitHub'da `scripts/create-issues.sh OWNER/REPO` ile yarat. Üstüne aluv içün issue'ğa yorum yaz.

1. **Julian Day ↔ takvim: menfiy yıllar ve 1582 keçişi, daha çoq sınav vektorları** — `good first issue`, `tests`, `area:time`
   `julian_day` / `calendar_date` sınavlarını Meeus'nıñ işlengen nümuneleri ve BCE tarihleri ile genişlet. Qabul şartı: ≥ 20 vektor, barısı keçer; proleptik qaidelerni `docs/` içinde hüjjetle.

2. **ΔT = TT − UT polinomı (Espenak–Meeus) −1999…3000 içün** — `help wanted`, `area:time`
   `delta_t(year_fraction)` funktsiyasını neşir etilgen parça-parça polinomlardan icra et, tekşerüv deñerleri cedveli ve hüjjetlengen hata aralığı ile.

3. **Vaqıt şkalaları: UTC, TAI, TT, malümat olaraq sekund-sıçrav cedveli ile** — `help wanted`, `data`, `area:time`
   Çevirmeler ile `time::scales` ve derleme vaqtında yüklengen `data/leap_seconds.csv` dosyesini qoş (tarmaq yoq). 2016-12-31 sıçrav sekundı yanında bir sınav qoş.

4. **Küneş: körüngen uzunlıq ve meyil (Meeus ch. 25, aşağı doğrulıq)** — `help wanted`, `area:sun`
   Aşağı doğrulıqlı serini köstergen aqiqiylıq (≈0.01°) bilen icra et. 5 neşir etilgen deñerge qarşı tasdıqla.

5. **Ay: qısqartılğan devriy hadler serisinden uzunlıq/enlik (Meeus ch. 47)** — `help wanted`, `area:moon`
   Had cedvellerini `data/` içine oddiy metin olaraq qoy ve yığım vaqtında Rust yarat. Kitaptaki işlengen nümuneye qarşı tasdıqla.

6. **Ay fazaları: soñraki yañı/tolu/çeyrek ay (Meeus ch. 49)** — `good first issue`, `area:moon`
   `next_phase(jd, Phase)` icra et; sınav: 2027 yañı aylarını neşir etilgen almanaqqa qarşı.

7. **Enlik/uzunlıq içün doğuv, batuv, keçiv ve alacaqaranlıq** — `help wanted`, `area:riseset`
   Küneş ve Ay; refraktsiya sabitini ve qutup künü/gecesi allarını qoş. `Option` vaqıtlar qaytar, asla panic yapma.

8. **Küneş tutulması şartları: Bessel elementleri, büyüklik, devamlılıq** — `help wanted`, `area:eclipse`
   Berilgen tutulma içün esapla; 2027 senesi 2 avgust tolu tutulmasında neşir etilgen NASA/IMCCE deñerlerine qarşı tasdıqla (çeşmeni sınavda köster).

9. **Takvimler: er takvim içün bir PR (Julian, İbrani, İslâm tablisaviy, Fars, ISO afta)** — `good first issue`, `area:calendars`
   `from_jd` / `to_jd` ve er biri içün ≥ 10 round-trip sınavı ile `calendars/<name>.rs` yarat. Bir takvimni sayla ve issue'da ayt.

10. **`PlanetProvider` trait'i ve demo saifeli WebAssembly yığımı** — `help wanted`, `area:wasm`
   Trait'ni tasvirle; bir boş sınav provayderi yarat; `wasm32-unknown-unknown` yığımını qur; `julian_day`'ni çağırğan statik saifeni `docs/demo/` astına qoş.
