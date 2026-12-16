// Each generated binding is bypassed separately in a scratch build.
// Run both public ingestion paths and compare all materialized results.
#![allow(dead_code, unused_imports)]
use std::ops::Bound::*;
mod format {
    pub const ENTRY_HEADER: usize = 6;
}
mod k {
    include!(env!("ROW_BINDINGS"));
}
include!(env!("ROW_SOURCE"));
#[path = "rows.rs"]
mod adapter;

#[test]
fn agreement() {
    let mut rust = rows::Rows::default();
    let mut port = adapter::Rows::default();
    let value = vec![3; 40_000];
    for key in [b"z".as_slice(), b"a", b"zz", b"abcd", b"z", b"aa"] {
        macro_rules! gather {
            ($table:ident) => {{
                let i = $table.room(key.len() + value.len());
                $table.buffers[i].extend(key);
                $table.buffers[i].extend(&value);
                $table.gather(i, key.len(), Some(value.len()));
            }};
        }
        gather!(rust);
        gather!(port);
    }
    rust.order();
    port.order();
    macro_rules! observe {
        ($table:ident) => {{
            let forward = $table.range(Unbounded, Unbounded).collect::<Vec<_>>();
            let back = $table
                .range(Excluded(b"a"), Included(b"z"))
                .rev()
                .collect::<Vec<_>>();
            let answer = $table.get(b"z");
            (
                $table.entries,
                $table.longest,
                $table.max_key(),
                $table.put_bytes,
                $table
                    .buffers
                    .iter()
                    .map(|b| (b.capacity(), b.len()))
                    .collect::<Vec<_>>(),
                forward,
                back,
                answer,
                $table.work.each_ref().map(|w| w.get()),
            )
        }};
    }
    assert_eq!(observe!(rust), observe!(port));
    for (key, value) in [
        (b"z".as_slice(), Some(b"new".as_slice())),
        (b"abcd", None),
        (b"longer", Some(b"")),
        (b"absent", None),
    ] {
        rust.apply(key, value);
        port.apply(key, value);
        assert_eq!(observe!(rust), observe!(port));
    }
}
