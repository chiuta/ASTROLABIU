# ASTROLABIU — prvních deset úkolů

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · **Čeština** · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Vytvořte je na GitHubu pomocí `scripts/create-issues.sh OWNER/REPO`. Úkol si přivlastníte komentářem u příslušného issue.

1. **Juliánské datum ↔ kalendář: záporné roky a přechod v roce 1582, více testovacích vektorů** — `good first issue`, `tests`, `area:time`
   Rozšiřte testy `julian_day` / `calendar_date` o Meeusovy vypracované příklady a data před naším letopočtem. Kritérium přijetí: ≥ 20 vektorů, všechny projdou; zdokumentujte proleptická pravidla v `docs/`.

2. **Polynom ΔT = TT − UT (Espenak–Meeus) pro −1999…3000** — `help wanted`, `area:time`
   Implementujte `delta_t(year_fraction)` z publikovaných po částech definovaných polynomů, s tabulkou kontrolních hodnot a zdokumentovaným rozsahem chyby.

3. **Časové škály: UTC, TAI, TT s tabulkou přestupných sekund jako daty** — `help wanted`, `data`, `area:time`
   Přidejte `time::scales` s převody a souborem `data/leap_seconds.csv` načítaným při kompilaci (bez sítě). Zahrňte test kolem přestupné sekundy z 31. 12. 2016.

4. **Slunce: zdánlivá délka a deklinace (Meeus, kap. 25, nízká přesnost)** — `help wanted`, `area:sun`
   Implementujte řadu s nízkou přesností a uvedenou přesností (≈0,01°). Ověřte proti 5 publikovaným hodnotám.

5. **Měsíc: délka/šířka ze zkrácené řady periodických členů (Meeus, kap. 47)** — `help wanted`, `area:moon`
   Tabulky členů uložte do `data/` jako prostý text a při sestavení z nich generujte Rust. Ověřte proti vypracovanému příkladu v knize.

6. **Fáze Měsíce: příští nov/úplněk/čtvrť (Meeus, kap. 49)** — `good first issue`, `area:moon`
   Implementujte `next_phase(jd, Phase)`; test: novy roku 2027 proti publikovanému almanachu.

7. **Východ, západ, průchod a soumrak pro zeměpisnou šířku/délku** — `help wanted`, `area:riseset`
   Slunce a Měsíc; zahrňte konstantu refrakce a případy polárního dne/noci. Vracejte časy jako `Option`, nikdy nepanikařte.

8. **Okolnosti zatmění Slunce: Besselovy prvky, velikost, trvání** — `help wanted`, `area:eclipse`
   Vypočtěte pro dané zatmění; ověřte na úplném zatmění 2. srpna 2027 proti publikovaným údajům NASA/IMCCE (uveďte zdroj v testu).

9. **Kalendáře: jeden PR na kalendář (juliánský, hebrejský, islámský tabulkový, perský, ISO týden)** — `good first issue`, `area:calendars`
   Vytvořte `calendars/<name>.rs` s `from_jd` / `to_jd` a ≥ 10 testy zpětného převodu pro každý. Vyberte jeden kalendář a napište to do issue.

10. **Trait `PlanetProvider` a sestavení pro WebAssembly s ukázkovou stránkou** — `help wanted`, `area:wasm`
   Definujte trait; poskytněte testovací provider, který nic nedělá; sestavte `wasm32-unknown-unknown`; přidejte statickou stránku v `docs/demo/`, která volá `julian_day`.
