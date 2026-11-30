# ASTROLABIU — першых десец задачох

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · **Русиньскый язык** · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Створце їх на GitHub зоз `scripts/create-issues.sh OWNER/REPO`. Жебы сте задачу взали на себе, напишце коментар при нєй.

1. **Юліянски дзень ↔ календар: негативни роки и пременка 1582, вецей тест-векторох** — `good first issue`, `tests`, `area:time`
   Розшир тести `julian_day` / `calendar_date` зоз Meeus-овима розроблєнима приклади и датумами перед Христом. Прията: ≥ 20 векторох, вшитки проходза; документуй пролептични правила у `docs/`.

2. **Поліном ΔT = TT − UT (Espenak–Meeus) за −1999…3000** — `help wanted`, `area:time`
   Імплементуй `delta_t(year_fraction)` з обявеных поліномох по часцох, зоз таблїцу контролних вредносцох и документованим розпоном похибки.

3. **Часови шкали: UTC, TAI, TT зоз таблїцу скокових секундох як даты** — `help wanted`, `data`, `area:time`
   Додай `time::scales` зоз конверзиями и датотеку `data/leap_seconds.csv`, хтора ше читає при компілованю (без мрежи). Включ тест коло скокову секунду 2016-12-31.

4. **Слунко: видзаца длужина и деклинация (Meeus ch. 25, нїзка точносц)** — `help wanted`, `area:sun`
   Імплементуй нїзкоточни шерегі зоз наведзену точносцу (≈0.01°). Валидуй напроцив 5 обявеных вредносцох.

5. **Місяц: длужина/ширина зоз скрачених шерегох периодичних членох (Meeus ch. 47)** — `help wanted`, `area:moon`
   Таблїци членох дай до `data/` як чисти текст и ґенеруй Rust при збудови. Валидуй напроцив розроблєного приклада у книжки.

6. **Фази Місяца: наступни нови/полни/штварт (Meeus ch. 49)** — `good first issue`, `area:moon`
   Імплементуй `next_phase(jd, Phase)`; тест: нови Місяци 2027 напроцив обявеного альманаха.

7. **Восход, западзенє, транзит и сумерк за ґеографичну ширину/длужину** — `help wanted`, `area:riseset`
   Слунко и Місяц; включ константу рефракциї и случайи полярного дня/ноци. Врац часи як `Option`, нїґда не падай.

8. **Окольносци затемнєня Слунка: Besselove елементи, магнітуда, тривање** — `help wanted`, `area:eclipse`
   Вирахуй за дане затемнєнє; валидуй на потполним затемнєню 2. авґуста 2027 напроцив обявеных чисел NASA/IMCCE (жридло наведзце у тесту).

9. **Календари: єден PR на календар (юліянски, жидовски, ісламски табеларни, персийски, ISO тиждзень)** — `good first issue`, `area:calendars`
   Створ `calendars/<name>.rs` зоз `from_jd` / `to_jd` и ≥ 10 round-trip тестами на кажди. Вибери єден календар и напиши то до задачи.

10. **Trait `PlanetProvider` и WebAssembly збудова зоз демо-старонку** — `help wanted`, `area:wasm`
   Дефинуй trait; дай no-op тест-провайдера; збудуй `wasm32-unknown-unknown`; додай статичну старонку под `docs/demo/`, хтора вола `julian_day`.
