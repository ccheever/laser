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
