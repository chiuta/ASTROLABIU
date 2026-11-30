# ASTROLABIU — prvých desať úloh

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · **Slovenčina** · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Vytvorte ich na GitHube pomocou `scripts/create-issues.sh OWNER/REPO`. Úlohu si zaberiete komentárom v issue.

1. **Juliánsky deň ↔ kalendár: záporné roky a prechod z roku 1582, viac testovacích vektorov** — `good first issue`, `tests`, `area:time`
   Rozšíriť testy `julian_day` / `calendar_date` o Meeusove vypracované príklady a dátumy pred n. l. Kritérium prijatia: ≥ 20 vektorov, všetky prejdú; zdokumentovať proleptické pravidlá v `docs/`.

2. **Polynóm ΔT = TT − UT (Espenak–Meeus) pre roky −1999…3000** — `help wanted`, `area:time`
   Implementovať `delta_t(year_fraction)` z publikovaných po častiach definovaných polynómov, s tabuľkou kontrolných hodnôt a zdokumentovaným rozsahom chyby.

3. **Časové stupnice: UTC, TAI, TT s tabuľkou priestupných sekúnd ako dátami** — `help wanted`, `data`, `area:time`
   Pridať `time::scales` s prevodmi a súbor `data/leap_seconds.csv` načítavaný pri kompilácii (bez siete). Zahrnúť test okolo priestupnej sekundy z 2016-12-31.

4. **Slnko: zdanlivá dĺžka a deklinácia (Meeus, kap. 25, nízka presnosť)** — `help wanted`, `area:sun`
   Implementovať rad s nízkou presnosťou s uvedenou presnosťou (≈0,01°). Overiť voči 5 publikovaným hodnotám.

5. **Mesiac: dĺžka/šírka zo skráteného radu periodických členov (Meeus, kap. 47)** — `help wanted`, `area:moon`
   Tabuľky členov uložiť v `data/` ako obyčajný text a Rust generovať pri zostavení. Overiť voči vypracovanému príkladu v knihe.

6. **Fázy Mesiaca: najbližší nov/spln/štvrť (Meeus, kap. 49)** — `good first issue`, `area:moon`
   Implementovať `next_phase(jd, Phase)`; test: novy v roku 2027 oproti publikovanému almanachu.

7. **Východ, západ, tranzit a súmrak pre zemepisnú šírku/dĺžku** — `help wanted`, `area:riseset`
   Slnko a Mesiac; zahrnúť konštantu refrakcie a prípady polárneho dňa/noci. Vracať časy ako `Option`, nikdy nespadnúť.

8. **Okolnosti zatmenia Slnka: Besselove prvky, magnitúda, trvanie** — `help wanted`, `area:eclipse`
   Vypočítať pre dané zatmenie; overiť na úplnom zatmení z 2. augusta 2027 voči publikovaným údajom NASA/IMCCE (zdroj uveďte v teste).

9. **Kalendáre: jeden PR na kalendár (juliánsky, hebrejský, tabuľkový islamský, perzský, ISO týždeň)** — `good first issue`, `area:calendars`
   Vytvoriť `calendars/<name>.rs` s `from_jd` / `to_jd` a ≥ 10 testami spätnej konverzie pre každý. Vyberte si jeden kalendár a napíšte to do issue.

10. **Trait `PlanetProvider` a zostavenie pre WebAssembly s ukážkovou stránkou** — `help wanted`, `area:wasm`
   Definovať trait; poskytnúť testovací provider, ktorý nič nerobí; zostaviť `wasm32-unknown-unknown`; pridať statickú stránku v `docs/demo/`, ktorá volá `julian_day`.
