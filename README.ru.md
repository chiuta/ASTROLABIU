# ASTROLABIU — Движок небесных событий: шкалы времени, затмения, восход и заход, календари — чистый Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · **Русский** · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версия: 0.1.0-alpha.1 · Последнее обновление: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Состояние

Ранний каркас (пре-альфа): рабочее пространство собирается, а тесты проходят в CI. Каждая запланированная функция — открытая задача в `docs/issues/`.

## Планируемый объём

- Шкалы времени (UTC, TAI, TT) с таблицей високосных секунд, ΔT для −1999…3000 и преобразования юлианских дней, включая переход 1582 года.
- Положение Солнца (видимая долгота и склонение) и положение Луны по усечённым рядам Мёуса.
- Фазы Луны: ближайшие новолуние, полнолуние и четверти.
- Восход, заход, прохождение меридиана и сумерки для любой широты и долготы, а также условия солнечных затмений по элементам Бесселя.
- Календари (юлианский, еврейский, исламский табличный, персидский, неделя ISO), трейт `PlanetProvider` и демонстрационная страница WebAssembly.

Ничего из этого ещё не реализовано: каждый пункт — открытая задача в `docs/issues/`.

## Сборка и тестирование

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Как внести вклад

Прочитайте `CONTRIBUTING.md`, выберите в `docs/issues/` задачу с меткой `good first issue` и откройте pull request. Любой вклад важен: строка таблицы, тест или перевод — всё засчитывается.

## Независимая реализация

Написано по открытым спецификациям и учебникам; сторонний исходный код не копировался (см. `CLEANROOM.md`).

## Лицензия

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Поддержка

Trade-free: без слежки и рекламы. Если приложение полезно, вы можете поддержать автора: https://buymeacoffee.com/echo.of.the.strings
