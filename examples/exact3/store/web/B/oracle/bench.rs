#![allow(dead_code, unused_imports)]
use exact_store_api::{Batch, Operation};
use std::hint::black_box;
use std::ops::Bound::Unbounded;
mod format {
    pub use exact_store_api::ENTRY_HEADER_BYTES as ENTRY_HEADER;
}

mod k {
    include!(env!("ROW_BINDINGS"));
}
include!(env!("ROW_SOURCE"));
#[path = "adapter/rows.rs"]
mod adapter;
include!(env!("ROW_MEASURE"));

mod shape {
    use super::*;
    include!(env!("ROW_SHAPE"));
    pub fn frozen() -> Vec<Batch> {
        let shape = Shape::Indexed;
        (0..shape.full()[0])
            .map(|commit| Batch::new(shape.operations(commit)).unwrap())
            .collect()
    }
}

fn scan<'a>(edits: impl Iterator<Item = (&'a [u8], Option<&'a [u8]>)>) -> u64 {
    edits.fold(0, |h, (k, v)| {
        k.iter()
            .chain(v.unwrap())
            .fold(h, |a, b| a.wrapping_mul(257).wrapping_add(u64::from(*b)))
    })
}

fn main() {
    let batches = shape::frozen();
    macro_rules! time {
        ($ty:ty) => {{
            measure::measured(0, || {
                let mut table = <$ty>::default();
                for batch in black_box(&batches) {
                    for (key, value) in batch.entries() {
                        let value = value.unwrap();
                        let i = table.room(key.len() + value.len());
                        table.buffers[i].extend_from_slice(key);
                        table.buffers[i].extend_from_slice(value);
                        table.gather(i, key.len(), Some(value.len()));
                    }
                }
                table.order();
                black_box((
                    table.entries,
                    table.put_bytes,
                    table.longest,
                    table.max_key(),
                    table.buffers.len(),
                    scan(table.range(Unbounded, Unbounded)),
                ))
            })
        }};
    }
    println!(
        "pair,first,entries,digest,rust_ns,k_ns,rust_calls,k_calls,rust_peak_bytes,k_peak_bytes"
    );
    for i in 0..=9 {
        let (r, k) = if i % 2 == 0 {
            let k = time!(adapter::Rows);
            (time!(rows::Rows), k)
        } else {
            (time!(rows::Rows), time!(adapter::Rows))
        };
        assert_eq!(r.0, k.0);
        if i > 0 {
            println!(
                "{i},{},{},{},{},{},{},{},{},{}",
                if i % 2 == 0 { "K" } else { "Rust" },
                r.0 .0,
                r.0 .5,
                r.2.as_nanos(),
                k.2.as_nanos(),
                r.1.calls,
                k.1.calls,
                r.1.peak,
                k.1.peak
            );
        }
    }
}
