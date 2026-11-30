# ASTROLABIU — Pogon za nebeske događaje: vremenske ljestvice, pomrčine, izlazak i zalazak te kalendari — čisti Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verzija: 0.1.0-alpha.1 · Posljednje ažuriranje: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Stanje

Rani kostur (pre-alfa): radni prostor se gradi, a testovi prolaze u CI-ju. Svaka planirana značajka otvoren je zadatak u `docs/issues/`.

## Planirani opseg

- Vremenske ljestvice (UTC, TAI, TT) s tablicom prijestupnih sekundi, ΔT za −1999…3000 i pretvorbe julijanskih dana, uključujući prijelaz iz 1582.
- Položaj Sunca (prividna dužina i deklinacija) i položaj Mjeseca iz skraćenih Meeusovih nizova.
- Mjesečeve mijene: sljedeći mladi Mjesec, uštap i četvrti.
- Izlazak, zalazak, prolaz kroz meridijan i sumrak za bilo koju geografsku širinu i dužinu te okolnosti Sunčevih pomrčina iz Besselovih elemenata.
- Kalendari (julijanski, hebrejski, islamski tablični, perzijski, ISO tjedan), trait `PlanetProvider` i demo-stranica WebAssembly.

Ništa od toga još nije implementirano: svaka stavka otvoren je zadatak u `docs/issues/`.

## Gradnja i testiranje

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Doprinesite

Pročitajte `CONTRIBUTING.md`, odaberite u `docs/issues/` zadatak s oznakom `good first issue` i otvorite pull request. Nijedan doprinos nije premalen: redak tablice, test ili prijevod također se računa.

## Neovisna implementacija

Napisano prema javnim specifikacijama i udžbenicima; nije kopiran nikakav izvorni kôd trećih strana (vidi `CLEANROOM.md`).

## Licencija

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podrška

Trade-free: bez praćenja i bez oglasa. Ako vam je korisno, možete podržati autora: https://buymeacoffee.com/echo.of.the.strings
