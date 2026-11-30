# ASTROLABIU — Погон про небесни події: шкали часу, затменя, выходзенє и заходзенє, календари — чисти Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · **Русиньскый язык** · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзия: 0.1.0-alpha.1 · Остатнє актуалізованє: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Стан

Ранєйши костур (прето-алфа): роботне простори ше будує, а тести преходза у CI. Кажда планована функция є отворена задача у `docs/issues/`.

## Планована обсяг

- Шкали часу (UTC, TAI, TT) зоз таблицу пристапних секунд, ΔT за −1999…3000 и преробкі юліянских дньох, и прешеднє з 1582. рока.
- Положенє Слунка (привидна длужина и деклинация) и положенє Мешачика зоз скрацених Меусових шорох.
- Мешачикови мены: наступни нови Мешачик, польни Мешачик и штвартки.
- Выходзенє, заходзенє, преход през меридиян и сумрак за кажду ґеоґрафску шируку и длужину, як и окольносци затменьох Слунка зоз Бесельових елементох.
- Календари (юліянски, жидовски, ісламски табеларни, перски, ISO тыждзень), trait `PlanetProvider` и демо-страна WebAssembly.

Ничого з того ище нє реалізоване: кажда точка є отворена задача у `docs/issues/`.

## Будованє и тестованє

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Приношенє

Прочитайце `CONTRIBUTING.md`, виберайце зоз `docs/issues/` задачу зоз ознаку `good first issue` и отворце pull request. Жадне приношенє нє є премале: ряд таблічки, тест або превод ше теж почитує.

## Незалежна реалізация

Написане на подставі явных специфікацийох и учебнікох; жадзен вихідни код трецих особох нє копирани (позерайце `CLEANROOM.md`).

## Ліценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подпера

Trade-free: без шлєдзеня, без реклам. Кед вам є корисне, можеце подперц автора: https://buymeacoffee.com/echo.of.the.strings
