# Changelog

**English** · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Unreleased]

### Changed
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY and CLEANROOM are now complete, single-language documents in all eight languages (they were bilingual English/Romanian).
- README in English, Romanian, French, Italian, Spanish, Portuguese, German and Hungarian: new “Planned scope” section (derived from `docs/issues/`) and ISO dates.

### Added
- `eclipse` module: local circumstances (C1-C4, maximum, magnitude, obscuration, Sun altitude/azimuth) from Besselian elements, with the elements of the total eclipse of 2027-08-02, a small catalogue and `next_visible`. Tested against NASA/GSFC greatest-eclipse values, a public city table and an independent JPL DE421 computation (`scripts/de421_truth.py`, `docs/API.md`).
- `astrolabiu eclipse LAT LON [HEIGHT_M]` and the `next_eclipse` example; crate-level API documentation with a doctest, `#![warn(missing_docs)]`.
- Workspace skeleton (0.1.0-alpha.1): `astrolabiu-core` with a tested starting module, `astrolabiu-cli`, CI, contributor documents and the first ten tasks (`docs/issues/`).
