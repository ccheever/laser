// The check appends this harness to the actual CellRect declaration and impl.
// Build twice so release arithmetic and checked panics are both reference results.
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let hi = i32::MAX;
    let lo = i32::MIN;
    for (x, y, w, h, c, r) in [
        (hi, 0, 1, 1, hi, 0),
        (hi - 1, 0, 1, 1, hi - 1, 0),
        (0, hi, 1, 1, 0, hi),
        (0, hi - 1, 1, 1, 0, hi - 1),
        (hi, 0, 1, 1, 0, 0),
        (0, hi, 0, 1, 0, hi),
        (lo, 0, -1, 1, lo, 0),
        (lo + 1, 0, -1, 1, lo + 1, 0),
        (0, lo, 1, -1, 0, lo),
        (0, lo + 1, 1, -1, 0, lo + 1),
        (hi, hi, 1, 1, hi, hi - 1),
        (0, hi, 1, 1, 1, hi),
        (lo, lo, hi, hi, -2, -2),
        (lo, lo, hi, hi, -1, -2),
    ] {
        let rect = CellRect { x, y, w, h };
        let result = std::panic::catch_unwind(|| rect.contains(c, r)).map_or(2, u32::from);
        println!("edge {x} {y} {w} {h} {c} {r} {result}");
    }
    for (a, w, b, v) in [
        (hi, 1, 0, 1),
        (hi - 1, 1, 0, 1),
        (0, 1, hi, 1),
        (0, 1, hi - 1, 1),
        (lo, -1, 0, 1),
        (lo + 1, -1, 0, 1),
        (0, 1, lo, -1),
        (0, 1, lo + 1, -1),
        (lo, 0, hi, 0),
        (lo, 0, 0, 0),
        (lo, 0, 1, 0),
        (lo, 1, 1, 0),
        (lo, -1, lo, -1),
        (lo, hi, lo, hi),
        (hi, 1, hi, 1),
        (7, -1, 5, 10),
    ] {
        let left = CellRect {
            x: a,
            y: 0,
            w,
            h: 1,
        };
        let right = CellRect {
            x: b,
            y: 0,
            w: v,
            h: 1,
        };
        let answer = match std::panic::catch_unwind(|| left.intersect(right)) {
            Ok(r) => ((r.x as u32 as u64) << 32) | r.w as u64,
            Err(e) => match *e.downcast_ref::<&str>().unwrap() {
                "attempt to add with overflow" => u64::MAX,
                "attempt to subtract with overflow" => u64::MAX - 1,
                _ => unreachable!(),
            },
        };
        println!("intersection {a} {w} {b} {v} {answer}");
    }
}
