# Jurnal de modificări

[English](CHANGELOG.md) · **Română** · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Nelansat]

### Modificat
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY și CLEANROOM sunt acum documente complete, într-o singură limbă, în toate cele opt limbi (înainte erau bilingve engleză/română).
- README în engleză, română, franceză, italiană, spaniolă, portugheză, germană și maghiară: secțiune nouă „Domeniu planificat” (derivată din `docs/issues/`) și date ISO.

### Adăugat
- Modulul `eclipse`: circumstanțe locale (C1–C4, maxim, magnitudine, obscurație, altitudinea/azimutul Soarelui) din elementele Bessel, cu elementele eclipsei totale din 2027-08-02, un mic catalog și `next_visible`. Testat față de valorile NASA/GSFC pentru eclipsa maximă, un tabel public de orașe și un calcul independent din JPL DE421 (`scripts/de421_truth.py`, `docs/API.md`).
- `astrolabiu eclipse LAT LON [ÎNĂLȚIME_M]` și exemplul `next_eclipse`; documentație API la nivel de crate cu doctest, `#![warn(missing_docs)]`.
- Schelet de workspace (0.1.0-alpha.1): `astrolabiu-core` cu un modul de pornire testat, `astrolabiu-cli`, CI, documente pentru contribuitori și primele zece sarcini (`docs/issues/`).
