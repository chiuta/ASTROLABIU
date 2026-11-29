# ASTROLABIU: API and validation

Generate the full reference with `cargo doc --no-deps --open`; this page is the map.

## `astrolabiu_core`
| Item | What it does |
|---|---|
| `julian_day(year, month, day)` / `calendar_date(jd)` | Julian Day and calendar date (Meeus ch. 7; Julian calendar before 1582-10-15) |
| `eclipse::Besselian` | polynomial Besselian elements (x, y, d, l1, l2, mu, tan f1, tan f2), `t` in hours TT since `t0_jd_tt`, valid for `|t| <= 3` |
| `eclipse::Observer::new(lat, lon_east, height_m)` | place on the Earth (geodetic latitude, east longitude) |
| `eclipse::local_circumstances(&elements, &observer, delta_t)` | `Option<Local>`: C1, C2, maximum, C3, C4 (Julian Days, UT1), kind, magnitude, obscuration, Sun altitude/azimuth, duration of totality. `None` if nothing is seen (outside the window, Sun below the horizon at maximum) |
| `eclipse::ECLIPSE_2027_08_02`, `DELTA_T_2027_08_02` | elements of the total eclipse of 2 August 2027 and the Delta T (72.8 s) of its published predictions |
| `eclipse::CATALOG`, `eclipse::next_visible(after_jd, &observer)` | the embedded eclipses and "the next one seen from here" |
| `eclipse::format_jd(jd)` | `YYYY-MM-DD hh:mm:ss.s` |

Conventions, one place for all of them: longitudes east positive; `mu` computed with Delta T = 0 (as published) and corrected inside `local_circumstances` by `0.00417807 * delta_t` degrees; results are UT1 (UTC is within 0.9 s); magnitude is the fraction of the Sun's diameter covered (Meeus), so it tops out near 1.04 for this eclipse, and the NASA "magnitude" 1.07903 equals the Moon/Sun diameter ratio, `2 * magnitude - 1`; obscuration is the covered fraction of the disc area, capped at 1; the Moon's limb is a circle; sunrise and sunset circumstances are not handled.

## Command line and example
```
astrolabiu eclipse LAT LON [HEIGHT_M]
cargo run -p astrolabiu-cli --example next_eclipse -- 44.4268 26.1025     # AFTER=2028-01-01 changes the start date
```

## Tests against public, verifiable data (`cargo test`)
| Check | Reference | Tolerance |
|---|---|---|
| Elements | polynomial published by NASA/GSFC (F. Espenak), `t0` = 10:00 TD: x, y, d, l1, l2, mu, tan f | published digits (1e-5, d and mu 1e-4) |
| Greatest eclipse | NASA/GSFC: 10:06:37.4 UT1 (10:07:50.2 TD) at 25 30.2 N 33 11.0 E, central duration 6m22.64s, diameter ratio 1.07903 | 1 s, 1 s, 0.002 |
| Greatest duration | NASA/GSFC: 6m23.24s at 10:00:21.0 UT1, 26 48.8 N 31 08.0 E | 1 s |
| Local contacts, 9 places | independent direct topocentric computation from JPL DE421 (`scripts/de421_truth.py`) | 0.1 s (contacts), 1 s (maximum of partial eclipses) |
| Luxor and Cadiz | Wikipedia "Local circumstances" table (NASA/Espenak derived; the time zone is deduced) | 20 s for instants, 5 s for the duration of totality |

Honest notes:
* The elements embedded in the crate were computed from DE421 (cubic fits, residuals below 1e-7) and agree with the NASA polynomial to the published digits. The agreement with DE421 for the 9 places therefore tests the geometry code, not the ephemeris; the independent public checks are the NASA greatest-eclipse values and the table.
* The Wikipedia table lies 6 to 14 s later than DE421 for Luxor and Cadiz. The cause was not identified (city coordinates and rounding in the table are the likeliest). If you need to compare with a specific table, use its coordinates and Delta T.
* The Delta T of 72.8 s is a prediction made by the publisher; the real value will be known only after the eclipse.

## Regenerating the reference numbers
```
pip install de421 jplephem pyerfa numpy
python3 scripts/de421_truth.py elements
python3 scripts/de421_truth.py contacts 25.6872 32.6396 0
```
The script uses no network and no Rust code; it applies light time, first-order aberration and the IAU 2006 precession-nutation matrix (`pyerfa`).
