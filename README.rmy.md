# ASTROLABIU — Motor le ceresqe ghelimasqo: skali vremeski, eklipse, ikhlaripen thaj ghelipen, kalendara — keda numai Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versia: 0.1.0-alpha.1 · Palutni nevidipen: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Stari

Skeleto ankle (pre-alfa): o workspace bichol thaj le testuri nikon ando CI. Sa so si planuimè si putardi buti ando `docs/issues/`.

## Planuimo ohvato

- Skali vremeski (UTC, TAI, TT) le tabela le leap-sekundenqiri, ΔT vaš −1999…3000 thaj konvertirimata le Julian Day, kodoleha kai si ano 1582 o fugipen.
- Than le Kamesqo (dikhimaski longitudo thaj deklinacia) thaj than le Shonesqo andar o kurcimo Meeus.
- Fazi le Shonesqe: o aglo nevo, pherdo thaj chetvrti shon.
- Ikhlaripen, ghelipen, transito thaj sutini vaš sa save latituda thaj longituda, thaj circumstancie le kamesqe eklipsenqe andar o elementi Bessel.
- Kalendara (Julian, jevrejsko, islamsko tabelaresko, persiano, kurko ISO), jekh trait `PlanetProvider` thaj jekh demo-sasti WebAssembly.

Ni jekh katar kadava ni si ankoni keda: sa so si jekh putardi buti ando `docs/issues/`.

## Keripen thaj testuri

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Del godi

Genen o `CONTRIBUTING.md`, lel jekh buti le etiketaha `good first issue` andar o `docs/issues/` thaj putren jekh pull request. Nisavi del godi ni si but cini: jekh rindo andar tabela, jekh test vaj jekh targumi si but.

## Nezavisno keripen

Ramome pal le publichne specifikacie thaj le kechaja; ni jekh kod anglo dujto nashti kopirimo (dikh `CLEANROOM.md`).

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Zorali

Trade-free: bi dikhimasqo, bi reklamengo. Te si tuke xasnisardo, shaj zoralis le autorose: https://buymeacoffee.com/echo.of.the.strings
