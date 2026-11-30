# ASTROLABIU — Gök olayları motoru: zaman ölçekleri, tutulmalar, doğuş/batış ve takvimler — saf Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Sürüm: 0.1.0-alpha.1 · Son güncelleme: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## Durum

Erken iskelet (alfa öncesi): çalışma alanı derleniyor ve testler CI'da geçiyor. Planlanan her özellik `docs/issues/` içinde açık bir görevdir.

## Planlanan kapsam

- Artık saniye tablosuyla zaman ölçekleri (UTC, TAI, TT), −1999…3000 için ΔT ve 1582 geçişi dahil Jülyen Günü dönüşümleri.
- Kısaltılmış Meeus serilerinden Güneş konumu (görünür boylam ve sapma) ve Ay konumu.
- Ay evreleri: sonraki yeni ay, dolunay ve dördün.
- Herhangi bir enlem ve boylam için doğuş, batış, meridyen geçişi ve alacakaranlık ile Bessel elemanlarından güneş tutulması koşulları.
- Takvimler (Jülyen, İbrani, tablo esaslı İslami, Farsça, ISO haftası), bir `PlanetProvider` trait'i ve bir WebAssembly demo sayfası.

Bunların hiçbiri henüz uygulanmadı: her madde `docs/issues/` içinde açık bir görevdir.

## Derleme ve test

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Katkıda bulunun

`CONTRIBUTING.md` dosyasını okuyun, `docs/issues/` içinden `good first issue` etiketli bir görev seçin ve bir pull request açın. Hiçbir katkı küçük değildir: bir tablo satırı, bir test ya da bir çeviri de sayılır.

## Bağımsız uygulama

Kamuya açık şartnamelerden ve ders kitaplarından yazılmıştır; hiçbir üçüncü taraf kaynak kodu kopyalanmamıştır (bkz. `CLEANROOM.md`).

## Lisans

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Destek

Trade-free: izleme yok, reklam yok. Faydalı bulduysanız yazara destek olabilirsiniz: https://buymeacoffee.com/echo.of.the.strings
