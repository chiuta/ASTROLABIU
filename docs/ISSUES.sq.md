# ASTROLABIU — dhjetë detyrat e para

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · **Shqip** · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Krijoni ato në GitHub me `scripts/create-issues.sh OWNER/REPO`. Komentoni në një issue për ta marrë.

1. **Dita Juliane ↔ kalendar: vitet negative dhe kalimi i vitit 1582, më shumë vektorë testimi** — `good first issue`, `tests`, `area:time`
   Zgjeroni testet e `julian_day` / `calendar_date` me shembujt e punuar të Meeus dhe data para erës sonë. Pranim: ≥ 20 vektorë, të gjithë kalojnë; dokumentoni rregullat proleptike në `docs/`.

2. **Polinomi ΔT = TT − UT (Espenak–Meeus) për −1999…3000** — `help wanted`, `area:time`
   Zbatoni `delta_t(year_fraction)` nga polinomet pjesë-pjesë të publikuara, me një tabelë vlerash kontrolli dhe një diapazon gabimi të dokumentuar.

3. **Shkallët e kohës: UTC, TAI, TT me tabelë të sekondave të brishta si të dhëna** — `help wanted`, `data`, `area:time`
   Shtoni `time::scales` me konvertime dhe një skedar `data/leap_seconds.csv` të ngarkuar në kohën e kompilimit (pa rrjet). Përfshini një test rreth sekondës së brishtë të 2016-12-31.

4. **Dielli: gjatësia dhe deklinacioni i dukshëm (Meeus kap. 25, saktësi e ulët)** — `help wanted`, `area:sun`
   Zbatoni serinë me saktësi të ulët me saktësinë e deklaruar (≈0.01°). Validoni kundrejt 5 vlerave të publikuara.

5. **Hëna: gjatësia/gjerësia nga seria e shkurtuar e termave periodikë (Meeus kap. 47)** — `help wanted`, `area:moon`
   Vendosni tabelat e termave në `data/` si tekst i thjeshtë dhe gjeneroni Rust në kohën e ndërtimit. Validoni kundrejt shembullit të punuar në libër.

6. **Fazat e Hënës: hëna e re/e plotë/çerekët e radhës (Meeus kap. 49)** — `good first issue`, `area:moon`
   Zbatoni `next_phase(jd, Phase)`; test: hënat e reja të 2027 kundrejt një almanaku të publikuar.

7. **Lindja, perëndimi, tranziti dhe muzgu për një gjerësi/gjatësi gjeografike** — `help wanted`, `area:riseset`
   Dielli dhe Hëna; përfshini konstantën e refraksionit dhe rastet e ditës/natës polare. Ktheni kohë `Option`, kurrë panic.

8. **Rrethanat e eklipsit diellor: elementet Besseliane, madhësia, kohëzgjatja** — `help wanted`, `area:eclipse`
   Llogaritni për një eklips të dhënë; validoni te eklipsi total i 2 gushtit 2027 kundrejt shifrave të publikuara të NASA/IMCCE (citoni burimin në test).

9. **Kalendarët: një PR për kalendar (Julian, Hebraik, Islamik tabelor, Persian, javë ISO)** — `good first issue`, `area:calendars`
   Krijoni `calendars/<name>.rs` me `from_jd` / `to_jd` dhe ≥ 10 teste të kthimit secili. Zgjidhni një kalendar dhe thoni në issue.

10. **Trait-i `PlanetProvider` dhe një ndërtim WebAssembly me faqe demo** — `help wanted`, `area:wasm`
   Përcaktoni trait-in; jepni një ofrues testimi pa veprim; ndërtoni `wasm32-unknown-unknown`; shtoni një faqe statike nën `docs/demo/` që thërret `julian_day`.
