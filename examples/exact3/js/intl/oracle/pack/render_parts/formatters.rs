// Formatter vectors on the pruned blob: plural, list, number, relative,
// compact and currency calls against the K formatter entry points,
// each judged by the same Rust catalogue. Included by render.rs.
fn formatters(cat: &mut IntlCatalogue) {
    for (i, (l, k)) in [
        ("en", 0),
        ("ar", 0),
        ("ru", 0),
        ("pl", 0),
        ("fr", 0),
        ("en", 1),
        ("ja", 1),
    ]
    .into_iter()
    .enumerate()
    {
        start(&format!("plural_{i}"));
        let marker = [PluralsCardinalV1::INFO, PluralsOrdinalV1::INFO][k];
        println!("\tlet data: Slice[u8]={}", raw(&cat, marker, l, ""));
        for v in [
            0.,
            -1.,
            2.,
            3.,
            5.,
            11.,
            22.,
            103.,
            0.5,
            1.2,
            1e6,
            1e25,
            f64::NAN,
        ] {
            let want = cat
                .select_plural(l, [PluralKind::Cardinal, PluralKind::Ordinal][k], v)
                .unwrap();
            let cat_id = ["zero", "one", "two", "few", "many", "other"]
                .iter()
                .position(|s| *s == want)
                .unwrap();
            println!(
                "\tif intl_plural(data:, bits: {})!={cat_id}: return false",
                v.to_bits()
            );
        }
        println!("\treturn true");
    }
    for (i, (l, k, w, items)) in [
        ("en", 0, 0, vec![]),
        ("en", 0, 0, vec!["one"]),
        ("en", 0, 0, vec!["a", "b"]),
        ("en", 0, 0, vec!["", "b", "雪", "d"]),
        ("fr", 1, 1, vec!["a", "b", "c"]),
        ("zh", 2, 2, vec!["a", "b"]),
        ("es", 0, 0, vec!["uno", "isla"]),
        ("es", 0, 0, vec!["a", "hielo"]),
        ("es", 1, 0, vec!["p", "oso"]),
        ("ja", 1, 0, vec!["一", "二", "三"]),
    ]
    .into_iter()
    .enumerate()
    {
        let want = cat
            .format_list(
                l,
                [ListKind::Conjunction, ListKind::Disjunction, ListKind::Unit][k],
                [ListWidth::Long, ListWidth::Short, ListWidth::Narrow][w],
                &items,
            )
            .unwrap();
        start(&format!("list_{i}"));
        writer();
        let data = raw(
            &cat,
            [ListAndV1::INFO, ListOrV1::INFO, ListUnitV1::INFO][k],
            l,
            ["W", "S", "N"][w],
        );
        println!("\tvar ends: FixedArray[u32, 8]=fixed_new()");
        let mut n = 0;
        for (j, item) in items.iter().enumerate() {
            n += item.len();
            println!("\tends[{j}]={n}");
        }
        answer(format!("intl_list(data: {data}, text: {}, ends: ends.as_slice().take({}), edit dst: dst.as_mut_slice())",
            lit(items.concat().as_bytes()),items.len()),&want);
    }
    for (i, (l, s, nu, v, style, group)) in [
        ("en", "", "latn", 1234.5, 0, true),
        ("de", "", "latn", -1234567.5, 0, true),
        ("fr", "", "latn", 12345.6789, 0, true),
        ("es", "", "latn", 1234., 0, true),
        ("hi", "deva", "deva", 12345678.9, 0, true),
        ("ar", "arab", "arab", -12345.5, 0, true),
        ("de", "", "latn", -0.1234, 1, true),
        ("tr", "", "latn", -0.005, 1, true),
        ("en", "", "latn", 1234.5, 1, false),
        ("en", "", "latn", -0., 0, true),
        ("ar", "", "latn", f64::INFINITY, 1, true),
        ("tr", "", "latn", f64::NEG_INFINITY, 1, true),
        ("de", "", "latn", f64::NAN, 0, true),
        ("en", "", "latn", f64::NEG_INFINITY, 0, true),
    ]
    .into_iter()
    .enumerate()
    {
        let locale = if s.is_empty() {
            l.into()
        } else {
            format!("{l}-u-nu-{nu}")
        };
        let options = NumberOptions {
            style: if style == 0 {
                NumberStyle::Decimal
            } else {
                NumberStyle::Percent
            },
            use_grouping: group,
            ..Default::default()
        };
        let want = cat.format_number(&locale, &options, v).unwrap();
        start(&format!("number_{i}"));
        writer();
        let symbols = raw(&cat, DecimalSymbolsV1::INFO, l, s);
        let digits = raw(&cat, DecimalDigitsV1::INFO, "und", nu);
        let percent = raw(&cat, DecimalPercentV1::INFO, l, "");
        answer(format!("intl_number(symbols: {symbols}, digits: {digits}, percent: {percent}, bits: {}, style: {style}, grouping: {group}, minimum: 256, maximum: 256, edit buf: work.as_mut_slice(), edit dst: dst.as_mut_slice())",v.to_bits()),&want);
    }
    use icu_experimental::dimension::provider::currency::{
        essentials::CurrencyEssentialsV1, fractions::CurrencyFractionsV1,
        symbols::CurrencySymbolsV1,
    };
    use icu_experimental::relativetime::provider::DatetimeRelativeDayLongV1;
    for (i, (l, v, auto)) in [
        ("en", 2., false),
        ("en", 12345., true),
        ("en", 9., true),
        ("en", -1., false),
        ("en", 1., true),
        ("ar", 2., false),
        ("de", -2., true),
        ("fr", -0., true),
        ("ru", 5.5, false),
    ]
    .into_iter()
    .enumerate()
    {
        let numeric = if auto {
            RelativeNumeric::Auto
        } else {
            RelativeNumeric::Always
        };
        let want = cat
            .format_relative_time(l, RelativeUnit::Day, RelativeWidth::Long, numeric, v)
            .unwrap();
        let rules = raw(&cat, PluralsCardinalV1::INFO, l, "");
        let data = raw(&cat, DatetimeRelativeDayLongV1::INFO, l, "");
        let symbols = raw(&cat, DecimalSymbolsV1::INFO, l, "");
        let digits = raw(&cat, DecimalDigitsV1::INFO, "und", "latn");
        start(&format!("relative_{i}"));
        writer();
        answer(format!("intl_relative(data: {data}, rules: {rules}, symbols: {symbols}, digits: {digits}, bits: {}, auto: {auto}, edit buf: work.as_mut_slice(), edit dst: dst.as_mut_slice())",v.to_bits()),&want);
    }
    let symbols = raw(&cat, DecimalSymbolsV1::INFO, "en", "");
    let digits = raw(&cat, DecimalDigitsV1::INFO, "und", "latn");
    let percent = raw(&cat, DecimalPercentV1::INFO, "en", "");
    let rules = raw(&cat, PluralsCardinalV1::INFO, "en", "");
    let short = raw(&cat, DecimalCompactShortV1::INFO, "en", "");
    let long = raw(&cat, DecimalCompactLongV1::INFO, "en", "");
    for (i, (v, s, is_long)) in [
        (12300., 0, false),
        (1250.1, 0, false),
        (f64::INFINITY, 0, false),
        (f64::NEG_INFINITY, 1, false),
        (9274743., 0, true),
        (12., 1, true),
        (-12., 1, false),
        (0.5, 1, false),
        (999.5, 0, false),
        (0.0125, 0, false),
        (0., 0, false),
        (1250., 0, false),
        (-1350., 0, false),
        (1e12, 0, true),
    ]
    .into_iter()
    .enumerate()
    {
        let opts = NumberOptions {
            style: if s == 0 {
                NumberStyle::Decimal
            } else {
                NumberStyle::Percent
            },
            notation: if is_long {
                NumberNotation::CompactLong
            } else {
                NumberNotation::CompactShort
            },
            ..Default::default()
        };
        let want = cat.format_number("en", &opts, v).unwrap();
        let patterns = if is_long { &long } else { &short };
        start(&format!("compact_{i}"));
        writer();
        answer(format!("intl_compact(patterns: {patterns}, rules: {rules}, symbols: {symbols}, digits: {digits}, percent: {percent}, bits: {}, style: {s}, grouping: true, minimum: 256, maximum: 256, edit buf: work.as_mut_slice(), edit tmp: aux.as_mut_slice(), edit dst: dst.as_mut_slice())",v.to_bits()),&want);
    }
    for (i, v) in [1000., 1200., 2100., 1200000.].into_iter().enumerate() {
        let want = cat
            .format_number(
                "fr",
                &NumberOptions {
                    notation: NumberNotation::CompactLong,
                    ..Default::default()
                },
                v,
            )
            .unwrap();
        let symbols = raw(&cat, DecimalSymbolsV1::INFO, "fr", "");
        let patterns = raw(&cat, DecimalCompactLongV1::INFO, "fr", "");
        let rules = raw(&cat, PluralsCardinalV1::INFO, "fr", "");
        start(&format!("french_{i}"));
        writer();
        answer(format!("intl_compact(patterns: {patterns}, rules: {rules}, symbols: {symbols}, digits: {digits}, percent: {percent}, bits: {}, style: 0, grouping: true, minimum: 256, maximum: 256, edit buf: work.as_mut_slice(), edit tmp: aux.as_mut_slice(), edit dst: dst.as_mut_slice())",v.to_bits()),&want);
    }
    let fractions = raw(&cat, CurrencyFractionsV1::INFO, "und", "");
    for (i, (l, code, as_code, v, compact)) in [
        ("en", "USD", false, 0.825, false),
        ("en", "USD", false, -1200., true),
        ("en", "USD", true, 1200., true),
        ("en", "USD", false, f64::NAN, false),
        ("en", "USD", false, f64::NEG_INFINITY, false),
        ("en", "JPY", true, 1234.5, false),
        ("de", "EUR", false, 1234.56, false),
        ("de", "EUR", false, -1234.5, false),
        ("de", "EUR", false, f64::NAN, false),
        ("en", "USD", false, 1234567890123456., true),
    ]
    .into_iter()
    .enumerate()
    {
        let display = if as_code {
            CurrencyDisplay::Code
        } else {
            CurrencyDisplay::Symbol
        };
        let opts = NumberOptions {
            style: NumberStyle::Currency {
                code: code.into(),
                display,
            },
            notation: if compact {
                NumberNotation::CompactShort
            } else {
                NumberNotation::Standard
            },
            ..Default::default()
        };
        let want = cat.format_number(l, &opts, v).unwrap();
        let essentials = raw(&cat, CurrencyEssentialsV1::INFO, l, "");
        let symbol = if as_code {
            lit(&[])
        } else {
            raw(&cat, CurrencySymbolsV1::INFO, l, code)
        };
        let symbols = raw(&cat, DecimalSymbolsV1::INFO, l, "");
        let patterns = if compact { short.clone() } else { lit(&[]) };
        start(&format!("money_{i}"));
        writer();
        answer(format!("intl_currency(essentials: {essentials}, fractions: {fractions}, symbol: {symbol}, code: {}, symbols: {symbols}, digits: {digits}, compact: {patterns}, rules: {rules}, bits: {}, minimum: 256, maximum: 256, edit rendered: work.as_mut_slice(), edit sample: aux.as_mut_slice(), edit tmp: extra.as_mut_slice(), edit dst: dst.as_mut_slice())",lit(code.as_bytes()),v.to_bits()),&want);
    }
}

