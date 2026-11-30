# ASTROLABIU — prima decem munera

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · **Latina**

Crea ea in GitHub per `scripts/create-issues.sh OWNER/REPO`. In quaestione commentare ut eam suscipias.

1. **Dies Iuliana ↔ kalendarium: anni negativi et mutatio anni 1582, plures vectores probationis** — `good first issue`, `tests`, `area:time`
   Probationes `julian_day` / `calendar_date` exemplis elaboratis Meeusii et diebus ante Christum extende. Criterium: ≥ 20 vectores, omnes transeunt; regulas proalepticas in `docs/` documenta.

2. **Polynomium ΔT = TT − UT (Espenak–Meeus) pro −1999…3000** — `help wanted`, `area:time`
   `delta_t(year_fraction)` ex polynomiis per partes editis effice, cum tabula valorum probationis et ambitu erroris documentato.

3. **Scalae temporis: UTC, TAI, TT cum tabula secundorum intercalarium ut data** — `help wanted`, `data`, `area:time`
   `time::scales` cum conversionibus et fasciculum `data/leap_seconds.csv` tempore compilationis onerandum adde (sine rete). Probationem circa secundum intercalarium diei 2016-12-31 include.

4. **Sol: longitudo apparens et declinatio (Meeus cap. 25, praecisio humilis)** — `help wanted`, `area:sun`
   Seriem praecisionis humilis cum accuratione declarata (≈0.01°) effice. Contra 5 valores editos valida.

5. **Luna: longitudo/latitudo ex serie truncata terminorum periodicorum (Meeus cap. 47)** — `help wanted`, `area:moon`
   Tabulas terminorum in `data/` ut textum simplicem pone et Rust tempore aedificationis genera. Contra exemplum elaboratum in libro valida.

6. **Phases lunae: proxima nova/plena/quadrata (Meeus cap. 49)** — `good first issue`, `area:moon`
   `next_phase(jd, Phase)` effice; probatio: novae lunae anni 2027 contra almanach editum.

7. **Ortus, occasus, transitus et crepusculum pro latitudine/longitudine** — `help wanted`, `area:riseset`
   Sol et Luna; constantem refractionis et casus diei/noctis polaris include. Tempora `Option` redde, numquam «panic».

8. **Circumstantiae eclipsis solaris: elementa Besseliana, magnitudo, duratio** — `help wanted`, `area:eclipse`
   Pro eclipsi data computa; in eclipsi totali diei 2 Augusti 2027 contra numeros editos NASA/IMCCE valida (fontem in probatione cita).

9. **Kalendaria: una PR per kalendarium (Iulianum, Hebraicum, Islamicum tabulare, Persicum, hebdomada ISO)** — `good first issue`, `area:calendars`
   `calendars/<name>.rs` cum `from_jd` / `to_jd` et ≥ 10 probationibus circuitus pro singulis crea. Unum kalendarium elige et in quaestione dic.

10. **Traitum `PlanetProvider` et aedificatio WebAssembly cum pagina demonstrationis** — `help wanted`, `area:wasm`
   Traitum define; provisorem probationis nihil agentem praebe; `wasm32-unknown-unknown` aedifica; paginam staticam sub `docs/demo/` quae `julian_day` vocat adde.
