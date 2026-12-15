#![allow(dead_code)]
use contract::lean::{self, string};
use contract_syntax::IdCarrier;
use contract_types::{Shapes, Ty};
mod inputs;
mod reference;
mod types;

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn words(v: &[u32]) -> String {
    hex(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
fn strings(v: &[String]) -> String {
    let mut a = Vec::new();
    for x in v {
        a.extend((x.len() as u32).to_le_bytes());
        a.extend(x.as_bytes());
    }
    hex(&a)
}
fn quoted(t: &str, p: &str) {
    println!(
        "q\t{}\t{}\t{}",
        hex(t.as_bytes()),
        hex(p.as_bytes()),
        strings(&reference::quoted(t, p))
    );
}
fn literal(s: &str) {
    println!("s\t{}\t{}", hex(s.as_bytes()), hex(string(s).as_bytes()));
}
fn ty(t: &Ty, s: &Shapes) {
    let mut table = types::Terms::default();
    let root = table.ty(t);
    table.definitions(s);
    println!(
        "t\t{root}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        words(&table.nodes),
        words(&table.edges),
        words(&table.shapes),
        words(&table.fields),
        hex(&table.data),
        hex(lean::ty(t).as_bytes()),
        hex(reference::zero(t, s).as_bytes()),
        strings(&reference::names(t))
    );
}
fn vectors() {
    for s in [
        "",
        "a",
        "é",
        "🪴",
        "\r\n\t",
        "\u{7f}\u{80}\u{85}\u{200d}\u{2028}",
        "a\"\nb\\",
        "a b'c",
        "\u{10ffff}",
    ] {
        literal(s);
    }
    for i in 0..=128 {
        literal(&char::from_u32(i).unwrap().to_string());
    }
    for t in [
        "",
        "a",
        "aa",
        "aaa\"",
        "é🪴\"a\"",
        "\",\"",
        "a\"\"",
        "a\"a\"a",
        "(.record \"X\" .none []) (.call \"k\" [])",
        "(.record \"",
        "(.call \"x\\\"y\")",
        "abcabcab\"",
    ] {
        for p in [
            "",
            "a",
            "aa",
            "ab",
            "é",
            "🪴",
            "\"",
            "x",
            ".call \"",
            ".record \"",
        ] {
            quoted(t, p);
        }
    }
    let empty = Shapes::default();
    let r = Ty::Record("R".into());
    let tagged = Ty::TaggedEnum("T".into());
    let arg = Ty::Option(Box::new(Ty::List(Box::new(r.clone()))));
    for t in [
        Ty::Enum(vec![]),
        Ty::Enum(vec!["".into(), "abc".into()]),
        Ty::Enum(vec!["~\n".into()]),
        Ty::Id("s".into(), IdCarrier::Number),
        Ty::Id("n".into(), IdCarrier::String),
        tagged.clone(),
        Ty::Number,
        Ty::String,
        Ty::Bool,
        Ty::Unit,
        Ty::Unknown,
        Ty::Record("".into()),
        Ty::Record("\n\t\"".into()),
        arg.clone(),
        Ty::BoundedList(Box::new(r.clone()), u32::MAX),
        Ty::List(Box::new(Ty::Option(Box::new(Ty::Number)))),
        Ty::Action(None),
        Ty::Action(Some(vec![])),
        Ty::Action(Some(vec![arg, r.clone(), tagged.clone()])),
    ] {
        ty(&t, &empty);
    }
    let mut s = Shapes::default();
    s.map.insert(
        "R".into(),
        vec![
            ("é".into(), Ty::Number),
            ("b".into(), Ty::Bool),
            ("c\"".into(), Ty::List(Box::new(Ty::String))),
        ],
    );
    s.tagged_enums.insert(
        "T".into(),
        vec![
            ("First".into(), vec![]),
            (
                "Second".into(),
                vec![("data".into(), r.clone()), ("x".into(), Ty::Unit)],
            ),
        ],
    );
    s.tagged_enums.insert("Empty".into(), vec![]);
    s.map.insert("T".into(), vec![]);
    s.map.insert(
        "RR".into(),
        vec![("a".into(), tagged.clone()), ("b".into(), r.clone())],
    );
    for t in [
        r,
        tagged,
        Ty::TaggedEnum("Empty".into()),
        Ty::Record("T".into()),
        Ty::Record("RR".into()),
    ] {
        ty(&t, &s);
    }
    for &(name, source) in inputs::SOURCES {
        literal(name);
        let body = lean::lean(source, name).unwrap();
        for p in [".record \"", ".call \""] {
            quoted(&body, p);
            for item in reference::quoted(&body, p) {
                literal(&item);
            }
        }
    }
}

fn main() {
    #[cfg(not(compare))]
    vectors();
    #[cfg(compare)]
    compare();
}

#[cfg(compare)]
extern crate self as cli_k;
#[cfg(compare)]
include!("link.rs");
#[cfg(compare)]
mod adapted {
    use super::{Shapes, Ty, types::Terms};
    include!("adapted.rs");
    pub fn records(t: &Ty) -> Vec<String> {
        let mut a = vec![];
        record_names(t, &mut a);
        a
    }
    pub fn zero(t: &Ty, s: &Shapes) -> String {
        lean_zero(t, s)
    }
    pub fn names(t: &str, p: &str) -> Vec<String> {
        quoted_after(t, p)
    }
}

#[cfg(compare)]
fn skip(name: &str) -> bool {
    static SKIP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SKIP.get_or_init(|| std::env::args().nth(1).unwrap_or_default()) == name
}

#[cfg(compare)]
fn compare() {
    let mode = std::env::args().nth(1).unwrap();
    let mut shapes = Shapes::default();
    shapes
        .map
        .insert("Row".into(), vec![("field".into(), Ty::Bool)]);
    shapes.tagged_enums.insert(
        "Case".into(),
        vec![
            (
                "first".into(),
                vec![("payload".into(), Ty::Record("Row".into()))],
            ),
            ("last".into(), vec![]),
        ],
    );
    let r = Ty::Record("Row".into());
    for (name, ok) in [
        ("string", adapted::string("x") == string("x")),
        (
            "quoted_after",
            adapted::names("pabc\"", "p") == reference::quoted("pabc\"", "p"),
        ),
        ("ty", adapted::ty(&r) == lean::ty(&r)),
        ("record_names", adapted::records(&r) == reference::names(&r)),
        (
            "lean_zero",
            adapted::zero(&r, &shapes) == reference::zero(&r, &shapes),
        ),
    ] {
        if !ok {
            println!("mismatch {name}");
            std::process::exit(7);
        }
    }
    if mode == "control" {
        return;
    }
    assert_eq!(mode, "sweep");
    let mut seed = 0x9a58_7173u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let parts = [
        "",
        "a",
        "aa",
        "\r\n",
        "\\",
        "\"",
        "x\"",
        "é",
        "🪴",
        "\u{7f}",
        "\u{85}",
        ".call \"",
        ".record \"",
        "\n",
        "\0",
        "\t",
        "👩‍🔬",
    ];
    let mut invalid = 0;
    let mut named = 0;
    let mut count = 0;
    for i in 0..1_000_000 {
        let mut text = String::new();
        for _ in 0..next(11) {
            if next(4) == 0 {
                text.push(char::from_u32(next(128) as u32).unwrap())
            } else {
                text.push_str(parts[next(parts.len())]);
            }
        }
        let prefix = parts[next(parts.len())];
        let mut raw = text.as_bytes().to_vec();
        if i % 10 == 0 {
            raw.push(128 + next(128) as u8);
        }
        if std::str::from_utf8(&raw).is_err() {
            invalid += 1;
            assert_eq!(cli_string(&raw, &mut []).unwrap(), -2, "{i} {raw:?}");
            assert_eq!(
                cli_quoted_after(&raw, prefix.as_bytes(), &mut []).unwrap(),
                -2,
                "{i} {raw:?}"
            );
        }
        assert_eq!(adapted::string(&text), string(&text), "{i} {text:?}");
        let got = adapted::names(&text, prefix);
        named += usize::from(!got.is_empty());
        assert_eq!(
            got,
            reference::quoted(&text, prefix),
            "{i} {text:?} {prefix:?}"
        );
        let mut t = match next(14) {
            0 => Ty::Number,
            1 => Ty::Bool,
            2 => Ty::Unit,
            3 => Ty::String,
            4 => Ty::Enum(vec![text.clone()]),
            5 => Ty::Id(text.clone(), IdCarrier::Number),
            6 => Ty::Id(text.clone(), IdCarrier::String),
            7 => Ty::Record(text.clone()),
            8 => Ty::TaggedEnum("Case".into()),
            9 => r.clone(),
            10 => Ty::Unknown,
            11 => Ty::Action(None),
            12 => Ty::Enum(vec![]),
            _ => Ty::TaggedEnum(text.clone()),
        };
        for _ in 0..next(5) {
            t = match next(4) {
                0 => Ty::Option(Box::new(t)),
                1 => Ty::List(Box::new(t)),
                2 => Ty::BoundedList(Box::new(t), 3),
                _ => Ty::Action(Some(vec![t, r.clone(), Ty::Record(text.clone())])),
            }
        }
        assert_eq!(adapted::ty(&t), lean::ty(&t), "{i} {t:?}");
        assert_eq!(adapted::records(&t), reference::names(&t), "{i} {t:?}");
        assert_eq!(
            adapted::zero(&t, &shapes),
            reference::zero(&t, &shapes),
            "{i} {t:?}"
        );
        count += 1;
    }
    println!("seed 9a587173 cases {count} invalid {invalid} named {named}");
}
