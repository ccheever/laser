use contract::lean::string;

fn hex(b: &[u8]) -> String {
    b.iter().map(|c| format!("{c:02x}")).collect()
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("paths") {
        return paths();
    }
    if std::env::args().len() > 1 {
        return types();
    }
    let mut items = vec![
        String::new(),
        (0..=127).map(char::from).collect(),
        "🔥\t\\\n\"é\r\u{7f}\u{80}".into(),
    ];
    let tests = include_str!("shared_derives.rs");
    for word in tests.split('"').skip(1).step_by(2) {
        if word.ends_with(".contract") {
            items.push(word.into());
        }
    }
    let mut seed = 0x63d5_u64;
    for i in 0..16 {
        items.push(
            (0..i)
                .map(|_| {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    char::from((seed >> 56) as u8)
                })
                .collect(),
        );
    }
    for s in items {
        println!("{}\t{}", hex(s.as_bytes()), hex(string(&s).as_bytes()));
    }
}

#[path = "adapter/ty.rs"]
mod ty;
fn types() {
    use contract_syntax::IdCarrier;
    use contract_types::Ty::*;
    let mut inputs = vec![
        Enum(vec![]),
        Id("X".into(), IdCarrier::String),
        Id("Y".into(), IdCarrier::Number),
        TaggedEnum("Tag".into()),
        Number,
        String,
        Bool,
        Unit,
        Option(Box::new(Number)),
        List(Box::new(Bool)),
        BoundedList(Box::new(Number), 8),
        Record("水\"".into()),
        Action(None),
        Unknown,
        Action(Some(vec![Number])),
        Record("".into()),
    ];
    for i in 0..15 {
        inputs.push(Option(Box::new(List(Box::new(inputs[i].clone())))));
    }
    for t in inputs {
        let mut a = ty::Types::default();
        let root = a.add(&t);
        println!(
            "{}\t{:?}\t{:?}\t{}\t{}",
            root,
            a.rows,
            a.names,
            hex(&a.text),
            hex(contract::lean::ty(&t).as_bytes())
        );
    }
}

fn paths() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};
    for raw in [
        b"".as_slice(),
        b".",
        b"..",
        b"/",
        b"/..",
        b"file",
        b"./file",
        b"./../file",
        b"abc/def/",
        b"///a/./b",
        b"/a//b/./c/",
        b"/x/./.",
        b"../d/../x",
        b"a//./b/.",
        b"\x80/a",
        b"\xed\xaf\xab/./c",
        b"\xce\xb1/\xf0\x9f",
        b"\xe2\x80/a",
        b"\xc2/a",
        b"\0/x",
    ] {
        let path = Path::new(OsStr::from_bytes(raw));
        let dir = path
            .parent()
            .filter(|x| !x.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let msg = format!("{}: denied", path.display());
        println!(
            "{}\t{}\t{}",
            hex(raw),
            hex(dir.as_os_str().as_bytes()),
            hex(msg.as_bytes())
        );
    }
}
