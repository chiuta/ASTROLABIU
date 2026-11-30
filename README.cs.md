# ASTROLABIU — Jádro pro nebeské události: časové stupnice, zatmění, východ a západ a kalendáře — čistý Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verze: 0.1.0-alpha.1 · Poslední aktualizace: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Stav

Raná kostra (pre-alfa): pracovní prostor se sestavuje a testy projdou v CI. Každá plánovaná funkce je otevřený úkol v `docs/issues/`.

## Plánovaný rozsah

- Časové stupnice (UTC, TAI, TT) s tabulkou přestupných sekund, ΔT pro −1999…3000 a převody juliánských dnů včetně přechodu v roce 1582.
- Poloha Slunce (zdánlivá délka a deklinace) a poloha Měsíce ze zkrácených Meeusových řad.
- Fáze Měsíce: příští nov, úplněk a čtvrti.
- Východ, západ, průchod meridiánem a soumrak pro libovolnou zeměpisnou šířku a délku a okolnosti zatmění Slunce z Besselových elementů.
- Kalendáře (juliánský, hebrejský, islámský tabulkový, perský, ISO týden), trait `PlanetProvider` a ukázková stránka WebAssembly.

Nic z toho zatím není implementováno: každá položka je otevřený úkol v `docs/issues/`.

## Sestavení a testování

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Přispějte

Přečtěte si `CONTRIBUTING.md`, vyberte si v `docs/issues/` úkol se štítkem `good first issue` a otevřete pull request. Žádný příspěvek není příliš malý: řádek tabulky, test nebo překlad se počítá.

## Nezávislá implementace

Napsáno podle veřejných specifikací a učebnic; žádný zdrojový kód třetích stran nebyl zkopírován (viz `CLEANROOM.md`).

## Licence

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podpora

Trade-free: bez sledování, bez reklam. Pokud je pro vás užitečné, můžete autora podpořit: https://buymeacoffee.com/echo.of.the.strings
