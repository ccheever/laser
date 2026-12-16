#![allow(unused)]
include!(concat!(env!("here"), "/codec.rs"));
include!("adapter/call.rs");
include!("fixtures.rs");
include!("extra.rs");
fn pair(f: &File) -> (Input, Input, u32, u32) {
    let mut w = Input::default();
    f.write(&mut w);
    let mut stock = f.clone();
    let err = normalize_merged(&mut stock).err();
    let mut expected = Input::default();
    let root = u32::try_from(stock.write(&mut expected)).unwrap();
    let diagnostic = u32::try_from(err.write(&mut expected)).unwrap();
    (w, expected, root, diagnostic)
}
include!("generated.rs");
fn main() {
    if std::env::args().nth(1).as_deref() == Some("generate") {
        return generated();
    }
    let max = u32::MAX as usize / 10;
    assert_eq!(work_words(max), Some(10 * max));
    assert_eq!(work_words(max + 1), None);
    assert_eq!(work_words(usize::MAX), None);
    let data = std::fs::read("inputs.bin").unwrap();
    let mut b = data.as_slice();
    let mut cases = 0;
    let mut errors = 0;
    let mut changed = 0;
    let mut mismatches = 0;
    let mut detail = std::io::BufWriter::new(std::fs::File::create("answers.bin").unwrap());
    let mut run = |f: File| {
        use std::io::Write;
        let (w, e, root, err) = pair(&f);
        let before = w.packed();
        let after = e.packed();
        cases += 1;
        if err != u32::MAX {
            errors += 1;
        }
        if before != after {
            changed += 1;
        }
        for x in [cases, root, err] {
            detail.write_all(&x.to_le_bytes()).unwrap();
        }
        detail.write_all(&before).unwrap();
        detail.write_all(&after).unwrap();
        let (d, s) = invoke(&w);
        let expect = e.document();
        if s[5] != root
            || s[6] != err
            || d.rows != expect.rows
            || d.cells != expect.cells
            || d.ranges != expect.ranges
            || d.edges != expect.edges
            || d.bytes != expect.bytes
        {
            mismatches += 1;
            if mismatches <= 10 {
                eprintln!(
                    "mismatch {cases} {:?} expected {root} {err} got {s:?}",
                    f.components
                        .iter()
                        .map(|c| &c.name)
                        .take(4)
                        .collect::<Vec<_>>()
                );
                let show = |doc: &Output, id: u32, error: u32| {
                    format!(
                        "{:#?}\n{:#?}",
                        File::read(doc, id.into()),
                        Option::<SyntaxError>::read(doc, error.into())
                    )
                };
                for (key, str) in [
                    ("rust", show(&expect, root, err)),
                    ("k", show(&d, s[5], s[6])),
                ] {
                    std::fs::write(format!("{cases}.{key}"), str).unwrap();
                }
            }
        }
    };
    for f in fixtures() {
        run(f);
    }
    while !b.is_empty() {
        let w = Input::unpack(&mut b);
        run(File::read(&w.document(), (w.nr - 1).into()));
    }
    let extras = extra();
    std::fs::write("extra.count", extras.len().to_string()).unwrap();
    for f in extras {
        run(f);
    }
    println!("cases {cases} changed {changed} errors {errors} mismatches {mismatches}");
    assert_eq!(mismatches, 0);
}
