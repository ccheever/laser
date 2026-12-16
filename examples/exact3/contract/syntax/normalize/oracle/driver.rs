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
    let max = MAX_LOAN / 10;
    assert_eq!(loan(max, 10, MAX_LOAN), 10 * max);
    assert_eq!(loan(max + 1, 10, MAX_LOAN), MAX_LOAN);
    assert_eq!(loan(usize::MAX, 10, MAX_LOAN), MAX_LOAN);
    assert_eq!(grow(1 << 31, MAX_LOAN).unwrap(), MAX_LOAN);
    assert_eq!(grow(MAX_LOAN - 1, MAX_LOAN).unwrap(), MAX_LOAN);
    assert_eq!(
        grow(MAX_LOAN, MAX_LOAN).unwrap_err().id,
        capacity_error().id
    );
    assert!(input_fits(
        u32::MAX / 4,
        u32::MAX / 2,
        MAX_LOAN,
        MAX_LOAN,
        MAX_LOAN
    ));
    assert!(!input_fits(u32::MAX / 4 + 1, 0, 0, 0, 0));
    assert!(!input_fits(0, u32::MAX / 2 + 1, 0, 0, 0));
    assert!(!input_fits(0, 0, MAX_LOAN + 1, 0, 0));
    assert!(!input_fits(0, 0, 0, MAX_LOAN + 1, 0));
    assert!(!input_fits(0, 0, 0, 0, MAX_LOAN + 1));
    let mut over = Input::default();
    over.range(0, MAX_LOAN + 1);
    assert_eq!(invoke(&over).err().unwrap().id, capacity_error().id);
    over.range(0, 0);
    assert_eq!(over.np, u32::MAX);
    over.nr = u32::MAX / 4;
    over.row(2, 0, &[]);
    assert_eq!(over.nr, u32::MAX);
    let (w, _, _, _) = pair(&file(vec![Node::Empty(sp(1))]));
    let error = invoke_with_limit(&w, 2).err().unwrap();
    assert_eq!(error.id, "syntax-normalization-capacity");
    assert_eq!(error.message, capacity_error().message);
    assert!(invoke(&w).is_ok());
    println!("loan limits and retry passed");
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
        let (d, s) = invoke(&w).unwrap();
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
