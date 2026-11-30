# ASTROLABIU — Motoro de ĉielaj eventoj: temposkaloj, eklipsoj, leviĝo/subiĝo kaj kalendaroj — pura Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

Versio: 0.1.0-alpha.1 · Lasta ĝisdatigo: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Stato

Frua skeleto (antaŭ-alfa): la laborspaco konstruiĝas kaj la testoj sukcesas en CI. Ĉiu planita funkcio estas malferma tasko en `docs/issues/`.

## Planita amplekso

- Temposkaloj (UTC, TAI, TT) kun tabelo de superaj sekundoj, ΔT por −1999…3000 kaj konvertoj de julianaj tagoj, inkluzive de la transiro de 1582.
- Pozicio de la Suno (ŝajna longitudo kaj deklinacio) kaj pozicio de la Luno el la mallongigitaj serioj de Meeus.
- Lunaj fazoj: la sekva novluno, plenluno kaj kvaronoj.
- Leviĝo, subiĝo, transito kaj krepusko por ajna latitudo kaj longitudo, kaj cirkonstancoj de sunaj eklipsoj el la elementoj de Bessel.
- Kalendaroj (juliana, hebrea, islama tabela, persa, ISO-semajno), trajto `PlanetProvider` kaj demonstra paĝo per WebAssembly.

Nenio el tio estas ankoraŭ realigita: ĉiu punkto estas malferma tasko en `docs/issues/`.

## Konstruado kaj testado

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Kontribuu

Legu `CONTRIBUTING.md`, elektu taskon kun la etikedo `good first issue` el `docs/issues/` kaj malfermu pull request. Neniu kontribuo estas tro malgranda: tabellinio, testo aŭ traduko valoras.

## Sendependa realigo

Verkita laŭ publikaj specifoj kaj lernolibroj; neniu fontkodo de triaj partioj estis kopiita (vidu `CLEANROOM.md`).

## Licenco

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Subteno

Trade-free: sen spurado, sen reklamoj. Se ĝi utilas al vi, vi povas subteni la aŭtoron: https://buymeacoffee.com/echo.of.the.strings
