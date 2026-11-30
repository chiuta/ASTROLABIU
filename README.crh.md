# ASTROLABIU — Kök ışlerinin motoru: zaman ölçekleri, tutulmalar, doğuş/batış ve takvimler — saf Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versiya: 0.1.0-alpha.1 · Soñki yañartma: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Alet

Erte iskelet (alfa aldı): çalışma alanı yığıla ve testler CI'de keçe. Planlanğan er bir imkân `docs/issues/` içinde açıq bir vazifedir.

## Planlanğan kenişlik

- Ekstra saniye tablosı ile zaman ölçekleri (UTC, TAI, TT), −1999…3000 içün ΔT ve 1582 keçişi dail Yulian Küni tebdil etmeleri.
- Qısqartılğan Meeus sıralarından Küneş mevkii (körünür boylam ve meyil) ve Ay mevkii.
- Ay fazaları: kelecek yañı ay, tolu ay ve çeyrekler.
- Er bir enlem ve boylam içün doğuş, batış, meridian keçişi ve alacaqaranlıq ile Bessel elementlerinden küneş tutulması şartları.
- Takvimler (Yulian, yahudiy, cedvel esaslı islâm, farsça, ISO afta), bir `PlanetProvider` trait'i ve bir WebAssembly demo saifesi.

Bunlardan hiç biri daa tatbiq etilmegen: er bir madde `docs/issues/` içinde açıq bir vazifedir.

## Yığmaq ve sınamaq

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Qatqı qoşuñız

`CONTRIBUTING.md` dosyasını oquñız, `docs/issues/` içinden `good first issue` etiketli bir vazife saylañız ve bir pull request açıñız. Hiç bir qatqı küçük degildir: bir cedvel satırı, bir test yaki bir tercime de sayılır.

## Serbest tatbiq

Açıq şartnamelerden ve derslıklerden yazılğandır; üçünci taraf menba kodı kopiyalanmağan (bakıñız `CLEANROOM.md`).

## Lisenziya

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Destek

Trade-free: közetüv yoq, reklâma yoq. Faydalı bulsañız, müellifke destek olabilirsiñiz: https://buymeacoffee.com/echo.of.the.strings
