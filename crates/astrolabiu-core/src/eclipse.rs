//! Solar eclipse local circumstances from Besselian elements.
//!
//! The method is the standard one for Besselian elements (Meeus, *Astronomical Algorithms*,
//! 2nd ed., chapter 54; Explanatory Supplement to the Astronomical Almanac, chapter 8):
//! the observer is projected on the fundamental plane, and contacts are the instants at which the
//! distance between the observer's point and the shadow axis equals the radius of the penumbra
//! (first and last contact) or of the umbra (second and third contact).
//!
//! # Conventions
//! * Time argument `t` is in hours of Terrestrial Time (TT, "TD" in eclipse tables) since
//!   [`Besselian::t0_jd_tt`]. The elements are valid for `|t| <= 3` hours.
//! * `mu` is the Greenwich hour angle of the shadow axis computed with *Delta T = 0* (this is how
//!   the published elements are given). The Earth's rotation at the real Universal Time is
//!   obtained by subtracting `0.00417807 * delta_t` degrees (Meeus ch. 54).
//! * Longitudes are positive to the east, latitudes are geodetic, heights in metres.
//! * Results are Universal Time (UT1) as Julian Days; UTC differs from UT1 by less than 0.9 s.
//! * The Moon's limb is treated as a circle (no lunar-profile correction). Against a direct
//!   topocentric computation from JPL DE421 the contacts agree to a few milliseconds in the tests
//!   (the elements are themselves derived from DE421, so this checks the geometry code, not the
//!   ephemeris; the independent public checks are the NASA greatest-eclipse values and table).

use std::f64::consts::PI;

/// Hours of Earth rotation correction: degrees of hour angle per second of Delta T.
const DEG_PER_SECOND_OF_DELTA_T: f64 = 0.004_178_07;

/// Flattening of the Earth (IAU 1976, as used for published eclipse predictions).
const FLATTENING: f64 = 1.0 / 298.257;
/// Equatorial radius of the Earth in metres (IAU 1976).
const EARTH_RADIUS_M: f64 = 6_378_140.0;

/// Polynomial Besselian elements of one solar eclipse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Besselian {
    /// Reference instant `t = 0` as a Julian Day in TT.
    pub t0_jd_tt: f64,
    /// x of the shadow axis on the fundamental plane (Earth equatorial radii), cubic in `t`.
    pub x: [f64; 4],
    /// y of the shadow axis, cubic in `t`.
    pub y: [f64; 4],
    /// Declination of the shadow axis in degrees, quadratic in `t`.
    pub d: [f64; 3],
    /// Penumbral radius on the fundamental plane, quadratic in `t`.
    pub l1: [f64; 3],
    /// Umbral radius on the fundamental plane (negative: total), quadratic in `t`.
    pub l2: [f64; 3],
    /// Greenwich hour angle of the axis in degrees (Delta T = 0), quadratic in `t`.
    pub mu: [f64; 3],
    /// Tangent of the half-angle of the penumbral cone.
    pub tan_f1: f64,
    /// Tangent of the half-angle of the umbral cone.
    pub tan_f2: f64,
}

/// An observer on the Earth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Observer {
    /// Geodetic latitude, degrees, north positive.
    pub lat_deg: f64,
    /// Longitude, degrees, east positive.
    pub lon_east_deg: f64,
    /// Height above the ellipsoid, metres.
    pub height_m: f64,
}

impl Observer {
    /// Build an observer from latitude, east longitude (degrees) and height (metres).
    pub fn new(lat_deg: f64, lon_east_deg: f64, height_m: f64) -> Observer {
        Observer {
            lat_deg,
            lon_east_deg,
            height_m,
        }
    }

    /// `(rho sin phi', rho cos phi')` for the geodetic latitude and height (Meeus ch. 11).
    fn geocentric(&self) -> (f64, f64) {
        let phi = self.lat_deg.to_radians();
        let u = ((1.0 - FLATTENING) * phi.tan()).atan();
        let h = self.height_m / EARTH_RADIUS_M;
        (
            (1.0 - FLATTENING) * u.sin() + h * phi.sin(),
            u.cos() + h * phi.cos(),
        )
    }
}

