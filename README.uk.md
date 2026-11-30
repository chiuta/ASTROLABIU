# ASTROLABIU — Рушій небесних подій: шкали часу, затемнення, схід і захід, календарі — чистий Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · **Українська** · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версія: 0.1.0-alpha.1 · Востаннє оновлено: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Стан

Ранній каркас (пре-альфа): робочий простір збирається, а тести проходять у CI. Кожна запланована функція — відкрите завдання в `docs/issues/`.

## Запланований обсяг

- Шкали часу (UTC, TAI, TT) із таблицею додаткових секунд, ΔT для −1999…3000 та перетворення юліанських днів, зокрема з урахуванням переходу 1582 року.
- Положення Сонця (видима довгота й схилення) та положення Місяця за скороченими рядами Меєса.
- Фази Місяця: наступний новий місяць, повня та чверті.
- Схід, захід, проходження меридіана й сутінки для будь-якої широти та довготи, а також обставини сонячних затемнень за елементами Бесселя.
- Календарі (юліанський, єврейський, ісламський табличний, перський, тиждень ISO), трейт `PlanetProvider` та демонстраційна сторінка WebAssembly.

Нічого з цього ще не реалізовано: кожен пункт — відкрите завдання в `docs/issues/`.

## Збирання й тестування

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Долучитися

Прочитайте `CONTRIBUTING.md`, виберіть у `docs/issues/` завдання з міткою `good first issue` і відкрийте pull request. Жоден внесок не буває надто малим: рядок таблиці, тест чи переклад — усе враховується.

## Незалежна реалізація

Написано за публічними специфікаціями та підручниками; жодного стороннього вихідного коду не скопійовано (див. `CLEANROOM.md`).

## Ліцензія

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Підтримка

Trade-free: без стеження й реклами. Якщо застосунок корисний, ви можете підтримати автора: https://buymeacoffee.com/echo.of.the.strings
