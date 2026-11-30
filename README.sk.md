# ASTROLABIU — Nástroj na nebeské udalosti: časové stupnice, zatmenia, východ a západ a kalendáre — čistý Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verzia: 0.1.0-alpha.1 · Posledná aktualizácia: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Stav

Skorá kostra (pre-alfa): pracovný priestor sa zostavuje a testy prechádzajú v CI. Každá plánovaná funkcia je otvorená úloha v `docs/issues/`.

## Plánovaný rozsah

- Časové stupnice (UTC, TAI, TT) s tabuľkou priestupných sekúnd, ΔT pre −1999…3000 a prevody juliánskych dní vrátane prechodu v roku 1582.
- Poloha Slnka (zdanlivá dĺžka a deklinácia) a poloha Mesiaca zo skrátených Meeusových radov.
- Fázy Mesiaca: najbližší nov, spln a štvrte.
- Východ, západ, tranzit a súmrak pre ľubovoľnú zemepisnú šírku a dĺžku a okolnosti zatmení Slnka z Besselových elementov.
- Kalendáre (juliánsky, hebrejský, islamský tabuľkový, perzský, ISO týždeň), trait `PlanetProvider` a ukážková stránka WebAssembly.

Nič z toho zatiaľ nie je implementované: každá položka je otvorená úloha v `docs/issues/`.

## Zostavenie a testovanie

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Prispejte

Prečítajte si `CONTRIBUTING.md`, vyberte si v `docs/issues/` úlohu so štítkom `good first issue` a otvorte pull request. Žiadny príspevok nie je primalý: riadok tabuľky, test alebo preklad sa počíta.

## Nezávislá implementácia

Napísané z verejných špecifikácií a učebníc; nebol skopírovaný žiadny zdrojový kód tretích strán (pozri `CLEANROOM.md`).

## Licencia

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podpora

Trade-free: bez sledovania, bez reklám. Ak je to pre vás užitočné, môžete autora podporiť: https://buymeacoffee.com/echo.of.the.strings
