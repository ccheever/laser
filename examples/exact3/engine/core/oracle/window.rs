use super::{draw, k};
use exact_core::{
    window2d::{CellCoord, Window2D},
    CoreFault,
};
use std::io::{BufWriter, Write};

fn key(xy: CellCoord) -> u64 {
    u64::from(xy.row) << 32 | u64::from(xy.col)
}

// Enumerate via the public coordinate API, including gaps and sticky
// overlap. The delta order below comes straight from Exact3.
fn reference(ops: &[u32]) -> Vec<u64> {
    let mut w = Window2D::new(ops[0], ops[1], ops[2], ops[3]).unwrap();
    let mut trace = Vec::new();
    for q in ops[4..].chunks_exact(6) {
        let d = match w.scroll_step(q[0]..q[1], q[2]..q[3]) {
            Ok(d) => Some(d),
            Err(CoreFault::OutOfBounds) => None,
            Err(e) => panic!("{e:?}"),
        };
        let row = w.visible_rows();
        let col = w.visible_cols();
        trace.extend([
            if d.is_some() { 0 } else { 10 },
            w.version(),
            row.start as u64,
            row.end as u64,
            col.start as u64,
            col.end as u64,
            w.realized_count() as u64,
            w.cell_id(CellCoord {
                row: q[4],
                col: q[5],
            })
            .map_or(0, |id| id.0),
        ]);
        if let Some(d) = d {
            trace.extend([
                d.woke_engine as u64,
                d.entered.len() as u64,
                d.left.len() as u64,
            ]);
            for &(coord, id) in d.entered.iter().chain(&d.left) {
                trace.extend([key(coord), id.0]);
            }
        } else {
            trace.extend([0; 3]);
        }
        let base = trace.len();
        for r in (0..ops[2]).chain(row.clone().filter(|&r| r >= ops[2])) {
            for c in (0..ops[3]).chain(col.clone().filter(|&c| c >= ops[3])) {
                let coord = CellCoord { row: r, col: c };
                if let Some(id) = w.cell_id(coord) {
                    trace.extend([key(coord), id.0]);
                }
            }
        }
        assert_eq!((trace.len() - base) / 2, w.realized_count());
    }
    trace
}

pub fn check() {
    let mut file = BufWriter::new(std::fs::File::create("traces.bin").unwrap());
    let mut steps = 0;
    let mut words = 0;
    let mut run = |ops: &[u32]| {
        let expected = reference(ops);
        let mut actual = vec![u64::MAX; expected.len() + 1];
        let n = k::core_window_trace(ops, &mut actual).unwrap() as usize;
        assert_eq!(n, expected.len());
        assert_eq!(actual[n], u64::MAX);
        for (i, &e) in expected.iter().enumerate() {
            assert_eq!(actual[i], e, "word {i} in {ops:?}");
        }
        steps += (ops.len() - 4) / 6;
        words += n;
        for v in [ops.len() as u32, n as u32].iter().chain(ops) {
            file.write_all(&v.to_le_bytes()).unwrap();
        }
        for v in expected {
            file.write_all(&v.to_le_bytes()).unwrap();
        }
    };
    run(&[
        100000, 100, 1, 1, 10, 20, 5, 10, 15, 7, 10, 20, 5, 10, 0, 0, 11, 21, 5, 10, 15, 7, 11, 21,
        6, 11, 0, 0,
    ]);
    let m = u32::MAX;
    run(&[
        m,
        m,
        1,
        2,
        0,
        0,
        0,
        0,
        0,
        0,
        m - 2,
        m,
        m - 3,
        m,
        m - 1,
        m - 1,
        m,
        m,
        0,
        0,
        0,
        1,
        0,
        0,
        0,
        0,
        0,
        0,
    ]);
    run(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0]);
    let mut seed = 0x822f8;
    for _ in 0..64 {
        let mut ops = vec![24, 18, draw(&mut seed) % 5, draw(&mut seed) % 5];
        for i in 0..64 {
            let mut r = [draw(&mut seed) % 25, draw(&mut seed) % 25];
            let mut c = [draw(&mut seed) % 19, draw(&mut seed) % 19];
            if i % 7 != 2 {
                r.sort();
                c.sort();
            }
            if i % 9 == 8 {
                let n = ops.len();
                ops.extend_from_within(n - 6..n - 2);
            } else {
                if i % 11 == 10 {
                    r[1] = 25;
                }
                ops.extend(r);
                ops.extend(c);
            }
            ops.extend([draw(&mut seed) % 26, draw(&mut seed) % 20]);
        }
        run(&ops);
    }
    println!("native viewport {steps} steps, {words} words");
}
