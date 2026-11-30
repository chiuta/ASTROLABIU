# ASTROLABIU — Silnik zdarzeń na niebie: skale czasu, zaćmienia, wschód i zachód oraz kalendarze — czysty Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Wersja: 0.1.0-alpha.1 · Ostatnia aktualizacja: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Stan

Wczesny szkielet (pre-alfa): przestrzeń robocza się buduje, a testy przechodzą w CI. Każda planowana funkcja to otwarte zadanie w `docs/issues/`.

## Planowany zakres

- Skale czasu (UTC, TAI, TT) z tabelą sekund przestępnych, ΔT dla −1999…3000 oraz konwersje dni juliańskich, w tym przejście z 1582 roku.
- Położenie Słońca (pozorna długość i deklinacja) oraz położenie Księżyca z skróconych szeregów Meeusa.
- Fazy Księżyca: najbliższy nów, pełnia i kwadry.
- Wschód, zachód, przejście przez południk i zmierzch dla dowolnej szerokości i długości geograficznej oraz okoliczności zaćmień Słońca z elementów Bessela.
- Kalendarze (juliański, hebrajski, islamski tabelaryczny, perski, tydzień ISO), trait `PlanetProvider` i strona demonstracyjna WebAssembly.

Nic z tego nie jest jeszcze zaimplementowane: każdy punkt to otwarte zadanie w `docs/issues/`.

## Budowanie i testowanie

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Współtworzenie

Przeczytaj `CONTRIBUTING.md`, wybierz z `docs/issues/` zadanie z etykietą `good first issue` i otwórz pull request. Żaden wkład nie jest za mały: wiersz tabeli, test czy tłumaczenie się liczy.

## Niezależna implementacja

Napisane na podstawie publicznych specyfikacji i podręczników; nie skopiowano żadnego kodu źródłowego stron trzecich (zob. `CLEANROOM.md`).

## Licencja

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Wsparcie

Trade-free: bez śledzenia, bez reklam. Jeśli jest to dla Ciebie przydatne, możesz wesprzeć autora: https://buymeacoffee.com/echo.of.the.strings
