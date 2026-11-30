# ASTROLABIU — Погон за небесни настани: временски скали, затемнувања, изгрев и зајдисонце, календари — чист Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · **Македонски** · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзија: 0.1.0-alpha.1 · Последно ажурирање: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Состојба

Рана скелетна верзија (пред-алфа): работниот простор се гради, а тестовите поминуваат во CI. Секоја планирана функција е отворена задача во `docs/issues/`.

## Планиран опфат

- Временски скали (UTC, TAI, TT) со табела на престапни секунди, ΔT за −1999…3000 и претворања на јулијански денови, вклучувајќи го преминот од 1582 година.
- Положба на Сонцето (видлива должина и деклинација) и положба на Месечината од скратените редови на Меус.
- Месечеви мени: следен млад Месец, полна Месечина и четвртини.
- Изгрев, зајдисонце, минување низ меридијан и самрак за која било географска ширина и должина, како и околности на сончеви затемнувања од Беселовите елементи.
- Календари (јулијански, хебрејски, исламски табеларен, персиски, ISO недела), особина `PlanetProvider` и демо-страница со WebAssembly.

Ништо од ова сѐ уште не е имплементирано: секоја ставка е отворена задача во `docs/issues/`.

## Градење и тестирање

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Придонесете

Прочитајте го `CONTRIBUTING.md`, изберете задача со ознака `good first issue` од `docs/issues/` и отворете pull request. Ниеден придонес не е премал: ред од табела, тест или превод се смета.

## Независна имплементација

Напишано според јавни спецификации и учебници; не е копиран никаков изворен код од трети страни (видете `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Поддршка

Trade-free: без следење, без реклами. Ако ви е корисно, можете да го поддржите авторот: https://buymeacoffee.com/echo.of.the.strings
