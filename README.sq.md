# ASTROLABIU — Motor i ngjarjeve qiellore: shkallë kohe, eklipse, lindje/perëndim dhe kalendarë — Rust i pastër, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versioni: 0.1.0-alpha.1 · Përditësimi i fundit: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Gjendja

Skelet i hershëm (para-alfa): hapësira e punës ndërtohet dhe testet kalojnë në CI. Çdo veçori e planifikuar është një detyrë e hapur te `docs/issues/`.

## Fusha e planifikuar

- Shkallë kohe (UTC, TAI, TT) me tabelë sekondash ndërkalare, ΔT për −1999…3000 dhe shndërrime të ditëve juliane, përfshirë kalimin e vitit 1582.
- Pozita e Diellit (gjatësia e dukshme dhe deklinacioni) dhe pozita e Hënës nga serive të shkurtuara të Meeus-it.
- Fazat e Hënës: hëna e re e radhës, hëna e plotë dhe çerekët.
- Lindja, perëndimi, kalimi dhe muzgu për çdo gjerësi dhe gjatësi gjeografike, si dhe rrethanat e eklipseve diellore nga elementet e Besselit.
- Kalendarë (julian, hebraik, islamik tabelor, persian, java ISO), një trait `PlanetProvider` dhe një faqe demonstrimi WebAssembly.

Asnjë nga këto nuk është zbatuar ende: çdo pikë është një detyrë e hapur te `docs/issues/`.

## Ndërtimi dhe testimi

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Kontribuo

Lexo `CONTRIBUTING.md`, zgjidh një detyrë me etiketën `good first issue` nga `docs/issues/` dhe hap një pull request. Asnjë kontribut nuk është shumë i vogël: një rresht tabele, një test ose një përkthim llogaritet.

## Zbatim i pavarur

Shkruar nga specifikime publike dhe tekste shkollore; nuk është kopjuar asnjë kod burimor i palëve të treta (shih `CLEANROOM.md`).

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Mbështetje

Trade-free: pa gjurmim, pa reklama. Nëse të vjen e dobishme, mund ta mbështetësh autorin: https://buymeacoffee.com/echo.of.the.strings
