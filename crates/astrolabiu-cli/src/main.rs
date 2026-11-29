use astrolabiu_core::eclipse::{Observer, format_jd, next_visible};
use astrolabiu_core::julian_day;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["--version"] => println!("astrolabiu {}", env!("CARGO_PKG_VERSION")),
        ["jd", y, m, d] => match (y.parse::<i32>(), m.parse::<u32>(), d.parse::<f64>()) {
            (Ok(y), Ok(m), Ok(d)) => println!("{:.5}", julian_day(y, m, d)),
            _ => usage(),
        },
        ["eclipse", lat, lon] => eclipse(lat, lon, "0"),
        ["eclipse", lat, lon, h] => eclipse(lat, lon, h),
        _ => usage(),
    }
}

/// Local circumstances of the next catalogued eclipse (2027-08-02) for a place.
fn eclipse(lat: &str, lon: &str, h: &str) {
    let (Ok(lat), Ok(lon), Ok(h)) = (lat.parse::<f64>(), lon.parse::<f64>(), h.parse::<f64>())
    else {
        usage()
    };
    match next_visible(julian_day(2026, 11, 29.0), &Observer::new(lat, lon, h)) {
        None => println!("no catalogued eclipse is visible from here"),
        Some((c, l)) => {
            println!("eclipse {} ({} at greatest eclipse)", c.date, c.kind);
            println!("C1  {} UT", format_jd(l.c1));
            if let Some(t) = l.c2 {
                println!("C2  {} UT", format_jd(t));
            }
            println!("max {} UT", format_jd(l.maximum));
            if let Some(t) = l.c3 {
                println!("C3  {} UT", format_jd(t));
            }
            println!("C4  {} UT", format_jd(l.c4));
            println!(
                "magnitude {:.4}, obscuration {:.3}, Sun altitude {:.1} deg",
                l.magnitude, l.obscuration, l.altitude_deg
            );
        }
    }
}

fn usage() -> ! {
    eprintln!("usage: astrolabiu jd YEAR MONTH DAY | eclipse LAT LON [HEIGHT_M] | --version");
    std::process::exit(2);
}