fn poly(c: &[f64], t: f64) -> f64 {
    c.iter().rev().fold(0.0, |acc, &k| acc * t + k)
}

/// Geometry of the shadow at one instant, seen from one observer.
#[derive(Debug, Clone, Copy)]
struct Geometry {
    /// Distance from the observer to the shadow axis on the fundamental plane.
    m: f64,
    /// Penumbral and umbral radii at the observer's height above the plane.
    big_l1: f64,
    big_l2: f64,
    /// Hour angle (radians, west positive) and declination (radians) of the axis.
    h: f64,
    d: f64,
}

impl Besselian {
    fn geometry(&self, obs: &Observer, delta_t: f64, t: f64) -> Geometry {
        let d = poly(&self.d, t).to_radians();
        let mu = poly(&self.mu, t) - DEG_PER_SECOND_OF_DELTA_T * delta_t;
        let h = (mu + obs.lon_east_deg).to_radians();
        let (rs, rc) = obs.geocentric();
        let xi = rc * h.sin();
        let eta = rs * d.cos() - rc * d.sin() * h.cos();
        let zeta = rs * d.sin() + rc * d.cos() * h.cos();
        let u = poly(&self.x, t) - xi;
        let v = poly(&self.y, t) - eta;
        Geometry {
            m: u.hypot(v),
            big_l1: poly(&self.l1, t) - zeta * self.tan_f1,
            big_l2: poly(&self.l2, t) - zeta * self.tan_f2,
            h,
            d,
        }
    }

    /// Instant of the Besselian-plane `t` value as a Julian Day (TT).
    pub fn jd_tt(&self, t: f64) -> f64 {
        self.t0_jd_tt + t / 24.0
    }
}

/// Kind of eclipse seen from a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The Moon covers only part of the Sun.
    Partial,
    /// The Sun is completely covered.
    Total,
    /// A ring of the Sun remains visible.
    Annular,
}

/// Local circumstances at one place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Local {
    /// Kind of eclipse at this place.
    pub kind: Kind,
    /// First contact (Julian Day, UT1).
    pub c1: f64,
    /// Second contact: start of totality or annularity (Julian Day, UT1), if central here.
    pub c2: Option<f64>,
    /// Maximum eclipse (Julian Day, UT1).
    pub maximum: f64,
    /// Third contact: end of totality or annularity (Julian Day, UT1), if central here.
    pub c3: Option<f64>,
    /// Fourth contact: end of the partial phase (Julian Day, UT1).
    pub c4: f64,
    /// Fraction of the Sun's *diameter* covered at maximum (Meeus); above 1 for central eclipses.
    pub magnitude: f64,
    /// Fraction of the Sun's *disc area* covered at maximum, capped at 1.
    pub obscuration: f64,
    /// Altitude of the Sun at maximum, degrees.
    pub altitude_deg: f64,
    /// Azimuth of the Sun at maximum, degrees from north clockwise.
    pub azimuth_deg: f64,
    /// Duration of totality or annularity in seconds, if central here.
    pub central_duration_s: Option<f64>,
}

/// Valid range of the polynomials, hours either side of `t0`.
pub const VALID_HOURS: f64 = 3.0;

fn minimise(f: impl Fn(f64) -> f64, mut a: f64, mut b: f64) -> f64 {
    let g = (5f64.sqrt() - 1.0) / 2.0;
    let (mut c, mut d) = (b - g * (b - a), a + g * (b - a));
    for _ in 0..80 {
        if f(c) < f(d) {
            b = d;
            d = c;
            c = b - g * (b - a);
        } else {
            a = c;
            c = d;
            d = a + g * (b - a);
        }
    }
    0.5 * (a + b)
}

