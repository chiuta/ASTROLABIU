# ASTROLABIU — првих десет задатака

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · **Српски** · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Направите их на GitHub-у помоћу `scripts/create-issues.sh OWNER/REPO`. Оставите коментар на issue-у да бисте га преузели.

1. **Јулијански дан ↔ календар: негативне године и прелаз 1582, више тест вектора** — `good first issue`, `tests`, `area:time`
   Проширите тестове за `julian_day` / `calendar_date` Meeusовим разрађеним примерима и датумима пре нове ере. Критеријум прихватања: ≥ 20 вектора, сви пролазе; документујте пролептичка правила у `docs/`.

2. **Полином ΔT = TT − UT (Espenak–Meeus) за −1999…3000** — `help wanted`, `area:time`
   Имплементирајте `delta_t(year_fraction)` према објављеним деловима полинома, уз табелу контролних вредности и документован опсег грешке.

3. **Временске скале: UTC, TAI, TT са табелом преступних секунди као подацима** — `help wanted`, `data`, `area:time`
   Додајте `time::scales` са конверзијама и датотеку `data/leap_seconds.csv` која се учитава при компилацији (без мреже). Укључите тест око преступне секунде од 2016-12-31.

4. **Сунце: привидна дужина и деклинација (Meeus пог. 25, ниска прецизност)** — `help wanted`, `area:sun`
   Имплементирајте редове ниске прецизности са наведеном тачношћу (≈0,01°). Проверите према 5 објављених вредности.

5. **Месец: дужина/ширина из скраћеног реда периодичних чланова (Meeus пог. 47)** — `help wanted`, `area:moon`
   Табеле чланова ставите у `data/` као обичан текст и генеришите Rust приликом изградње. Проверите према разрађеном примеру у књизи.

6. **Месечеве мене: следећи млад/пун Месец и четврти (Meeus пог. 49)** — `good first issue`, `area:moon`
   Имплементирајте `next_phase(jd, Phase)`; тест: млади Месеци 2027. наспрам објављеног алманаха.

7. **Излазак, залазак, транзит и сумрак за географску ширину/дужину** — `help wanted`, `area:riseset`
   Сунце и Месец; укључите константу рефракције и случајеве поларног дана/ноћи. Вратите `Option` времена, никада не паничите.

8. **Околности помрачења Сунца: Беселови елементи, магнитуда, трајање** — `help wanted`, `area:eclipse`
   Израчунајте за дато помрачење; проверите на потпуном помрачењу од 2. августа 2027. према објављеним подацима NASA/IMCCE (наведите извор у тесту).

9. **Календари: један PR по календару (јулијански, хебрејски, исламски табеларни, персијски, ISO недеља)** — `good first issue`, `area:calendars`
   Направите `calendars/<name>.rs` са `from_jd` / `to_jd` и ≥ 10 тестова повратног конвертовања за сваки. Изаберите један календар и реците то у issue-у.

10. **`PlanetProvider` trait и WebAssembly изградња са демо страницом** — `help wanted`, `area:wasm`
   Дефинишите trait; обезбедите пробног провајдера који ништа не ради; изградите `wasm32-unknown-unknown`; додајте статичку страницу у `docs/demo/` која позива `julian_day`.
