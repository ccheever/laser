// Appended to an unchanged copy of catalogue.rs as a separate example,
// so private helpers are visible. Public calls link the stock library.
use exact_js_intl_catalogue::blob;
use std::fmt::Write;

fn rng(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x
}

fn begin(name: &str) {
    println!("\n@export_abi\npub fn test_intl_{name}() -> bool:\n\tfacets no_gc, fuel");
}

fn option(v: Option<u8>) -> u32 {
    v.map(u32::from).unwrap_or(256)
}

fn fractions() {
    let mut cases = vec![
        (1, 0, None, None),
        (1, 0, Some(2), None),
        (1, 0, None, Some(1)),
        (1, 1, None, None),
        (0, 0, Some(255), None),
        (0, 0, None, None),
        (2, 0, None, None),
    ];
    let mut seed = 0x98bd12;
    for _ in 0..20 {
        let x = rng(&mut seed);
        cases.push((x % 3, (x >> 8) % 3, (x & 8 != 0).then_some(x as u8),
                    (x & 16 != 0).then_some((x >> 16) as u8)));
    }
    begin("fractions");
    for (s, n, min, max) in cases {
        let opts = NumberOptions {
            style: match s {
                0 => NumberStyle::Decimal,
                1 => NumberStyle::Percent,
                _ => NumberStyle::Currency { code: "USD".into(), display: CurrencyDisplay::Symbol },
            },
            notation: [NumberNotation::Standard, NumberNotation::CompactShort, NumberNotation::CompactLong][n as usize],
            min_fraction_digits: min,
            max_fraction_digits: max,
            ..Default::default()
        };
        let (a, b) = resolved_fraction_digits(&opts);
        println!("\tif intl_fractions(style: {s}, notation: {n}, minimum: {}, maximum: {})!={}: return false",
                 option(min), option(max), option(a) | (option(b) << 16));
    }
    println!("\treturn true");
}

fn main() {
    fractions();
}
