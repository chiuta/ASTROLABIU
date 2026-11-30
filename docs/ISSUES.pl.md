# ASTROLABIU — pierwsze dziesięć zadań

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · **Polski** · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Utwórz je na GitHubie poleceniem `scripts/create-issues.sh OWNER/REPO`. Aby zająć zadanie, skomentuj zgłoszenie.

1. **Dzień juliański ↔ kalendarz: lata ujemne i przejście w 1582 r., więcej wektorów testowych** — `good first issue`, `tests`, `area:time`
   Rozszerz testy `julian_day` / `calendar_date` o przykłady Meeusa i daty p.n.e. Kryterium: ≥ 20 wektorów, wszystkie przechodzą; udokumentuj reguły proleptyczne w `docs/`.

2. **Wielomian ΔT = TT − UT (Espenak–Meeus) dla −1999…3000** — `help wanted`, `area:time`
   Zaimplementuj `delta_t(year_fraction)` na podstawie opublikowanych wielomianów kawałkami, z tabelą wartości kontrolnych i udokumentowanym zakresem błędu.

3. **Skale czasu: UTC, TAI, TT z tabelą sekund przestępnych jako danymi** — `help wanted`, `data`, `area:time`
   Dodaj `time::scales` z konwersjami oraz plik `data/leap_seconds.csv` wczytywany w czasie kompilacji (bez sieci). Dodaj test wokół sekundy przestępnej z 2016-12-31.

4. **Słońce: długość pozorna i deklinacja (Meeus, rozdz. 25, niska dokładność)** — `help wanted`, `area:sun`
   Zaimplementuj szereg o niskiej dokładności z podaną dokładnością (≈0,01°). Zweryfikuj na 5 opublikowanych wartościach.

5. **Księżyc: długość/szerokość z obciętego szeregu wyrazów okresowych (Meeus, rozdz. 47)** — `help wanted`, `area:moon`
   Umieść tabele wyrazów w `data/` jako zwykły tekst i generuj kod Rust w czasie budowania. Zweryfikuj na przykładzie z książki.

6. **Fazy Księżyca: następny nów/pełnia/kwadra (Meeus, rozdz. 49)** — `good first issue`, `area:moon`
   Zaimplementuj `next_phase(jd, Phase)`; test: nowie w 2027 r. względem opublikowanego almanachu.

7. **Wschód, zachód, górowanie i zmierzch dla szerokości/długości geograficznej** — `help wanted`, `area:riseset`
   Słońce i Księżyc; uwzględnij stałą refrakcji oraz przypadki dnia/nocy polarnej. Zwracaj czasy jako `Option`, nigdy nie wpadaj w panikę.

8. **Okoliczności zaćmienia Słońca: elementy Bessela, wielkość, czas trwania** — `help wanted`, `area:eclipse`
   Obliczaj dla zadanego zaćmienia; zweryfikuj na całkowitym zaćmieniu z 2 sierpnia 2027 względem opublikowanych danych NASA/IMCCE (zacytuj źródło w teście).

9. **Kalendarze: jeden PR na kalendarz (juliański, hebrajski, islamski tabelaryczny, perski, tydzień ISO)** — `good first issue`, `area:calendars`
   Utwórz `calendars/<name>.rs` z `from_jd` / `to_jd` i ≥ 10 testami w obie strony dla każdego. Wybierz jeden kalendarz i napisz o tym w zgłoszeniu.

10. **Cecha `PlanetProvider` i kompilacja do WebAssembly ze stroną demonstracyjną** — `help wanted`, `area:wasm`
   Zdefiniuj cechę; dostarcz testowego dostawcę nic nierobiącego; zbuduj `wasm32-unknown-unknown`; dodaj statyczną stronę w `docs/demo/` wywołującą `julian_day`.
