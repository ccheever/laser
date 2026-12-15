// The binary corpus records every call, including repeated identical trials.
// It is regenerated from the pin, never checked in as megabytes of literals.
use std::io::{BufWriter, Write};
fn frame(kind: u8, parts: &[&[u8]]) {
    thread_local! {
        static STREAM: RefCell<BufWriter<std::fs::File>>=RefCell::new({
            let t=std::thread::current();
            let path=format!("{}/vectors/{}",env!("S"),t.name().unwrap().replace("::","_"));
            BufWriter::new(std::fs::File::create(path).unwrap())
        });
    }
    let old = crate::ALLOCATIONS.replace(None);
    STREAM.with(|cell| {
        let mut w = cell.borrow_mut();
        w.write_all(&[kind]).unwrap();
        for part in parts {
            w.write_all(&u16::try_from(part.len()).unwrap().to_le_bytes())
                .unwrap();
            w.write_all(part).unwrap();
        }
    });
    crate::ALLOCATIONS.set(old);
}
fn words(data: &[u64]) -> Vec<u8> {
    data.iter().flat_map(|v| v.to_le_bytes()).collect()
}
fn answer<T: Copy + Handle>(
    data: &mut Vec<u8>,
    ev: &Evaluation<T>,
    m: &Mode,
    keys: u64,
    calls: u64,
    failure: bool,
) -> (Vec<u64>, [u8; 32]) {
    let mut w = vec![0; 15];
    w[..3].copy_from_slice(&verdict(ev.verdict()));
    w[3] = ev.reads().count() as u64;
    w[4] = ev.changes().count() as u64;
    w[5] = ev.changes().map(|x| x.fields().count() as u64).sum();
    w[7] = keys;
    w[8] = calls;
    w[9] = if failure { 999 } else { 0 };
    w[12] = w[4];
    w[13] = w[5];
    let mut hash = [0; 32];
    if let Some(d) = m.dry {
        w[14] = (d.effect == EffectClass::Mutating) as u64;
        hash = d.receipt.0;
    }
    use DelegationDenial::*;
    let denial = match m.denied {
        None => [0, 0],
        Some(WriteNotPermitted) => [1, 0],
        Some(ReceiptRequired) => [2, 0],
        Some(ReceiptDrifted {
            actual_changed_rows,
            actual_changed_fields,
            ..
        }) => {
            w[12] = actual_changed_rows as u64;
            w[13] = actual_changed_fields as u64;
            [3, 0]
        }
        Some(CollectionNotAllowed { collection }) => [4, collection as u64],
        Some(RowBudgetExceeded {
            changed_rows,
            limit,
        }) => {
            w[12] = changed_rows as u64;
            [5, limit as u64]
        }
        Some(FieldBudgetExceeded {
            changed_fields,
            limit,
        }) => {
            w[13] = changed_fields as u64;
            [6, limit as u64]
        }
    };
    w[10..12].copy_from_slice(&denial);
    for read in ev.reads() {
        w.extend([read.collection as u64, read.key.len() as u64]);
        w.extend(found(Some(read.found)));
        for &v in read.key {
            w.extend(value(data, v));
        }
    }
    for change in ev.changes() {
        w.extend([
            change.collection as u64,
            change.key.len() as u64,
            2,
            change.row.word(),
        ]);
        for &v in change.key {
            w.extend(value(data, v));
        }
        w.push(change.fields().count() as u64);
        for (field, v) in change.fields() {
            w.push(field as u64);
            w.extend(value(data, v));
        }
    }
    (w, hash)
}
