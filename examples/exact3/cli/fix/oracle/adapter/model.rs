#[path = "loan.rs"]
mod loan;
use crate::parse::Reader;

// The source item slice outlives every borrowed row. K returns offsets
// into that slice and never receives a native pointer.
fn project(items: &[Item], records: &[&Diagnostic], dry: bool, query: u32) -> Vec<u8> {
    let input = loan::Data::items(items, records).0;
    let mut work = vec![0; 5 + items.len() * 4];
    let mut out = vec![0; 128 + 2 * input.len()];
    loop {
        let n =
            crate::bridge::library::xcli_fix_rows(&input, dry, query, &mut work, &mut out).unwrap();
        if n == -1 {
            out.resize(out.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        out.truncate(usize::try_from(n).unwrap());
        return out;
    }
}

pub fn rows<'i, 'a>(items: &'i [Item<'a>]) -> Vec<Row<'i, 'a>> {
    let bytes = project(items, &[], false, 1);
    let mut r = Reader(&bytes[16..]);
    let rows = (0..r.num())
        .map(|_| {
            let members: Vec<_> = (0..r.num()).map(|_| &items[r.num()]).collect();
            let first = members[0];
            Row {
                path: &first.file.written,
                identity: &first.file.identity,
                outcome: &first.outcome,
                items: members,
            }
        })
        .collect();
    assert!(r.0.is_empty());
    rows
}

pub fn counts(items: &[Item]) -> Counts {
    let bytes = project(items, &[], false, 1);
    let mut r = Reader(&bytes);
    Counts {
        applied: r.num(),
        would_apply: r.num(),
        skipped: r.num(),
        failed: r.num(),
    }
}

pub fn artifacts(items: &[Item]) -> Vec<Artifact> {
    let bytes = project(items, &[], false, 4);
    let mut r = Reader(&bytes);
    let artifacts = (0..r.num())
        .map(|_| Artifact {
            path: r.text(),
            revision: r.text(),
            bytes: u64::from_le_bytes(r.take(8).try_into().unwrap()),
        })
        .collect();
    assert!(r.0.is_empty());
    artifacts
}

pub fn result(items: &[Item], records: &[&Diagnostic], dry_run: bool) -> Value {
    let bytes = project(items, records, dry_run, 2);
    let mut r = Reader(&bytes);
    let n = r.num();
    let value = serde_json::from_slice(r.take(n)).unwrap();
    assert!(r.0.is_empty());
    value
}

pub fn text(items: &[Item]) -> String {
    let bytes = project(items, &[], false, 3);
    let mut r = Reader(&bytes);
    let value = r.text();
    assert!(r.0.is_empty());
    value
}
