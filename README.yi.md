# ASTROLABIU — הימלישער געשעענישן־מאָטאָר: צייט־סקאַלעס, פינצטערנישן, אויפֿגאַנג און אונטערגאַנג, קאַלענדאַרן — ריין Rust, MIT.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · **ייִדיש** · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

ווערסיע: 0.1.0-alpha.1 · לעצטע דערנײַערונג: 2026-11-22

🌐 https://astrolabiu.chiuta.ro

## סטאַטוס

פֿרי סקעלעט (פּרע־אַלפֿאַ): דער ארבעט־ראַם בויט זיך און די טעסטס גײען דורך אין CI. יעדע פּלאַנירטע פֿונקציע איז אַן אָפֿענע אויפֿגאַבע אין `docs/issues/`.

## פּלאַנירטער אומפֿאַנג

- צייט־סקאַלעס (UTC, TAI, TT) מיט אַ טאַבעל פֿון שאַלט־סעקונדעס, ΔT פֿאַר −1999…3000 און קאָנװערטירונגען פֿון יוליאַנישע טעג, אײַנגערעכנט דעם איבערגאַנג פֿון 1582.
- דער שטעלע פֿון דער זון (דערשײַנענדיקער לענג און דעקלינאַציע) און דער שטעלע פֿון דער לבֿנה לױט די געקורצטע Meeus־סעריעס.
- לבֿנה־פֿאַזעס: דער קומענדיקער נײַער חודש, פֿולע לבֿנה און פֿערטלען.
- אויפֿגאַנג, אונטערגאַנג, טראַנזיט און דעמערונג פֿאַר יעדן ברײט־ און לענג־גראַד, און אומשטאַנדן פֿון זון־פֿינצטערנישן פֿון Bessel־עלעמענטן.
- קאַלענדאַרן (יוליאַניש, העברעיש, איסלאַמיש טאַבעלאַריש, פּערסיש, ISO־וואָך), אַ `PlanetProvider` trait און אַ WebAssembly דעמאָ־בלאַט.

גאָרנישט פֿון דעם איז נאָך נישט אימפּלעמענטירט: יעדער פּונקט איז אַן אָפֿענע אויפֿגאַבע אין `docs/issues/`.

## בויען און טעסטן

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## בײַטראָגן

לייענט `CONTRIBUTING.md`, קלײַבט אױס אַן אױפֿגאַבע מיט דער עטיקעט `good first issue` פֿון `docs/issues/` און עפֿנט אַ pull request. קײן בײַטראָג איז נישט צו קלײן: אַ טאַבעל־שורה, אַ טעסט אָדער אַן איבערזעצונג צײלט.

## אומאָפּהענגיקע אימפּלעמענטאַציע

געשריבן לױט עפֿנטלעכע ספּעציפֿיקאַציעס און לערנביכער; קײן דריטער־צד־קוואַל־קאָד איז נישט קאָפּירט געװאָרן (זעט `CLEANROOM.md`).

## ליצענץ

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## שטיצע

Trade-free: אָן אָפּשפּירונג, אָן רעקלאַמע. אױב עס איז נוציק, קענט איר שטיצן דעם מחבר: https://buymeacoffee.com/echo.of.the.strings
