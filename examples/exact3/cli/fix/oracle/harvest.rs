#![allow(dead_code, unused_imports)]
mod model;
use exact_diag::{ids, Action, Applicability, Diagnostic, FileEdit, Fix, Id, Severity};
use model::*;
use std::path::PathBuf;
mod cases;
mod loan;
fn put(d: &mut Vec<u8>, n: usize) {
    d.extend(u32::try_from(n).unwrap().to_le_bytes())
}
fn part(d: &mut Vec<u8>, raw: &[u8]) {
    put(d, raw.len());
    d.extend(raw)
}
fn render(items: &[Item], records: &[&Diagnostic], dry: bool) -> (Vec<u8>, Vec<u8>) {
    let data = loan::Data::items(items, records).0;
    let mut out = vec![];
    let c = counts(items);
    for n in [c.applied, c.would_apply, c.skipped, c.failed] {
        put(&mut out, n)
    }
    let groups = rows(items);
    put(&mut out, groups.len());
    for group in groups {
        put(&mut out, group.items.len());
        for item in group.items {
            put(
                &mut out,
                items.iter().position(|i| std::ptr::eq(item, i)).unwrap(),
            );
        }
    }
    part(
        &mut out,
        &serde_json::to_vec(&result(items, records, dry)).unwrap(),
    );
    part(&mut out, text(items).as_bytes());
    let artifacts = artifacts(items);
    put(&mut out, artifacts.len());
    for a in artifacts {
        part(&mut out, a.path.as_bytes());
        part(&mut out, a.revision.as_bytes());
        out.extend(a.bytes.to_le_bytes());
    }
    (data, out)
}
fn main() {
    let mut vectors = vec![];
    let mut seen = 0;
    cases::samples(|items, records| {
        let dry = seen % 2 != 0;
        let (input, want) = render(items, records, dry);
        if seen < 36 || seen >= 4000 {
            put(&mut vectors, usize::from(dry));
            part(&mut vectors, &input);
            part(&mut vectors, &want);
        }
        #[cfg(bridge)]
        check(&input, &want, dry, seen);
        seen += 1;
    });
    assert_eq!(seen, 4002);
    std::fs::write("rows.bin", vectors).unwrap();
    println!("{seen}");
}

#[cfg(bridge)]
mod k {
    include!(env!("XCLI_BINDINGS"));
}
#[cfg(bridge)]
fn check(input: &[u8], want: &[u8], dry: bool, index: usize) {
    let mut work = vec![0; 128];
    let mut out = vec![0; want.len()];
    let n = k::xcli_fix_rows(input, dry, 0, &mut work, &mut out).unwrap();
    assert_eq!(n as usize, want.len(), "size for item list {index}");
    assert_eq!(out, want, "item list {index}");
    let n = k::xcli_fix_rows(input, dry, 0, &mut work, &mut out[..want.len() - 1]).unwrap();
    assert_eq!(n, -1);
}