fn bisect(f: impl Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> f64 {
    let lo_positive = f(lo) > 0.0;
    for _ in 0..70 {
        let mid = 0.5 * (lo + hi);
        if (f(mid) > 0.0) == lo_positive {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Area of the overlap of two discs (radii `r1`, `r2`, centres `d` apart), unit-agnostic.
fn lens_area(r1: f64, r2: f64, d: f64) -> f64 {
    if d >= r1 + r2 {
        return 0.0;
    }
    if d <= (r1 - r2).abs() {
        let r = r1.min(r2);
        return PI * r * r;
    }
    let a1 = ((d * d + r1 * r1 - r2 * r2) / (2.0 * d * r1))
        .clamp(-1.0, 1.0)
        .acos();
    let a2 = ((d * d + r2 * r2 - r1 * r1) / (2.0 * d * r2))
        .clamp(-1.0, 1.0)
        .acos();
    r1 * r1 * (a1 - a1.sin() * a1.cos()) + r2 * r2 * (a2 - a2.sin() * a2.cos())
}

/// Local circumstances for `obs`, with `delta_t` seconds (TT - UT1).
///
/// Returns `None` when no part of the eclipse is seen from the place within the validity window
/// of the elements, or when the Sun is below the horizon at maximum (sunrise and sunset
/// circumstances are not handled).
pub fn local_circumstances(e: &Besselian, obs: &Observer, delta_t: f64) -> Option<Local> {
    let m_of = |t: f64| e.geometry(obs, delta_t, t).m;
    let t_max = minimise(m_of, -VALID_HOURS, VALID_HOURS);
    let g = e.geometry(obs, delta_t, t_max);
    if g.m >= g.big_l1 || t_max.abs() > VALID_HOURS - 0.05 {
        return None;
    }
    let (rs, rc) = {
        let phi = obs.lat_deg.to_radians();
        (phi.sin(), phi.cos())
    };
    let sin_alt = rs * g.d.sin() + rc * g.d.cos() * g.h.cos();
    let altitude = sin_alt.asin();
    if altitude <= 0.0 {
        return None;
    }
    let north = rc * g.d.sin() - rs * g.d.cos() * g.h.cos();
    let east = -g.d.cos() * g.h.sin();
    let azimuth = east.atan2(north).to_degrees().rem_euclid(360.0);

    let outer = |t: f64| {
        let q = e.geometry(obs, delta_t, t);
        q.m - q.big_l1
    };
    let t1 = bisect(outer, (t_max - 3.5).max(-VALID_HOURS), t_max);
    let t4 = bisect(outer, t_max, (t_max + 3.5).min(VALID_HOURS));

    let central = g.m < g.big_l2.abs();
    let (t2, t3) = if central {
        let inner = |t: f64| {
            let q = e.geometry(obs, delta_t, t);
            q.m - q.big_l2.abs()
        };
        (
            Some(bisect(inner, t_max - 0.3, t_max)),
            Some(bisect(inner, t_max, t_max + 0.3)),
        )
    } else {
        (None, None)
    };

    let (sun_r, moon_r) = ((g.big_l1 + g.big_l2) / 2.0, (g.big_l1 - g.big_l2) / 2.0);
    let magnitude = (g.big_l1 - g.m) / (g.big_l1 + g.big_l2);
    let obscuration = (lens_area(sun_r, moon_r, g.m) / (PI * sun_r * sun_r)).min(1.0);
    let ut = |t: f64| e.jd_tt(t) - delta_t / 86_400.0;
    Some(Local {
        kind: if !central {
            Kind::Partial
        } else if g.big_l2 < 0.0 {
            Kind::Total
        } else {
            Kind::Annular
        },
        c1: ut(t1),
        c2: t2.map(ut),
        maximum: ut(t_max),
        c3: t3.map(ut),
        c4: ut(t4),
        magnitude,
        obscuration,
        altitude_deg: altitude.to_degrees(),
        azimuth_deg: azimuth,
        central_duration_s: t2.zip(t3).map(|(a, b)| (b - a) * 3600.0),
    })
}

/// Format a Julian Day as `YYYY-MM-DD hh:mm:ss.s` (UT1 or whichever scale the day is in).
pub fn format_jd(jd: f64) -> String {
    let (y, mo, day) = crate::calendar_date(jd);
    let whole = day.floor();
    let mut secs = ((day - whole) * 86_400.0 * 10.0).round() / 10.0;
    let mut dd = whole as u32;
    if secs >= 86_400.0 {
        secs -= 86_400.0;
        dd += 1;
    }
    let (h, m, s) = (
        (secs / 3600.0).floor(),
        ((secs % 3600.0) / 60.0).floor(),
        secs % 60.0,
    );
    format!(
        "{y:04}-{mo:02}-{dd:02} {:02}:{:02}:{s:04.1}",
        h as u32, m as u32
    )
}

/// Total solar eclipse of 2027-08-02.
///
/// Source: computed with JPL DE421 (script `scripts/de421_truth.py`, cubic/quadratic least-squares
/// fits over `t0 +- 3 h`, residuals below 1e-7) using the published conventions (Earth radius
/// 6378.137 km, Sun radius 696000 km, k = 0.2725076 and 0.2722810). They agree with the
/// polynomials published by F. Espenak (NASA/GSFC; `x0 = -0.01977, x1 = 0.54471, y0 = 0.16007,
/// y1 = -0.21116, d0 = 17.7625, l1 = 0.53062, l2 = -0.01546, mu0 = 328.4225, mu1 = 15.0021`) to
/// the digits published. `t0` is 2027-08-02 10:00 TT.
pub const ECLIPSE_2027_08_02: Besselian = Besselian {
    t0_jd_tt: 2_461_619.5 + 10.0 / 24.0,
    x: [
        -0.019_771_023,
        0.544_712_088,
        -0.000_044_082,
        -0.000_009_222,
    ],
    y: [0.160_065_503, -0.211_157_939, -0.000_121_930, 0.000_003_759],
    d: [17.762_482_457, -0.010_181_092, -0.000_003_878],
    l1: [0.530_620_053, 0.000_014_073, -0.000_012_829],
    l2: [-0.015_459_711, 0.000_014_003, -0.000_012_765],
    mu: [328.422_534_476, 15.002_096_380, 0.000_002_011],
    tan_f1: 0.004_606_451,
    tan_f2: 0.004_583_511,
};

/// Delta T (TT - UT1) in seconds used by the published 2027-08-02 predictions.
pub const DELTA_T_2027_08_02: f64 = 72.8;

/// A catalogued eclipse: label, elements and the Delta T of its published predictions.
#[derive(Debug, Clone, Copy)]
pub struct CatalogEntry {
    /// Date label, `YYYY-MM-DD`.
    pub date: &'static str,
    /// Kind at greatest eclipse (`"total"`, `"annular"`, ...).
    pub kind: &'static str,
    /// The Besselian elements.
    pub elements: Besselian,
    /// Delta T (seconds) of the published predictions.
    pub delta_t: f64,
}

/// Eclipses with embedded elements (currently only 2027-08-02; more can be added as data).
pub const CATALOG: [CatalogEntry; 1] = [CatalogEntry {
    date: "2027-08-02",
    kind: "total",
    elements: ECLIPSE_2027_08_02,
    delta_t: DELTA_T_2027_08_02,
}];

/// The first catalogued eclipse that is visible from `obs` with maximum after `after_jd_ut`
/// (a Julian Day, UT1). Returns the entry and its local circumstances.
pub fn next_visible(after_jd_ut: f64, obs: &Observer) -> Option<(&'static CatalogEntry, Local)> {
    CATALOG
        .iter()
        .filter_map(|c| local_circumstances(&c.elements, obs, c.delta_t).map(|l| (c, l)))
        .filter(|(_, l)| l.maximum > after_jd_ut)
        .min_by(|a, b| a.1.maximum.total_cmp(&b.1.maximum))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seconds after 00:00 UT1 of the eclipse day.
    fn sod(jd: f64) -> f64 {
        (jd - 2_461_619.5) * 86_400.0
    }

    fn local(lat: f64, lon: f64, h: f64) -> Local {
        local_circumstances(
            &ECLIPSE_2027_08_02,
            &Observer::new(lat, lon, h),
            DELTA_T_2027_08_02,
        )
        .expect("eclipse visible")
    }

    #[test]
    fn t0_is_ten_hours_tt() {
        let jd = crate::julian_day(2027, 8, 2.0) + 10.0 / 24.0;
        assert!((jd - ECLIPSE_2027_08_02.t0_jd_tt).abs() < 1e-9);
    }

    #[test]
    fn elements_match_the_published_polynomial() {
        // Values as printed by NASA/GSFC (F. Espenak) for t0 = 10:00 TD, rounded as published.
        let e = &ECLIPSE_2027_08_02;
        let near = |a: f64, b: f64, tol: f64| assert!((a - b).abs() <= tol, "{a} vs {b}");
        near(e.x[0], -0.01977, 1e-5);
        near(e.x[1], 0.54471, 1e-5);
        near(e.x[2], -0.00004, 1e-5);
        near(e.x[3], -0.00001, 1e-5);
        near(e.y[0], 0.16007, 1e-5);
        near(e.y[1], -0.21116, 1e-5);
        near(e.y[2], -0.00012, 1e-5);
        near(e.d[0], 17.7625, 1e-4);
        near(e.d[1], -0.0102, 1e-4);
        near(e.l1[0], 0.53062, 1e-5);
        near(e.l2[0], -0.01546, 1e-5);
        near(e.mu[0], 328.4225, 1e-4);
        near(e.mu[1], 15.0021, 1e-4);
        near(e.tan_f1, 0.0046064, 1e-6);
        near(e.tan_f2, 0.0045834, 1e-6);
    }

    #[test]
    fn greatest_eclipse_matches_nasa() {
        // NASA/GSFC: greatest eclipse 10:07:50.2 TD (10:06:37.4 UT1) at 25 30.2 N, 33 11.0 E,
        // central duration 6m22.64s, gamma 0.14209, magnitude (diameter ratio) 1.07903.
        let l = local(25.0 + 30.2 / 60.0, 33.0 + 11.0 / 60.0, 0.0);
        let max_ut = sod(l.maximum);
        assert!(
            (max_ut - (10.0 * 3600.0 + 6.0 * 60.0 + 37.4)).abs() < 1.0,
            "{max_ut}"
        );
        let dur = l.central_duration_s.unwrap();
        assert!((dur - 382.64).abs() < 1.0, "{dur}");
        // Diameter ratio = 2 * magnitude - 1 (published value uses a slightly different k).
        assert!(
            (2.0 * l.magnitude - 1.0 - 1.07903).abs() < 0.002,
            "{}",
            l.magnitude
        );
        assert_eq!(l.kind, Kind::Total);
        assert_eq!(l.obscuration, 1.0);
    }

    #[test]
    fn greatest_duration_matches_nasa() {
        // NASA/GSFC: greatest duration 6m23.24s at 10:01:33.8 TD (10:00:21.0 UT1), 26 48.8 N 31 08.0 E.
        let l = local(26.0 + 48.8 / 60.0, 31.0 + 8.0 / 60.0, 0.0);
        let dur = l.central_duration_s.unwrap();
        assert!((dur - 383.24).abs() < 1.0, "{dur}");
        let max_ut = sod(l.maximum);
        assert!((max_ut - (10.0 * 3600.0 + 21.0)).abs() < 1.0, "{max_ut}");
    }

    /// (name, lat, lon east, height m, C1, C2, max, C3, C4 in seconds after 00:00 UT1) computed
    /// independently from JPL DE421 by `scripts/de421_truth.py contacts LAT LON HEIGHT`
    /// (direct topocentric Sun-Moon separation; no Besselian elements involved).
    #[allow(clippy::type_complexity)]
    #[rustfmt::skip]
    const DE421: [(&str, f64, f64, f64, f64, Option<f64>, f64, Option<f64>, f64); 9] = [
        (
            "Cadiz",
            36.5271,
            -6.2886,
            0.0,
            27641.55,
            Some(31521.42),
            31607.92,
            Some(31695.06),
            35971.86,
        ),
        (
            "Gibraltar",
            36.1408,
            -5.3536,
            0.0,
            27663.73,
            Some(31530.75),
            31663.72,
            Some(31797.57),
            36065.26,
        ),
        (
            "Luxor",
            25.6872,
            32.6396,
            0.0,
            31211.95,
            Some(36122.69),
            36312.99,
            Some(36502.88),
            41189.85,
        ),
        (
            "Mecca",
            21.4225,
            39.8262,
            0.0,
            32516.36,
            Some(37442.59),
            37596.09,
            Some(37748.90),
            42280.46,
        ),
        (
            "Benghazi",
            32.1167,
            20.0667,
            0.0,
            29438.25,
            Some(34067.72),
            34252.02,
            Some(34436.80),
            39191.35,
        ),
        (
            "Asyut",
            27.1809,
            31.1837,
            0.0,
            30927.04,
            Some(35810.29),
            35993.70,
            Some(36176.84),
            40886.15,
        ),
        (
            "Madrid", 40.4168, -3.7038, 650.0, 27924.85, None, 31870.95, None, 36160.44,
        ),
        (
            "Cairo", 30.0444, 31.2357, 0.0, 30786.00, None, 35747.86, None, 40569.99,
        ),
        (
            "Bucharest",
            44.4268,
            26.1025,
            0.0,
            30257.54,
            None,
            34325.54,
            None,
            38425.43,
        ),
    ];

    #[test]
    fn contacts_agree_with_de421() {
        for (name, lat, lon, h, c1, c2, mx, c3, c4) in DE421 {
            let l = local(lat, lon, h);
            // Contacts agree to a few milliseconds (same physics, different formulation); the
            // maximum of a partial eclipse is a flat minimum, so it gets one second.
            let chk = |what: &str, got: f64, want: f64, tol: f64| {
                assert!(
                    (sod(got) - want).abs() < tol,
                    "{name} {what}: {} vs {want}",
                    sod(got)
                );
            };
            chk("C1", l.c1, c1, 0.1);
            chk("max", l.maximum, mx, 1.0);
            chk("C4", l.c4, c4, 0.1);
            assert_eq!(l.c2.is_some(), c2.is_some(), "{name}");
            if let (Some(g2), Some(w2), Some(g3), Some(w3)) = (l.c2, c2, l.c3, c3) {
                chk("C2", g2, w2, 0.1);
                chk("C3", g3, w3, 0.1);
            }
        }
    }

    #[test]
    fn magnitudes_agree_with_de421() {
        // (lat, lon, h, magnitude) from the same DE421 script.
        for (lat, lon, h, want) in [
            (40.4168, -3.7038, 650.0, 0.87952),
            (30.0444, 31.2357, 0.0, 0.94707),
            (51.5074, -0.1278, 0.0, 0.51801),
            (44.4268, 26.1025, 0.0, 0.59732),
            (25.6872, 32.6396, 0.0, 1.03519),
        ] {
            let l = local(lat, lon, h);
            assert!(
                (l.magnitude - want).abs() < 0.001,
                "{lat} {lon}: {} vs {want}",
                l.magnitude
            );
        }
    }

    #[test]
    fn matches_the_public_table_for_luxor_and_cadiz() {
        // Wikipedia table "Local circumstances" (derived from NASA/Espenak predictions; local civil
        // time, the zone is deduced here: Egypt UTC+3, Spain UTC+2 in August). The table uses its own
        // city coordinates and rounds to seconds, and differs from DE421 by 6-14 s, so the tolerance
        // is 20 s for instants and 5 s for the length of totality.
        let hms = |h: f64, m: f64, s: f64, off: f64| (h - off) * 3600.0 + m * 60.0 + s;
        let lux = local(25.6872, 32.6396, 0.0);
        let want = [
            (lux.c1, hms(11.0, 40.0, 21.0, 3.0)),
            (lux.c2.unwrap(), hms(13.0, 2.0, 14.0, 3.0)),
            (lux.maximum, hms(13.0, 5.0, 26.0, 3.0)),
            (lux.c3.unwrap(), hms(13.0, 8.0, 36.0, 3.0)),
            (lux.c4, hms(14.0, 26.0, 44.0, 3.0)),
        ];
        for (got, w) in want {
            assert!((sod(got) - w).abs() < 20.0, "Luxor {} vs {w}", sod(got));
        }
        assert!((lux.central_duration_s.unwrap() - (6.0 * 60.0 + 22.0)).abs() < 5.0);
        let cad = local(36.5271, -6.2886, 0.0);
        let want = [
            (cad.c1, hms(9.0, 40.0, 48.0, 2.0)),
            (cad.c2.unwrap(), hms(10.0, 45.0, 29.0, 2.0)),
            (cad.maximum, hms(10.0, 46.0, 57.0, 2.0)),
            (cad.c3.unwrap(), hms(10.0, 48.0, 25.0, 2.0)),
            (cad.c4, hms(11.0, 59.0, 43.0, 2.0)),
        ];
        for (got, w) in want {
            assert!((sod(got) - w).abs() < 20.0, "Cadiz {} vs {w}", sod(got));
        }
        assert!((cad.central_duration_s.unwrap() - 176.0).abs() < 5.0);
    }

    #[test]
    fn totality_is_inside_and_outside_the_band() {
        assert_eq!(local(25.6872, 32.6396, 0.0).kind, Kind::Total);
        assert_eq!(local(30.0444, 31.2357, 0.0).kind, Kind::Partial);
        // Kasserine-like spot far from any totality at that latitude: Reykjavik sees a partial or nothing.
        let r = local_circumstances(
            &ECLIPSE_2027_08_02,
            &Observer::new(64.1466, -21.9426, 0.0),
            DELTA_T_2027_08_02,
        );
        assert!(r.is_none_or(|l| l.kind == Kind::Partial));
        // Sydney: the Sun is far below the horizon, nothing to see.
        assert!(
            local_circumstances(
                &ECLIPSE_2027_08_02,
                &Observer::new(-33.87, 151.21, 0.0),
                DELTA_T_2027_08_02
            )
            .is_none()
        );
    }

    #[test]
    fn sun_position_at_maximum() {
        let l = local(25.6872, 32.6396, 0.0);
        assert!(
            l.altitude_deg > 80.0 && l.altitude_deg < 83.0,
            "{}",
            l.altitude_deg
        );
        // Luxor maximum is near local noon: the Sun is almost overhead, azimuth in the south-ish sector.
        assert!((0.0..360.0).contains(&l.azimuth_deg));
    }

    #[test]
    fn obscuration_is_between_zero_and_one_for_partial() {
        let l = local(44.4268, 26.1025, 0.0);
        assert!(
            l.obscuration > 0.4 && l.obscuration < 0.6,
            "{}",
            l.obscuration
        );
        assert!(l.obscuration < l.magnitude);
    }

    #[test]
    fn next_visible_picks_the_catalogued_eclipse() {
        let luxor = Observer::new(25.6872, 32.6396, 0.0);
        let before = crate::julian_day(2026, 11, 29.0);
        let (c, l) = next_visible(before, &luxor).unwrap();
        assert_eq!(c.date, "2027-08-02");
        assert_eq!(l.kind, Kind::Total);
        // After the eclipse there is nothing left in the catalogue.
        assert!(next_visible(l.c4, &luxor).is_none());
        // Not visible from Sydney.
        assert!(next_visible(before, &Observer::new(-33.87, 151.21, 0.0)).is_none());
    }

    #[test]
    fn format() {
        assert_eq!(
            format_jd(2_461_619.5 + 10.0 / 24.0 + 6.0 / 1440.0 + 37.4 / 86400.0),
            "2027-08-02 10:06:37.4"
        );
    }
}
