// Independent comparisons against the pinned source. Each case owns a
// fresh generation, so even the first difference can be replayed alone.
#![allow(dead_code, unused_imports)]
use std::ops::Bound::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

mod format {
    pub const ENTRY_HEADER: usize = 6;
}
mod k {
    include!(env!("ROW_BINDINGS"));
}
include!(env!("ROW_SOURCE"));
#[path = "rows.rs"]
mod adapter;

macro_rules! totals {
    ($table:ident) => {
        (
            $table.entries,
            $table.longest,
            $table.max_key(),
            $table.put_bytes,
            $table.work.each_ref().map(|w| w.get()),
        )
    };
}

#[test]
fn refusals() {
    for (bytes, index, key, value) in [
        (0, 1, 0, None),
        (0, 1, 4, Some(8)),
        (3, 0, 4, None),
        (3, 0, 2, Some(2)),
        (65543, 0, 65543, Some(0)),
    ] {
        macro_rules! refuse {
            ($module:ident) => {{
                let mut t = $module::Rows::default();
                t.buffers.push(vec![42; bytes]);
                assert!(catch_unwind(AssertUnwindSafe(|| t.gather(index, key, value))).is_err());
                (totals!(t), t.buffers)
            }};
        }
        assert_eq!(refuse!(rows), refuse!(adapter));
    }
    for (index, key, value) in [
        (1usize << 32, 0, None),
        (0, 1usize << 32, None),
        (0, 0, Some(u32::MAX as usize)),
        (0, 0, Some(1usize << 32)),
    ] {
        let mut t = adapter::Rows::default();
        t.buffers.push(Vec::new());
        assert!(catch_unwind(AssertUnwindSafe(|| t.gather(index, key, value))).is_err());
        assert_eq!(totals!(t), (0, 0, 0, 0, [0; 5]));
    }
    let mut t = adapter::Rows::default();
    assert!(catch_unwind(AssertUnwindSafe(|| t.room(1usize << 32))).is_err());
    assert!(t.buffers.is_empty());
}

#[test]
fn overflow_policy() {
    macro_rules! observe {
        ($module:ident) => {{
            let mut t = $module::Rows::default();
            t.work[0].set(u64::MAX);
            let work = catch_unwind(AssertUnwindSafe(|| t.count(0, 1))).is_err();
            t.entries = u64::MAX;
            let edit = catch_unwind(AssertUnwindSafe(|| t.apply(b"key", Some(b"")))).is_err();
            (work, edit, totals!(t), t.buffers)
        }};
    }
    let expected = observe!(rows);
    assert_eq!(expected.0, cfg!(checked_overflow));
    assert_eq!(expected.0, expected.1);
    assert_eq!(expected, observe!(adapter));
}

fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn generated() {
    let mut state = 0xafe0_1517_8672_3456;
    let mut data = [0u8; 1024];
    let mut compared = 0;
    for case in 0usize..1_000_000 {
        let seed = state;
        let mut rust = rows::Rows::default();
        let mut port = adapter::Rows::default();
        let n = match case % 4096 {
            0 => data.len(),
            1 => 0,
            2 => 1,
            _ => (next(&mut state) % 32 + 1) as usize,
        };
        for part in data[..n].chunks_mut(8) {
            part.copy_from_slice(&next(&mut state).to_be_bytes()[..part.len()]);
        }
        if n > 0 {
            data[0] = case.to_le_bytes()[0];
        }
        let a = &data[..n];
        let mut other = data;
        if n > 0 && case % 3 != 0 {
            other[n - 1] ^= 128;
        }
        let b = &other[..if case % 7 == 0 { n / 2 } else { n }];
        let large;
        let value = match case % 5 {
            _ if case == 0 => {
                large = vec![255; 4 * 1024 * 1024];
                Some(large.as_slice())
            }
            0 => None,
            1 => Some(&b[..0]),
            _ => Some(b),
        };
        let input = [(a, value), (b, Some(a)), (b, None)];
        let edits = &input[..if case % 2 == 0 { 2 } else { 3 }];
        macro_rules! check {
            ($left:expr, $right:expr) => {
                assert_eq!($left, $right, "case {case}, seed {seed:x}, input {edits:?}")
            };
        }
        for &(key, val) in edits {
            macro_rules! gather {
                ($table:ident) => {{
                    let i = $table.room(key.len() + val.map_or(0, <[u8]>::len));
                    $table.buffers[i].extend(key);
                    $table.buffers[i].extend(val.unwrap_or_default());
                    $table.gather(i, key.len(), val.map(<[u8]>::len));
                    i
                }};
            }
            check!(gather!(rust), gather!(port));
        }
        rust.order();
        port.order();
        check!(rust.get(a), port.get(a));
        check!(totals!(rust), totals!(port));
        rust.apply(b, value);
        port.apply(b, value);
        check!(rust.buffers, port.buffers);
        check!(rust.get(b), port.get(b));
        check!(rust.get(b"\xff\0"), port.get(b"\xff\0"));
        let lo = [Included(a), Excluded(b), Unbounded][case % 3];
        let hi = [Excluded(a), Included(b), Unbounded][(case / 3) % 3];
        for (lo, hi) in [(lo, hi), (Unbounded, Unbounded)] {
            let mut left = rust.range(lo, hi);
            let mut right = port.range(lo, hi);
            for _ in 0..2 {
                check!(left.next_back(), right.next_back());
                check!(left.next(), right.next());
            }
        }
        check!(totals!(rust), totals!(port));
        compared += 1;
    }
    println!("compared {compared} generations");
}

