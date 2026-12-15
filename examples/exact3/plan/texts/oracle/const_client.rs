// Extra client run only after both unchanged suites.
use exact_plan::{
    i18n::PluralCategory::*,
    surface_arguments::{record, record_len, Undeclared, MARKER},
};
use std::hint::black_box;

#[test]
fn static_and_runtime_names() {
    const WORDS: [&str; 6] = [
        Zero.as_str(),
        One.as_str(),
        Two.as_str(),
        Few.as_str(),
        Many.as_str(),
        Other.as_str(),
    ];
    assert_eq!(WORDS, ["zero", "one", "two", "few", "many", "other"]);
    for (i, cat) in [Zero, One, Two, Few, Many, Other].into_iter().enumerate() {
        assert_eq!(black_box(cat).as_str(), WORDS[i]);
    }
}

#[test]
fn constant_and_dynamic_records() {
    const FIELDS: &[(&str, [u32; 2])] = &[("first", [1, 2]), ("🐟", [3, 4])];
    const LEN: usize = record_len("κ", FIELDS);
    static RECORD: [u8; LEN] = record("κ", FIELDS);
    let expected = [MARKER, "κ\0first\0🐟\0\0".as_bytes()].concat();
    assert_eq!(&RECORD[..], expected);
    let owned = String::from("κ");
    let f = [("first", String::new()), ("🐟", String::new())];
    assert_eq!(record_len(black_box(&owned), &f), LEN);
    let actual: [u8; LEN] = record(black_box(&owned), black_box(&f));
    assert_eq!(actual, RECORD);
}

#[test]
fn borrowed_identity() {
    let name = Undeclared::Name {
        surface: "x".into(),
        argument: "x".into(),
    };
    let arity = Undeclared::Arity {
        surface: "界".into(),
        passed: usize::MAX,
    };
    for issue in [name, arity] {
        let (Undeclared::Name { surface, .. } | Undeclared::Arity { surface, .. }) = &issue;
        assert!(std::ptr::eq(issue.surface(), surface.as_str()));
    }
}

#[test]
#[should_panic]
fn short() {
    let _: [u8; 34] = record(black_box("x"), &[] as &[(&str, ())]);
}

#[test]
#[should_panic]
fn long() {
    let _: [u8; 36] = record(black_box("x"), &[] as &[(&str, ())]);
}

#[test]
fn dynamic_locale_and_callback_boundaries() {
    use exact_plan::{builder::PlanBuilder, strings::*, TypeKind, Value};
    let mut b = PlanBuilder::new(0, 1);
    let ty = b.primitive(TypeKind::String);
    let c = b.constant(&Value::str("en"));
    let l = b.slot("locale", ty, c);
    let f = b.slot("format", ty, c);
    b.set_locale(l);
    b.set_format(f);
    b.locale("en", false, "fmt", &[("g", "Hi {a}")]);
    b.locale("fr", false, "other", &[]);
    let p = b.finish().unwrap();
    let locale = p.resolve_locale(black_box("FR-CA")).unwrap();
    assert_eq!(locale, "fr");
    let fmt = format_tag(locale, black_box("en-u-hc-h12"));
    assert_eq!(p.format_data(&fmt), Some(("other", Some("h12"))));
    assert_eq!(hour_cycle(black_box("hc-H23")), Some("h23"));
    let raw = p.localized(locale, "g").unwrap();
    assert_eq!(fill(raw, |_| Some("é"), 5).as_deref(), Some("Hi é"));
    assert!(fill(raw, |_| Some("é"), 4).is_none());
    assert!(validate_message("{@}").is_err());
    assert_eq!(placeholders(raw).collect::<Vec<_>>(), ["a"]);
}

#[test]
fn dynamic_compiled_message() {
    use exact_plan::i18n::*;
    let m = compile_message(black_box(".match $x\na {{one}}\n* {{{x}}}")).unwrap();
    assert_eq!(m.evaluate("en", |_| Some("a"), 3).as_deref(), Some("one"));
    assert_eq!(m.referenced_placeholders(), ["x".to_string()].into());
    assert_eq!(PluralCategory::parse("one"), Some(One));
    assert_eq!(plural_category("ru", 12), Many);
    assert!(pseudo_localize("a").contains('á'));
    let tables = [("en".into(), Default::default())].into();
    let refs = ["absent".to_string()].into();
    assert_eq!(
        audit_locale_catalogs("en", &tables, &refs, &Default::default()).len(),
        1
    );
}

#[test]
fn long_callback_stream() {
    use exact_plan::{i18n::compile_message, strings::fill};
    use std::cell::Cell;
    let pattern = "{x}{ $y }".repeat(10_000);
    let expected = "é{ $y }".repeat(10_000);
    let count = Cell::new(0);
    let value = |name: &str| {
        let i = count.get();
        count.set(i + 1);
        assert_eq!(name, if i % 2 == 0 { "x" } else { "y" });
        (i % 2 == 0).then_some("é")
    };
    let start = std::time::Instant::now();
    for _ in 0..44 {
        assert_eq!(fill(&pattern, value, expected.len()).unwrap(), expected);
    }
    assert_eq!(count.get(), 880_000);
    println!(
        "44 fills of 20000 placeholders in {} us",
        start.elapsed().as_micros()
    );
    let message = compile_message(&format!(
        ".match $choice\na {{{{{pattern}}}}}\n* {{{{other}}}}"
    ))
    .unwrap();
    let actual = message.evaluate(
        "en",
        |name| {
            if name == "choice" {
                Some("a")
            } else {
                value(name)
            }
        },
        expected.len(),
    );
    assert_eq!(actual.unwrap(), expected);
    assert_eq!(count.get(), 900_000);
}

#[test]
fn callback_stops_at_first_failure() {
    use exact_plan::strings::fill;
    use std::cell::RefCell;
    for (pattern, limit, calls, output) in [
        ("é{x}", 1, "", None),
        ("é{x}", 2, "x", None),
        ("{x}{y}", 1, "x", None),
        ("{x}{y}", 2, "xy", None),
        ("{x}{y}", 5, "xy", Some("é{y}")),
        ("{y}{x}", 2, "y", None),
        ("{x}\\{{y}", 2, "x", None),
        ("{x}\\{{y}", 6, "xy", Some("é{{y}")),
        ("{x}}{y}", usize::MAX, "x", None),
        (" .input {x}", usize::MAX, "", None),
    ] {
        let trace = RefCell::new(String::new());
        let actual = fill(
            pattern,
            |name| {
                trace.borrow_mut().push_str(name);
                (name == "x").then_some("é")
            },
            limit,
        );
        assert_eq!(trace.into_inner(), calls, "{pattern}");
        assert_eq!(actual.as_deref(), output, "{pattern}");
    }
}
