# ASTROLABIU — Двигател за небесни събития: времеви скали, затъмнения, изгрев и залез, календари — чист Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · **Български** · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версия: 0.1.0-alpha.1 · Последна актуализация: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Състояние

Ранен скелет (пре-алфа): работното пространство се компилира, а тестовете минават в CI. Всяка планирана функция е отворена задача в `docs/issues/`.

## Планиран обхват

- Времеви скали (UTC, TAI, TT) с таблица на високосните секунди, ΔT за −1999…3000 и преобразувания на юлиански дни, включително прехода от 1582 г.
- Положение на Слънцето (видима дължина и деклинация) и положение на Луната от съкратените редове на Меус.
- Лунни фази: следващо новолуние, пълнолуние и четвъртини.
- Изгрев, залез, преминаване през меридиана и здрач за всяка географска ширина и дължина, както и обстоятелства на слънчеви затъмнения от елементите на Бесел.
- Календари (юлиански, еврейски, ислямски табличен, персийски, ISO седмица), трейт `PlanetProvider` и демонстрационна страница с WebAssembly.

Нищо от това още не е реализирано: всяка точка е отворена задача в `docs/issues/`.

## Компилиране и тестване

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Принос

Прочетете `CONTRIBUTING.md`, изберете задача с етикет `good first issue` от `docs/issues/` и отворете pull request. Никой принос не е твърде малък: ред от таблица, тест или превод също се броят.

## Независима реализация

Написано по публични спецификации и учебници; не е копиран никакъв чужд изходен код (вижте `CLEANROOM.md`).

## Лиценз

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подкрепа

Trade-free: без проследяване, без реклами. Ако е полезно за вас, можете да подкрепите автора: https://buymeacoffee.com/echo.of.the.strings
