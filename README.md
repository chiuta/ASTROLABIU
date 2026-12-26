# ASTROLABIU — Sky-events engine: time scales, eclipses, rise/set and calendars — pure Rust, Apache-2.0.

**English** · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Version: 0.1.0-alpha.2 · Last updated: 2026-12-26

🌐 https://astrolabiu.chiuta.ro

## Status

Early skeleton (pre-alpha): the workspace builds and the tests pass in CI. Every planned feature is an open task in `docs/issues/`.

## Planned scope

- Time scales (UTC, TAI, TT) with a leap-second table, ΔT for −1999…3000 and Julian Day conversions including the 1582 switch.
- Sun position (apparent longitude and declination) and Moon position from the truncated Meeus series.
- Moon phases: next new, full and quarter moon.
- Rise, set, transit and twilight for any latitude and longitude, and solar-eclipse circumstances from Besselian elements.
- Calendars (Julian, Hebrew, Islamic tabular, Persian, ISO week), a `PlanetProvider` trait and a WebAssembly demo page.

None of this is implemented yet: each item is an open task in `docs/issues/`.

## Build and test

```bash
cargo test --workspace
cargo run -p astrolabiu-cli -- jd 2027 8 2.5
```

## Check for a new version

```bash
cargo run -p astrolabiu-cli -- check-update
```

This is the only command that uses the network, and only when you type it: it asks `api.github.com` whether a newer version exists (GitHub sees your IP address), prints the answer and downloads or installs nothing. It needs `curl`.

## Contribute

Read `CONTRIBUTING.md`, pick a task labelled `good first issue` from `docs/issues/` and open a pull request. No contribution is too small: a table row, a test or a translation counts.

## Independent implementation

Written from public specifications and textbooks; no third-party source code is copied (see `CLEANROOM.md`).

## Calitate și securitate / Quality and security

Checked locally on 2026-12-18 with Rust 1.97.0 (stable):

- `cargo fmt --all --check` — passes
- `cargo clippy --workspace --all-targets -- -D warnings` — passes
- `cargo test --workspace` — passes
- `cargo audit` — passes (0 vulnerabilities), see "Audit dependențe / Dependency audit" below; Dependabot also watches Cargo and GitHub Actions dependencies weekly.

Page quality, measured with Lighthouse 12.8.2 on `index.html` on 2026-12-18 (mobile emulation, throttled 4G, local server without compression): **Performance 97 · Accessibility 100 · Best practices 100 · SEO 92**. The only failed audit is `robots-txt`: the strict CSP (`default-src 'none'`, no `connect-src`) keeps Lighthouse from downloading `robots.txt`; the CSP was not relaxed to improve the score. The same numbers are shown in the app's "Quality and security" dialog (`index.html?calitate` or `#calitate`).

Report vulnerabilities privately, see [SECURITY.md](SECURITY.md).

## Audit dependențe / Dependency audit

Checked on 2026-12-18 with `cargo audit` 0.23.0 against the RustSec advisory database (1662 advisories, `advisory-db` commit `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 vulnerabilities, 0 warnings** (exit code 0).
- 2 crates scanned: the workspace's own `astrolabiu-core` and `astrolabiu-cli`. `Cargo.lock` holds no crates.io or git dependencies, so there was nothing to update (`cargo update` was not needed) and no major upgrade is pending.
- The result covers the current `Cargo.lock` only: re-run `cargo audit -f Cargo.lock` whenever a dependency is added or updated.

## License

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Support

Trade-free: no tracking, no ads. If it is useful, you can support the author: https://buymeacoffee.com/echo.of.the.strings
