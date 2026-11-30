# ASTROLABIU — prvih deset zadataka

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · **Hrvatski** · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Izradite ih na GitHubu pomoću `scripts/create-issues.sh OWNER/REPO`. Komentirajte issue da biste ga preuzeli.

1. **Julijanski dan ↔ kalendar: negativne godine i prijelaz 1582., više testnih vektora** — `good first issue`, `tests`, `area:time`
   Proširiti testove za `julian_day` / `calendar_date` Meeusovim razrađenim primjerima i datumima prije Krista. Kriterij prihvaćanja: ≥ 20 vektora, svi prolaze; dokumentirati prolaptička pravila u `docs/`.

2. **Polinom ΔT = TT − UT (Espenak–Meeus) za −1999…3000** — `help wanted`, `area:time`
   Implementirati `delta_t(year_fraction)` iz objavljenih odsječnih polinoma, s tablicom kontrolnih vrijednosti i dokumentiranim rasponom pogreške.

3. **Vremenske skale: UTC, TAI, TT s tablicom prijestupnih sekundi kao podacima** — `help wanted`, `data`, `area:time`
   Dodati `time::scales` s pretvorbama i datoteku `data/leap_seconds.csv` koja se učitava pri kompilaciji (bez mreže). Uključiti test oko prijestupne sekunde 2016-12-31.

4. **Sunce: prividna longitudina i deklinacija (Meeus, pogl. 25, niska preciznost)** — `help wanted`, `area:sun`
   Implementirati nisko precizan red s navedenom točnošću (≈0,01°). Validirati prema 5 objavljenih vrijednosti.

5. **Mjesec: longitudina/latituda iz skraćenog reda periodičnih članova (Meeus, pogl. 47)** — `help wanted`, `area:moon`
   Tablice članova staviti u `data/` kao običan tekst i generirati Rust pri izgradnji. Validirati prema razrađenom primjeru iz knjige.

6. **Mjesečeve mijene: sljedeći mladi/puni mjesec i kvartovi (Meeus, pogl. 49)** — `good first issue`, `area:moon`
   Implementirati `next_phase(jd, Phase)`; test: mladi mjeseci 2027. prema objavljenom almanahu.

7. **Izlazak, zalazak, prolaz i sumrak za geografsku širinu/dužinu** — `help wanted`, `area:riseset`
   Sunce i Mjesec; uključiti konstantu refrakcije te slučajeve polarnog dana/noći. Vraćati `Option` vremena, nikad ne paničariti.

8. **Okolnosti pomrčine Sunca: Besselovi elementi, magnituda, trajanje** — `help wanted`, `area:eclipse`
   Izračunati za zadanu pomrčinu; validirati na potpunoj pomrčini 2. kolovoza 2027. prema objavljenim podacima NASA-e/IMCCE-a (navesti izvor u testu).

9. **Kalendari: jedan PR po kalendaru (julijanski, hebrejski, islamski tablični, perzijski, ISO tjedan)** — `good first issue`, `area:calendars`
   Izraditi `calendars/<name>.rs` s `from_jd` / `to_jd` i ≥ 10 testova povratne pretvorbe za svaki. Odaberite jedan kalendar i navedite to u issueu.

10. **Trait `PlanetProvider` i WebAssembly izgradnja s demo stranicom** — `help wanted`, `area:wasm`
   Definirati trait; dodati testnog providera koji ne radi ništa; izgraditi za `wasm32-unknown-unknown`; dodati statičnu stranicu u `docs/demo/` koja poziva `julian_day`.
