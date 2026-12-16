#[cfg(not(edge_profile))]
use super::{black_box, measure, samples};

// Both paths return the exact equal range, opening status and continuity.
// Typed payloads live outside the measurement in each implementation.
type Row = (u64, u32, bool);
type Answer = (usize, usize, u32, bool);

fn rust_query(rows: &[Row], byte: u64, right: u64, a: u64, b: u64) -> Answer {
    let first = rows.partition_point(|r| r.0 < byte);
    let end = first + rows[first..].partition_point(|r| r.0 == byte);
    let status = if first == end {
        0
    } else if rows[first..end].iter().any(|r| r.1 == 1) {
        2
    } else {
        1
    };
    (
        first,
        end,
        status,
        a == b && rows.get(end).is_none_or(|r| r.0 > right),
    )
}

// Compile counters only in the separate, untimed profile. Index zero is
// the begin call. Slots 1 through 4 count responses by requested phase.
#[cfg(edge_profile)]
thread_local! {
    static CALLS: std::cell::Cell<[usize;5]> = const { std::cell::Cell::new([0;5]) };
}

#[cfg(edge_profile)]
fn note(phase: u32) {
    CALLS.with(|calls| {
        let mut counts = calls.get();
        counts[phase as usize] += 1;
        calls.set(counts);
    });
}

fn k_query(rows: &[Row], byte: u64, right: u64, a: u64, b: u64) -> Answer {
    let run = |mode| {
        #[cfg(edge_profile)]
        note(0);
        let mut q = engine_k::te_edge_begin(rows.len() as u64, byte, right, a, b, mode).unwrap();
        while q.phase != 0 {
            #[cfg(edge_profile)]
            note(q.phase);
            let (at, tag, flag) = rows[q.at as usize];
            let (kind, paint) = if q.phase == 3 {
                (tag, flag)
            } else {
                (0, false)
            };
            assert!(engine_k::te_edge_step(&mut q, at, kind, paint).unwrap());
        }
        q
    };
    let span = run(0);
    (
        span.first as usize,
        span.lo as usize,
        run(1).answer,
        run(2).answer != 0,
    )
}

pub fn cases() {
    let mut rows: Vec<Row> = (0..4096)
        .map(|i| {
            (
                i / 4 * 3,
                if (i / 4 + i % 4) % 5 == 1 { 1 } else { 2 },
                i % 2 == 0,
            )
        })
        .collect();
    rows.push((u64::MAX, 1, false));
    let inputs: Vec<_> = (0..3100u64)
        .chain([u64::MAX])
        .map(|i| (i, i.saturating_add(2), 0, (i % 7 == 0) as u64))
        .collect();
    for &(i, j, a, b) in &inputs {
        assert_eq!(rust_query(&rows, i, j, a, b), k_query(&rows, i, j, a, b));
    }
    #[cfg(edge_profile)]
    CALLS.with(|calls| println!("{:?}", calls.get()));
    #[cfg(not(edge_profile))]
    samples("edge_queries", |k| {
        let query = if k { k_query } else { rust_query };
        measure(
            || {
                for &(i, j, a, b) in black_box(&inputs) {
                    black_box(query(black_box(&rows), i, j, a, b));
                }
            },
            8,
        )
    });
}

#[cfg(edge_profile)]
fn main() {
    cases()
}
