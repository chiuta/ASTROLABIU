# ASTROLABIU — Motore di eventi celesti: scale del tempo, eclissi, sorgere/tramonto e calendari — Rust puro, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · **Italiano** · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versione: 0.1.0-alpha.1 · Ultimo aggiornamento: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Stato

Scheletro iniziale (pre-alfa): il workspace compila e i test passano in CI. Ogni funzione prevista è un'attività aperta in `docs/issues/`.

## Ambito previsto

- Scale dei tempi (UTC, TAI, TT) con tabella dei secondi intercalari, ΔT per −1999…3000 e conversioni in giorno giuliano, incluso il passaggio del 1582.
- Posizione del Sole (longitudine apparente e declinazione) e della Luna dalla serie di Meeus troncata.
- Fasi lunari: prossima luna nuova, piena e quarti.
- Alba, tramonto, transito e crepuscolo per qualsiasi latitudine e longitudine, e circostanze delle eclissi solari dagli elementi di Bessel.
- Calendari (giuliano, ebraico, islamico tabulare, persiano, settimana ISO), un trait `PlanetProvider` e una pagina dimostrativa WebAssembly.

Nulla di tutto ciò è ancora implementato: ogni voce è un compito aperto in `docs/issues/`.

## Compilare e testare

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Contribuire

Leggi `CONTRIBUTING.md`, scegli un'attività con etichetta `good first issue` in `docs/issues/` e apri una pull request. Nessun contributo è troppo piccolo: una riga di tabella, un test o una traduzione contano.

## Implementazione indipendente

Scritta a partire da specifiche pubbliche e manuali; nessun codice sorgente di terzi è stato copiato (vedi `CLEANROOM.md`).

## Licenza

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Sostegno

Trade-free: niente tracciamento, niente pubblicità. Se ti è utile, puoi sostenere l'autore: https://buymeacoffee.com/echo.of.the.strings
