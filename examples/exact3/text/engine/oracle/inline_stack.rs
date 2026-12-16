use super::{black_box, inline_bench, measure, samples};
use engine_k::TeInlineOpen as Row;

// Use the same mutable loan, checks, full-width positions and encoded return.
fn rust_update(
    rows: &mut [Row],
    depth: u32,
    tag: u32,
    node: u32,
    generation: u32,
    paint: bool,
    position: u64,
) -> i64 {
    let Ok(len) = u32::try_from(rows.len()) else {
        return -1;
    };
    if depth > len || !(1..=8).contains(&tag) {
        return -1;
    }
    let d = depth as usize;
    if tag == 1 {
        if depth == len {
            return -2;
        }
        let decorated = u32::from(!paint || rows[..d].last().is_some_and(|r| r.decorated != 0));
        rows[d] = Row {
            node,
            generation,
            decorated,
            position,
        };
        return i64::from(depth) + 1;
    }
    if tag == 2 {
        if let Some(i) = rows[..d]
            .iter()
            .rposition(|r| r.node == node && r.generation == generation)
        {
            let row = &rows[i];
            let empty = if position.checked_sub(1) == Some(row.position) {
                i64::from(row.decorated) + 1
            } else {
                0
            };
            return i as i64 | empty << 32;
        }
    }
    i64::from(depth)
}

fn run<const K: bool>(edges: &[(bool, u32, u32, bool)], rows: &mut [Row], results: &mut [i64]) {
    let mut depth = 0;
    let mut pos = 0;
    for (&(open, node, generation, paint), result) in edges.iter().zip(results) {
        let tag = if open { 1 } else { 2 };
        *result = if K {
            engine_k::te_inline_update(rows, depth, tag, node, generation, paint, pos).unwrap()
        } else {
            rust_update(rows, depth, tag, node, generation, paint, pos)
        };
        assert!(*result >= 0);
        depth = *result as u32;
        pos += 1 + u64::from(*result >> 32 != 0);
    }
    assert_eq!(depth, 0);
}

pub fn cases() {
    let stream = inline_bench::edges();
    let mut rows = vec![Row::default(); 32];
    let mut control = vec![0; stream.len()];
    let mut answers = control.clone();
    run::<false>(&stream, &mut rows, &mut control);
    run::<true>(&stream, &mut rows, &mut answers);
    assert_eq!(answers, control);
    assert_eq!(answers.iter().filter(|v| **v >> 32 != 0).count(), 64);
    samples("inline_stack", |k| {
        let update = if k { run::<true> } else { run::<false> };
        measure(
            || {
                update(
                    black_box(&stream),
                    black_box(&mut rows),
                    black_box(&mut answers),
                );
                black_box(&answers);
            },
            128,
        )
    });
}
