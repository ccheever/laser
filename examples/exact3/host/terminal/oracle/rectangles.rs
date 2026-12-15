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
        println!("{x} {y} {w} {h} {c} {r} {result}");
    }
}
