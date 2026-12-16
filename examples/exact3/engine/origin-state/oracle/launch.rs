// Feed the public launch scope to the pinned Rust crate. Emit both the
// inputs and its filtered snapshot, retaining signs and exact text bytes.
use exact_origin_state::time::{current_launch, launching_with, Launch, Place, WallTime};

fn literal(s: &str) -> String {
    let bytes: String = s.bytes().map(|b| format!("\\x{b:02x}")).collect();
    format!("b\"{bytes}\"")
}

fn main() {
    let full = "a".repeat(64);
    let long = "a".repeat(65);
    let places = [
        None,
        Some(("en-US", "UTC", "", 0.)),
        Some(("pt-BR", "America/Sao_Paulo", "de-DE", -0.)),
        Some(("a-0-A", "Etc/GMT+2", "fr", 4294967295.)),
        Some((full.as_str(), full.as_str(), full.as_str(), 2147483648.)),
        Some(("de", "A", "", -1.)),
        Some(("en", "a", "", f64::NAN)),
        Some(("ja", "UTC", "bad_zone", 1.)),
        Some(("ja", "UTC", long.as_str(), 1.)),
        Some(("en", "UTC", "de", 4294967296.)),
        Some(("en", "UTC", "de", 0.125)),
        // Subtracting 2^31 first would round this non-integer to -2^31.
        Some(("en", "UTC", "de", f64::from_bits(1))),
        Some(("en", "UTC", "de", 2147483648.5)),
        Some(("en", "UTC", "de", 2147483647.5)),
        Some(("É", "UTC", "", 0.)),
        Some(("en", "A\0B", "", 0.)),
        Some(("en", "", "", 0.)),
        Some(("", "UTC", "", 0.)),
    ];
    let walls = [
        None,
        Some((0., 0.)),
        Some((-0., -0.)),
        Some((1234., 345.)),
        Some((f64::MAX, -1080.)),
        Some((0., 1080.)),
        Some((-1., 0.)),
        Some((f64::NAN, 1.)),
        Some((f64::INFINITY, 0.)),
        Some((0., 1080.25)),
        Some((0., -1080.25)),
        Some((0., f64::NAN)),
    ];
    for (i, p) in places.into_iter().enumerate() {
        for (j, t) in walls.into_iter().enumerate() {
            if i > 3 && j > 1 {
                continue;
            }
            let input = Launch {
                time: t.map(|(epoch_at_zero, utc_offset)| WallTime {
                    epoch_at_zero,
                    utc_offset,
                }),
                place: p.map(|(l, z, f, seed)| Place {
                    locale: l.into(),
                    time_zone: z.into(),
                    format_locale: f.into(),
                    seed,
                }),
                ..Launch::NONE
            };
            let (l, z, f, s) = p.unwrap_or(("en-US", "UTC", "de", 1.));
            let (e, o) = t.unwrap_or((1., 1.));
            let result = launching_with(input, current_launch);
            let wall = result.time.unwrap_or_default();
            let fmt = result.place.as_ref().and_then(|p| p.field("formatLocale"));
            let (locale, zone, format, seed) = match &result.place {
                None => ("", "", "", 0.0),
                Some(place) => (
                    place.locale.as_str(),
                    place.time_zone.as_str(),
                    fmt.as_ref().unwrap().as_str().unwrap(),
                    place.seed,
                ),
            };
            println!(
                "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
                t.is_some(),
                e.to_bits(),
                o.to_bits(),
                p.is_some(),
                literal(l),
                literal(z),
                literal(f),
                s.to_bits(),
                result.time.is_some() as u8,
                wall.epoch_at_zero.to_bits(),
                wall.utc_offset.to_bits(),
                result.place.is_some() as u8,
                literal(locale),
                literal(zone),
                literal(format),
                seed.to_bits()
            );
        }
    }
}
