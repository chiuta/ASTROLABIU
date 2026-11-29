#!/usr/bin/env python3
"""Independent reference values for ASTROLABIU, from JPL DE421 (no Rust code is involved).

Computes, for the total solar eclipse of 2027-08-02:
  elements   Besselian elements at chosen instants (compare with the published polynomials)
  contacts   local contacts C1..C4, maximum, magnitude for given places, by solving the
             topocentric Sun-Moon geometry directly (independent of the Besselian plane)

Requires: pip install de421 jplephem pyerfa numpy
Usage:    python3 scripts/de421_truth.py elements
          python3 scripts/de421_truth.py contacts LAT LON [HEIGHT_M]   (east longitude, degrees)

Conventions (the same as the published elements): equatorial Earth radius 6378.137 km, solar
radius SUN_RADIUS_KM, Moon radius k * Earth radius, k = 0.2725076 for the penumbra (outer contacts)
and 0.2722810 for the umbra (inner contacts), Delta T = DELTA_T seconds.
"""
import math
import sys

import de421
import erfa
import numpy as np
from jplephem import Ephemeris

AE = 6378.137
SUN_RADIUS_KM = 696000.0
K_PEN, K_UMB = 0.2725076, 0.2722810
DELTA_T = 72.8
C_KM_S = 299792.458
EPH = Ephemeris(de421)


def jd_tt(h):
    """Julian date (TT) of 2027-08-02 at h hours TT."""
    return 2461619.5 + h / 24.0


def _pos(name, jd):
    return np.asarray(EPH.position(name, jd), dtype=float).reshape(3)


def _earth(jd):
    return _pos("earthmoon", jd) - _pos("moon", jd) * EPH.earth_share


def _vec(jd, name):
    # position relative to Earth with light time (target at retarded time).
    ea = _earth(jd)
    tau = 0.0
    for _ in range(4):
        t = jd - tau / 86400.0
        if name == "moon":
            p = _pos("moon", t) + (_earth(t) - ea)  # Moon at retarded time, Earth now
        else:
            p = _pos("sun", t) - ea
        tau = np.linalg.norm(p) / C_KM_S
    return p


def _apparent(jd):
    """Geocentric apparent Sun and Moon vectors (km) in the true equator and equinox of date."""
    ea_vel = (_earth(jd + 1e-3) - _earth(jd - 1e-3)) / (2e-3 * 86400.0)  # km/s
    out = []
    for name in ("sun", "moon"):
        p = _vec(jd, name)
        r = np.linalg.norm(p)
        # first-order stellar aberration of the direction
        u = p / r + ea_vel / C_KM_S
        u = u / np.linalg.norm(u)
        out.append(u * r)
    rnpb = erfa.pnm06a(jd, 0.0)  # GCRS -> true of date (TT ~ TDB here)
    return rnpb @ out[0], rnpb @ out[1]


def gast_deg(jd_tt_val, delta_t=DELTA_T):
    ut1 = jd_tt_val - delta_t / 86400.0
    return math.degrees(erfa.gst06a(ut1, 0.0, jd_tt_val, 0.0)) % 360.0


def elements(h, delta_t=DELTA_T):
    jd = jd_tt(h)
    s, m = _apparent(jd)
    g = s - m
    dist = np.linalg.norm(g)
    g = g / dist
    a = math.atan2(g[1], g[0])
    d = math.asin(g[2])
    ex = np.array([-math.sin(a), math.cos(a), 0.0])
    ey = np.array([-math.sin(d) * math.cos(a), -math.sin(d) * math.sin(a), math.cos(d)])
    x, y, z = m @ ex / AE, m @ ey / AE, m @ g / AE
    sf1 = (SUN_RADIUS_KM + K_PEN * AE) / dist
    sf2 = (SUN_RADIUS_KM - K_UMB * AE) / dist
    tf1, tf2 = sf1 / math.sqrt(1 - sf1**2), sf2 / math.sqrt(1 - sf2**2)
    l1 = z * tf1 + K_PEN / math.sqrt(1 - sf1**2)
    l2 = z * tf2 - K_UMB / math.sqrt(1 - sf2**2)
    mu_dt = (gast_deg(jd, delta_t) - math.degrees(a)) % 360.0
    mu_0 = (gast_deg(jd, 0.0) - math.degrees(a)) % 360.0
    return dict(x=x, y=y, d=math.degrees(d), l1=l1, l2=l2, mu_with_dt=mu_dt, mu_dt0=mu_0, tan_f1=tf1, tan_f2=tf2)


