# ASTROLABIU — Погон небеских догађаја: скале времена, помрачења, излазак и залазак, календари — чист Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · **Српски** · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзија: 0.1.0-alpha.1 · Последње ажурирање: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Стање

Рани костур (пре-алфа): радни простор се гради, а тестови пролазе у CI-ју. Свака планирана функција је отворен задатак у `docs/issues/`.

## Планирани обим

- Скале времена (UTC, TAI, TT) са табелом преступних секунди, ΔT за −1999…3000 и претварање јулијанских дана, укључујући прелаз из 1582.
- Положај Сунца (привидна дужина и деклинација) и положај Месеца из скраћених Меусових редова.
- Месечеве мене: следећи млад Месец, пун Месец и прву и последњу четврт.
- Излазак, залазак, пролаз кроз меридијан и сумрак за било коју географску ширину и дужину, као и околности помрачења Сунца из Беселових елемената.
- Календари (јулијански, хебрејски, исламски табеларни, персијски, ISO недеља), особина `PlanetProvider` и демо-страница WebAssembly.

Ништа од тога још није имплементирано: свака ставка је отворен задатак у `docs/issues/`.

## Грађење и тестирање

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Допринос

Прочитајте `CONTRIBUTING.md`, изаберите у `docs/issues/` задатак са ознаком `good first issue` и отворите pull request. Ниједан допринос није премали: ред табеле, тест или превод — све се рачуна.

## Независна имплементација

Написано на основу јавних спецификација и уџбеника; ниједан изворни код трећих страна није копиран (погледајте `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подршка

Trade-free: без праћења и без реклама. Ако вам је корисно, можете подржати аутора: https://buymeacoffee.com/echo.of.the.strings
