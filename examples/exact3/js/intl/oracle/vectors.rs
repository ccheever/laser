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
        cases.push((
            x % 3,
            (x >> 8) % 3,
            (x & 8 != 0).then_some(x as u8),
            (x & 16 != 0).then_some((x >> 16) as u8),
        ));
    }
    begin("fractions");
    let default = NumberOptions::default();
    let flags = ((default.use_grouping as u64) << 6)
        | ((default.notation as u64) << 2)
        | ((option(default.min_fraction_digits) as u64) << 8)
        | ((option(default.max_fraction_digits) as u64) << 24);
    println!("\tif intl_default(date: false)!={flags}: return false");
    println!(
        "\tif intl_default(date: true)!={}: return false",
        DateTimeOptions::default().date_style.unwrap() as u64 + 1
    );
    for (s, n, min, max) in cases {
        let opts = NumberOptions {
            style: match s {
                0 => NumberStyle::Decimal,
                1 => NumberStyle::Percent,
                _ => NumberStyle::Currency {
                    code: "USD".into(),
                    display: CurrencyDisplay::Symbol,
                },
            },
            notation: [
                NumberNotation::Standard,
                NumberNotation::CompactShort,
                NumberNotation::CompactLong,
            ][n as usize],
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

fn lit(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        write!(s, "\\x{b:02x}").unwrap();
    }
    s.push('"');
    s
}

fn scaled() {
    let mut cases: Vec<(f64, i16, Option<u8>, Option<u8>)> = vec![
        (0.5, 2, None, Some(0)),
        (0.14, 2, None, Some(20)),
        (-0.1234, 2, None, Some(0)),
        (0.005, 2, None, Some(0)),
        (-0.1234, 2, None, Some(2)),
        (-0.1234, 2, None, Some(1)),
        (0.005, 2, None, Some(1)),
        (0.5, 2, Some(2), Some(2)),
        (0.12001, 2, None, Some(2)),
        (12., 2, None, None),
        (-0., 0, None, None),
        (9.995, 0, None, Some(2)),
        (-0.0001, 0, Some(4), Some(2)),
        (f64::MAX, 2, None, None),
        (f64::from_bits(1), 0, None, None),
        (f64::INFINITY, 0, None, None),
        (f64::NAN, 0, None, None),
        (1.25, 0, Some(255), None),
        (1125899906842624.25, 0, None, None),
    ];
    let mut seed = 13409;
    for _ in 0..9 {
        let x = rng(&mut seed);
        cases.push((f64::from_bits(x), (x & 2) as i16, None, Some(4)));
    }
    for (i, (v, s, min, max)) in cases.into_iter().enumerate() {
        begin(&format!("scaled_{i}"));
        println!("\tvar dst: FixedArray[u8, 660]=fixed_new()");
        let call=format!("intl_scaled(bits: {}, scale: {s}, minimum: {}, maximum: {}, edit dst: dst.as_mut_slice())",v.to_bits(),option(min),option(max));
        match f64_to_decimal_scaled(v, s, min, max) {
            Ok(d) => {
                let text = d.to_string();
                println!("\tif {call}!={}: return false", text.len());
                println!("\treturn dst.as_slice().eq_at(0, {})", lit(text.as_bytes()));
            }
            Err(_) => println!("\treturn {call} == -2"),
        }
    }
}

fn equal() {
    let mut a = NumberOptions {
        style: NumberStyle::Currency {
            code: "USD".into(),
            display: CurrencyDisplay::Symbol,
        },
        notation: NumberNotation::CompactShort,
        ..Default::default()
    };
    let b = NumberOptions {
        style: NumberStyle::Percent,
        notation: NumberNotation::CompactShort,
        ..Default::default()
    };
    let c = NumberOptions {
        style: NumberStyle::Percent,
        ..Default::default()
    };
    begin("equal");
    println!(
        "\tif intl_equal(a: 6, b: 5, code_a: b\"USD\", code_b: b\"\")!={}: return false",
        a == b
    );
    println!(
        "\tif intl_equal(a: 5, b: 1, code_a: b\"\", code_b: b\"\")!={}: return false",
        b == c
    );
    let d = a.clone();
    if let NumberStyle::Currency { ref mut code, .. } = a.style {
        *code = "EUR".into();
    }
    println!(
        "\tif intl_equal(a: 6, b: 6, code_a: b\"USD\", code_b: b\"EUR\")!={}: return false",
        a == d
    );
    println!(
        "\treturn intl_equal(a: 5, b: 5, code_a: b\"\", code_b: b\"\")=={}",
        b == b.clone()
    );
}

fn main() {
    fractions();
    equal();
    scaled();
    println!("// blob");
    blobs();
    fallback();
}