def observer_vec(lat, lon, h_m, jd):
    """Geocentric position (km) of the observer in the true equator/equinox of date frame."""
    f = 1 / 298.257223563
    a = AE
    phi = math.radians(lat)
    n = a / math.sqrt(1 - f * (2 - f) * math.sin(phi) ** 2)
    hk = h_m / 1000.0
    rho_c = (n + hk) * math.cos(phi)
    z = (n * (1 - f) ** 2 + hk) * math.sin(phi)
    th = math.radians(gast_deg(jd) + lon)
    return np.array([rho_c * math.cos(th), rho_c * math.sin(th), z])


def sep_and_radii(lat, lon, h_m, jd):
    s, m = _apparent(jd)
    o = observer_vec(lat, lon, h_m, jd)
    ts, tm = s - o, m - o
    ang = math.acos(np.clip(ts @ tm / (np.linalg.norm(ts) * np.linalg.norm(tm)), -1, 1))
    rs = math.asin(SUN_RADIUS_KM / np.linalg.norm(ts))
    rm_pen = math.asin(K_PEN * AE / np.linalg.norm(tm))
    rm_umb = math.asin(K_UMB * AE / np.linalg.norm(tm))
    alt = math.asin((ts @ (o / np.linalg.norm(o))) / np.linalg.norm(ts))
    return ang, rs, rm_pen, rm_umb, alt


def bisect(f, lo, hi):
    flo = f(lo)
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        fm = f(mid)
        if (fm > 0) == (flo > 0):
            lo, flo = mid, fm
        else:
            hi = mid
    return 0.5 * (lo + hi)


def golden_min(f, lo, hi):
    g = (math.sqrt(5) - 1) / 2
    a, b = lo, hi
    c, d = b - g * (b - a), a + g * (b - a)
    for _ in range(80):
        if f(c) < f(d):
            b, d = d, c
            c = b - g * (b - a)
        else:
            a, c = c, d
            d = a + g * (b - a)
    return 0.5 * (a + b)


def contacts(lat, lon, h_m=0.0):
    """Times in hours TT after 00:00 TT of 2027-08-02 (UT = TT - DELTA_T)."""
    f = lambda hh: sep_and_radii(lat, lon, h_m, jd_tt(hh))[0]
    tmax = golden_min(f, 7.0, 14.0)
    ang, rs, rp, ru, alt = sep_and_radii(lat, lon, h_m, jd_tt(tmax))
    mag = (rs + rp - ang) / (2 * rs)
    res = {"max": tmax, "magnitude": mag, "alt_deg": math.degrees(alt)}
    def g1(hh):
        a_, rs_, rp_, _, _ = sep_and_radii(lat, lon, h_m, jd_tt(hh))
        return a_ - (rs_ + rp_)

    res["C1"] = bisect(g1, tmax - 3.0, tmax)
    res["C4"] = bisect(g1, tmax, tmax + 3.0)
    def g2(hh):
        a_, rs_, _, ru_, _ = sep_and_radii(lat, lon, h_m, jd_tt(hh))
        return a_ - (ru_ - rs_)
    if g2(tmax) < 0:
        res["C2"] = bisect(g2, tmax - 0.2, tmax)
        res["C3"] = bisect(g2, tmax, tmax + 0.2)
    return res


def hms(h):
    s = h * 3600.0
    return "%02d:%02d:%05.2f" % (int(s // 3600), int(s % 3600 // 60), s % 60)


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else "elements"
    if cmd == "elements":
        for h in (8.0, 10.0, 12.0):
            e = elements(h)
            print(h, {k: round(v, 6) for k, v in e.items()})
    else:
        lat, lon = float(sys.argv[2]), float(sys.argv[3])
        h_m = float(sys.argv[4]) if len(sys.argv) > 4 else 0.0
        r = contacts(lat, lon, h_m)
        for k in ("C1", "C2", "max", "C3", "C4"):
            if k in r:
                print(k, hms(r[k] - DELTA_T / 3600.0), "UT", hms(r[k]), "TT")
        print("magnitude %.5f altitude %.2f deg" % (r["magnitude"], r["alt_deg"]))
