# ASTROLABIU — e angluna deš buti

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · **Romani čhib** · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Kera len ko GitHub le `scripts/create-issues.sh OWNER/REPO`. Pišin jekh komentar ko issue te phenes kaj lea les.

1. **Julian Day ↔ kalendaro: negativne berša thaj o 1582 paruvipe, majbut test vektorurja** — `good first issue`, `tests`, `area:time`
   Baril e testurja le `julian_day` / `calendar_date` le Meeus worked misalurjenca thaj BCE datumurjenca. Acceptance: ≥ 20 vektorurja, sa nakhen; dokumentin e proleptic pravilurja ando `docs/`.

2. **ΔT = TT − UT polinomo (Espenak–Meeus) vaś −1999…3000** — `help wanted`, `area:time`
   Implementin `delta_t(year_fraction)` katar e publikuime piecewise polinomurja, le jekh tabelo le kontrolo vrednosturjenqo thaj jekh dokumentuime greša raxo.

3. **Time scales: UTC, TAI, TT le leap-second tabelo sar data** — `help wanted`, `data`, `area:time`
   Thov `time::scales` le konversije thaj jekh `data/leap_seconds.csv` file loadime ko compile time (bi rețea). Thov jekh test paše katar o 2016-12-31 leap second.

4. **Kham: apparent longitude thaj declination (Meeus ch. 25, low precision)** — `help wanted`, `area:sun`
   Implementin e low-precision series le lakri phendi akuratnost (≈0.01°). Validin pe 5 publikuime vrednostura.

5. **Čhon: longitude/latitude katar o truncated periodic-term series (Meeus ch. 47)** — `help wanted`, `area:moon`
   Thov e term tabele ando `data/` sar plain text thaj kerel Rust ko build time. Validin pe o worked misal ando lil.

6. **Čhonengere phazi: o aver nevo/pherdo/quarter čhon (Meeus ch. 49)** — `good first issue`, `area:moon`
   Implementin `next_phase(jd, Phase)`; test: e nevo čhonora le 2027 vs jekh publikuime almanah.

7. **Rise, set, transit thaj twilight vaś jekh latitude/longitude** — `help wanted`, `area:riseset`
   Kham thaj Čhon; thov e refraction konstanta thaj e polar-day/night kazurja. Irin `Option` vaxturja, ni kana panic.

8. **Solar eclipse circumstances: Besselian elements, magnitude, duration** — `help wanted`, `area:eclipse`
   Kalkulin vaś jekh dino eclipse; validin pe o total eclipse le 2 Avgust 2027 pe publikuime NASA/IMCCE cifre (phen o izvor ando test).

9. **Kalendarurja: jekh PR pe kalendaro (Julian, Hebrew, Islamic tabular, Persian, ISO week)** — `good first issue`, `area:calendars`
   Kerel `calendars/<name>.rs` le `from_jd` / `to_jd` thaj ≥ 10 round-trip testurja sakones. Alav jekh kalendaro thaj phen kava ando issue.

10. **`PlanetProvider` trait thaj jekh WebAssembly build le demo pagina** — `help wanted`, `area:wasm`
   Definin o trait; del jekh no-op test provider; build `wasm32-unknown-unknown`; thov jekh static pagina tela `docs/demo/` so vičinel `julian_day`.
