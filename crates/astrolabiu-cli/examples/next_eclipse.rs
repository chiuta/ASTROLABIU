//! "The next eclipse from where you are": `cargo run -p astrolabiu-cli --example next_eclipse -- LAT LON [HEIGHT_M]`
//!
//! Uses only the eclipses embedded in `astrolabiu_core::eclipse::CATALOG` (today: 2027-08-02).
//! Nothing is read from the network or from the system clock: the search starts at the date
//! given by the optional `AFTER=YYYY-MM-DD` environment variable (default 2026-11-29).

use astrolabiu_core::eclipse::{Kind, Observer, format_jd, next_visible};
use astrolabiu_core::julian_day;

fn main() {
    let a: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    if a.len() < 2 {
        eprintln!("usage: next_eclipse LAT LON [HEIGHT_M]   (east longitude positive)");
        std::process::exit(2);
    }
    let obs = Observer::new(a[0], a[1], a.get(2).copied().unwrap_or(0.0));
    let after = std::env::var("AFTER")
        .ok()
        .and_then(|s| {
            let p: Vec<&str> = s.split('-').collect();
            Some(julian_day(
                p.first()?.parse().ok()?,
                p.get(1)?.parse().ok()?,
                p.get(2)?.parse().ok()?,
            ))
        })
        .unwrap_or_else(|| julian_day(2026, 11, 29.0));
    match next_visible(after, &obs) {
        None => println!("No catalogued eclipse is visible from here after the start date."),
        Some((c, l)) => {
            println!("Eclipse of {} ({} at greatest eclipse)", c.date, c.kind);
            println!("  partial begins   {} UT", format_jd(l.c1));
            if let Some(t) = l.c2 {
                println!("  totality begins  {} UT", format_jd(t));
            }
            println!("  maximum          {} UT", format_jd(l.maximum));
            if let Some(t) = l.c3 {
                println!("  totality ends    {} UT", format_jd(t));
            }
            println!("  partial ends     {} UT", format_jd(l.c4));
            let what = match l.kind {
                Kind::Total => "total",
                Kind::Annular => "annular",
                Kind::Partial => "partial",
            };
            println!(
                "  {what}; magnitude {:.3}, obscuration {:.1}%, Sun at maximum {:.1} deg up, azimuth {:.0} deg",
                l.magnitude,
                l.obscuration * 100.0,
                l.altitude_deg,
                l.azimuth_deg
            );
            if let Some(d) = l.central_duration_s {
                println!("  duration of totality {:.0} s", d);
            }
            println!(
                "Times are UT1 (UTC within 0.9 s). Never look at the Sun without certified eclipse glasses (ISO 12312-2), except during totality."
            );
        }
    }
}
