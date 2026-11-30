# ASTROLABIU — ilk on görev

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · **Türkçe** · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Bunları GitHub'da `scripts/create-issues.sh OWNER/REPO` ile oluşturun. Üstlenmek için bir konuya yorum yazın.

1. **Jülyen Günü ↔ takvim: negatif yıllar ve 1582 geçişi, daha fazla test vektörü** — `good first issue`, `tests`, `area:time`
   `julian_day` / `calendar_date` testlerini Meeus'un çalışılmış örnekleri ve MÖ tarihlerle genişletin. Kabul ölçütü: ≥ 20 vektör, hepsi geçer; proleptik kuralları `docs/` içinde belgeleyin.

2. **−1999…3000 için ΔT = TT − UT polinomu (Espenak–Meeus)** — `help wanted`, `area:time`
   `delta_t(year_fraction)` işlevini yayımlanmış parçalı polinomlardan, kontrol değerleri tablosu ve belgelenmiş bir hata aralığıyla uygulayın.

3. **Zaman ölçekleri: veri olarak artık saniye tablosuyla UTC, TAI, TT** — `help wanted`, `data`, `area:time`
   Dönüşümlerle `time::scales` ekleyin ve derleme zamanında yüklenen bir `data/leap_seconds.csv` dosyası (ağ yok) ekleyin. 2016-12-31 artık saniyesi civarında bir test ekleyin.

4. **Güneş: görünür boylam ve dik açıklık (Meeus böl. 25, düşük duyarlık)** — `help wanted`, `area:sun`
   Düşük duyarlıklı seriyi belirtilen doğruluğuyla (≈0,01°) uygulayın. Yayımlanmış 5 değere karşı doğrulayın.

5. **Ay: kesilmiş periyodik terim serisinden boylam/enlem (Meeus böl. 47)** — `help wanted`, `area:moon`
   Terim tablolarını `data/` altına düz metin olarak koyun ve derleme zamanında Rust üretin. Kitaptaki çalışılmış örneğe karşı doğrulayın.

6. **Ay evreleri: sonraki yeni/dolunay/dördün (Meeus böl. 49)** — `good first issue`, `area:moon`
   `next_phase(jd, Phase)` işlevini uygulayın; test: 2027'nin yeni ayları ile yayımlanmış bir almanak karşılaştırması.

7. **Bir enlem/boylam için doğuş, batış, meridyen geçişi ve alacakaranlık** — `help wanted`, `area:riseset`
   Güneş ve Ay; kırılma sabitini ve kutup gündüzü/gecesi durumlarını ekleyin. `Option` zamanlar döndürün, asla panik yapmayın.

8. **Güneş tutulması koşulları: Bessel elemanları, büyüklük, süre** — `help wanted`, `area:eclipse`
   Verilen bir tutulma için hesaplayın; 2 Ağustos 2027 tam tutulmasında yayımlanmış NASA/IMCCE rakamlarına karşı doğrulayın (kaynağı testte belirtin).

9. **Takvimler: takvim başına bir PR (Jülyen, İbrani, tablolu Hicri, Fars, ISO haftası)** — `good first issue`, `area:calendars`
   `from_jd` / `to_jd` ile `calendars/<name>.rs` oluşturun ve her biri için ≥ 10 gidiş-dönüş testi ekleyin. Bir takvim seçin ve konuda belirtin.

10. **`PlanetProvider` trait'i ve demo sayfalı bir WebAssembly derlemesi** — `help wanted`, `area:wasm`
   Trait'i tanımlayın; işlem yapmayan bir test sağlayıcısı sunun; `wasm32-unknown-unknown` derleyin; `docs/demo/` altında `julian_day` işlevini çağıran statik bir sayfa ekleyin.