macro_rules! gather_edit {
    ($table:ident, $key:expr, $value:expr) => {{
        let key: &[u8] = $key;
        let value: Option<&[u8]> = $value;
        let i = $table.room(key.len() + value.map_or(0, <[u8]>::len));
        $table.buffers[i].extend(key);
        $table.buffers[i].extend(value.unwrap_or_default());
        $table.gather(i, key.len(), value.map(<[u8]>::len));
    }};
}

macro_rules! compare_order {
    ($rust:ident, $port:ident) => {{
        macro_rules! snapshot {
            ($t:ident) => {{
                let forward = $t.range(Unbounded, Unbounded).collect::<Vec<_>>();
                let backward = $t.range(Unbounded, Unbounded).rev().collect::<Vec<_>>();
                (totals!($t), forward, backward, &$t.buffers)
            }};
        }
        assert_eq!(snapshot!($rust), snapshot!($port));
    }};
}

#[test]
fn order_after_apply() {
    let mut rust = rows::Rows::default();
    let mut port = adapter::Rows::default();
    macro_rules! run {
        ($t:ident) => {{
            $t.apply(b"m", Some(b"1"));
            gather_edit!($t, b"a", Some(b"2"));
            $t.order();
            ($t.get(b"m"), $t.get(b"a"))
        }};
    }
    let expected = run!(rust);
    let actual = run!(port);
    assert_eq!(totals!(rust), (2, 1, 1, 16, [0, 0, 6, 3, 0]));
    compare_order!(rust, port);
    assert_eq!(expected, actual);
}

#[test]
fn order_twice() {
    let mut rust = rows::Rows::default();
    let mut port = adapter::Rows::default();
    gather_edit!(rust, b"b", Some(b"1"));
    gather_edit!(port, b"b", Some(b"1"));
    gather_edit!(rust, b"a", None);
    gather_edit!(port, b"a", None);
    for _ in 0..2 {
        rust.order();
        port.order();
        compare_order!(rust, port);
    }
    assert_eq!(rust.get(b"b"), Some(Some(b"1".as_slice())));
    assert_eq!(port.get(b"b"), Some(Some(b"1".as_slice())));
    assert_eq!((port.put_bytes, port.max_key()), (8, 1));
    compare_order!(rust, port);
}

#[test]
fn split_boundary() {
    for descending in [false, true] {
        let mut rust = rows::Rows::default();
        let mut port = adapter::Rows::default();
        for i in 0..=512u16 {
            let key = (if descending { 512 - i } else { i }).to_be_bytes();
            rust.apply(&key, Some(&key));
            port.apply(&key, Some(&key));
            if i >= 254 {
                assert_eq!(rust.get(&key), port.get(&key));
                assert_eq!(
                    totals!(rust),
                    totals!(port),
                    "insert {i}, descending {descending}"
                );
                compare_order!(rust, port);
            }
        }
        // Append enough rows for two pages after a nontrivial directory.
        for i in (0..=256u16).rev() {
            let key = (513 + i).to_be_bytes();
            gather_edit!(rust, &key, Some(b"v"));
            gather_edit!(port, &key, Some(b"v"));
        }
        rust.order();
        port.order();
        compare_order!(rust, port);
        gather_edit!(rust, b"z", None);
        gather_edit!(port, b"z", None);
        rust.order();
        port.order();
        compare_order!(rust, port);
        for i in 0..770u16 {
            let key = i.to_be_bytes();
            rust.apply(&key, None);
            port.apply(&key, None);
        }
        compare_order!(rust, port);
    }
}

#[test]
fn varied_batches() {
    let mut state = 0x68a1cf3a08abe335;
    // Repeated order calls interleaved with applies and further gathers,
    // including duplicates and unsorted boundaries between batches.
    for case in 0..128 {
        let mut rust = rows::Rows::default();
        let mut port = adapter::Rows::default();
        for batch in 0..12usize {
            let count = [255, 0, 256, 257, 1, 0, 513, 255, 1, 256, 0, 0][batch];
            for i in 0..count {
                let b = next(&mut state).to_be_bytes();
                let key = &b[..(i + case + batch) % 9];
                let v = match i % 4 {
                    0 => None,
                    1 => Some(&b[..0]),
                    _ => Some(&b[3..]),
                };
                if batch % 3 == 0 {
                    rust.apply(key, v);
                    port.apply(key, v);
                } else {
                    gather_edit!(rust, key, v);
                    gather_edit!(port, key, v);
                }
            }
            rust.order();
            port.order();
            for _ in 0..8 {
                let b = next(&mut state).to_be_bytes();
                let key = &b[..(b[0] as usize) % 9];
                assert_eq!(
                    rust.get(key),
                    port.get(key),
                    "case {case}, batch {batch}, key {key:?}"
                );
            }
            compare_order!(rust, port);
        }
    }
}