// ICU's PluralOperands keep 18 fraction digits: f, t and w come from
// those, with t and w dropping trailing zeros. Rules on them in these
// locales see numbers whose 18th place is 0 or that run past it.
fn plural_digits() {
    let blob = pack_base(&PackFilter {
        locales: Some(&["lv", "is", "mk", "hr", "sl", "da", "fil", "br"]),
        calendars: Some(&["gregory"]),
    })
    .unwrap();
    let mut cat = IntlCatalogue::from_postcard(&blob).unwrap();
    for l in ["lv", "is", "mk", "hr", "sl", "da", "fil", "br"] {
        start(&format!("plural_digits_{l}"));
        println!("\tlet data: Slice[u8]={}", raw(&cat, PluralsCardinalV1::INFO, l, ""));
        for v in [1.1e-19, 2.1e-19, 1.000001e-17, 1.000011e-17, 1.1e-17, 1.01e-16, 2.1e-18, 1.1e-18, 1e-18, 0.1, 1.21, 0.000000000000000011] {
            let want = cat.select_plural(l, PluralKind::Cardinal, v).unwrap();
            let id = ["zero", "one", "two", "few", "many", "other"].iter().position(|s| *s == want).unwrap();
            println!("\tif intl_plural(data:, bits: {})!={id}: return false", f64::to_bits(v));
        }
        println!("\treturn true");
    }
}
