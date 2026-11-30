# ASTROLABIU — la unuaj dek taskoj

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · **Esperanto** · [Latina](ISSUES.la.md)

Kreu ilin en GitHub per `scripts/create-issues.sh OWNER/REPO`. Komentu en problemo por postuli ĝin.

1. **Julia Tago ↔ kalendaro: negativaj jaroj kaj la ŝanĝo de 1582, pli da testvektoroj** — `good first issue`, `tests`, `area:time`
   Plilongigu la testojn de `julian_day` / `calendar_date` per elaboraj ekzemploj de Meeus kaj datoj antaŭ nia erao. Akcepto: ≥ 20 vektoroj, ĉiuj sukcesas; dokumentu la prolepsajn regulojn en `docs/`.

2. **Polinomo ΔT = TT − UT (Espenak–Meeus) por −1999…3000** — `help wanted`, `area:time`
   Realigu `delta_t(year_fraction)` el la publikigitaj pecmaniere difinitaj polinomoj, kun tabelo de kontrolvaloroj kaj dokumentita erarintervalo.

3. **Temposkaloj: UTC, TAI, TT kun tabelo de superjaraj sekundoj kiel datumoj** — `help wanted`, `data`, `area:time`
   Aldonu `time::scales` kun konvertoj kaj dosieron `data/leap_seconds.csv` ŝargatan dum kompilado (sen reto). Inkluzivu teston ĉirkaŭ la superjara sekundo de 2016-12-31.

4. **Suno: ŝajna longitudo kaj deklinacio (Meeus ĉap. 25, malalta precizeco)** — `help wanted`, `area:sun`
   Realigu la serion de malalta precizeco kun ĝia deklarita precizeco (≈0,01°). Validigu kontraŭ 5 publikigitaj valoroj.

5. **Luno: longitudo/latitudo el la stumpigita serio de periodaj terminoj (Meeus ĉap. 47)** — `help wanted`, `area:moon`
   Metu la terminajn tabelojn en `data/` kiel simplan tekston kaj generu Rust-kodon dum konstruo. Validigu kontraŭ la elaborita ekzemplo en la libro.

6. **Lunfazoj: sekva novluno/plenluno/kvaronoj (Meeus ĉap. 49)** — `good first issue`, `area:moon`
   Realigu `next_phase(jd, Phase)`; testo: novlunoj de 2027 kontraŭ publikigita almanako.

7. **Leviĝo, subiro, transiro kaj krepusko por latitudo/longitudo** — `help wanted`, `area:riseset`
   Suno kaj Luno; inkluzivu refrakcian konstanton kaj la kazojn de poluso-tago/nokto. Redonu tempojn kiel `Option`, neniam panikiĝu.

8. **Cirkonstancoj de suna eklipso: Besselaj elementoj, magnitudo, daŭro** — `help wanted`, `area:eclipse`
   Kalkulu por donita eklipso; validigu per la totala eklipso de la 2-a de aŭgusto 2027 kontraŭ publikigitaj nombroj de NASA/IMCCE (citu la fonton en la testo).

9. **Kalendaroj: unu PR por kalendaro (Julia, hebrea, islama tabela, persa, ISO-semajno)** — `good first issue`, `area:calendars`
   Kreu `calendars/<name>.rs` kun `from_jd` / `to_jd` kaj ≥ 10 rondvojaĝaj testoj ĉiu. Elektu unu kalendaron kaj diru tion en la problemo.

10. **Trajto `PlanetProvider` kaj WebAssembly-konstruo kun demonstra paĝo** — `help wanted`, `area:wasm`
   Difinu la trajton; provizu senefikan testan provizanton; konstruu `wasm32-unknown-unknown`; aldonu senmovan paĝon sub `docs/demo/`, kiu vokas `julian_day`.
