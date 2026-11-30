# ASTROLABIU — Machina eventuum caelestium: scalae temporis, eclipses, ortus et occasus, kalendaria — merus Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina**

Versio: 0.1.0-alpha.1 · Ultima renovatio: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Status

Primum schema (ante-alpha): spatium operis aedificatur et probationes in CI transeunt. Omnis facultas destinata est munus apertum in `docs/issues/`.

## Ambitus destinatus

- Scalae temporis (UTC, TAI, TT) cum tabula secundarum intercalarium, ΔT pro −1999…3000 et conversiones dierum Iulianorum, transitu anni 1582 comprehenso.
- Positio Solis (longitudo apparens et declinatio) et positio Lunae ex seriebus Meeusianis decurtatis.
- Phases Lunae: proxima nova, plena et quadrantes.
- Ortus, occasus, transitus et crepusculum pro quavis latitudine et longitudine, et circumstantiae eclipsium solarium ex elementis Besselianis.
- Kalendaria (Iulianum, Hebraicum, Islamicum tabulare, Persicum, hebdomas ISO), trait `PlanetProvider` et pagina demonstrationis WebAssembly.

Nihil horum nondum perfectum est: omnis res est munus apertum in `docs/issues/`.

## Aedificatio et probatio

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Contribue

Lege `CONTRIBUTING.md`, elige munus titulo `good first issue` notatum ex `docs/issues/` et aperi pull request. Nulla contributio nimis parva est: linea tabulae, probatio vel translatio valet.

## Exsecutio independens

Ex specificationibus publicis et libris scholasticis scripta; nullus codex fontis tertiorum exscriptus est (vide `CLEANROOM.md`).

## Licentia

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Auxilium

Trade-free: sine indagatione, sine publicitate. Si utile est, auctorem iuvare potes: https://buymeacoffee.com/echo.of.the.strings
