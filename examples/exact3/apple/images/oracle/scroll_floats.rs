mod k {
    include!(env!("AIM_ABI"));
}
fn main() {
    // Equality of dimensions in Rust is numeric. A NaN tree differs
    // from itself. The projection test separately checks the stored bits.
    let edges = [
        0, 0x80000000, 1, 0x80000001, 0x7f800000, 0xff800000, 0x7fc00001, 0x7f800001, 0x7f7fffff,
        0xff7fffff,
    ];
    let mut rows = 0;
    for p in 0..8 {
        for x in edges {
            for y in edges {
                let mut f = [0f32; 8];
                f[p] = f32::from_bits(x);
                f[p ^ 2] = f32::from_bits(y);
                let [width, height, w, h, ew, eh, pw, ph] = f;
                for extent in [false, true] {
                    let ok = (width, height) == (w, h) && (!extent || (ew, eh) == (pw, ph));
                    let actual = k::aim_scroll_row(
                        1,
                        true,
                        1,
                        1,
                        width,
                        height,
                        w,
                        h,
                        extent,
                        extent,
                        ew,
                        eh,
                        pw,
                        ph,
                        &[],
                        &[],
                    )
                    .unwrap();
                    assert_eq!(actual, u64::from(ok), "{p} {x:x} {y:x} {extent}");
                    rows += 1;
                }
            }
        }
    }
    let d = [
        0,
        0x8000000000000000,
        1,
        0x8000000000000001,
        0x7ff0000000000000,
        0xfff0000000000000,
        0x7ff8000000000001,
        0x7ff0000000000001,
        0x7fefffffffffffff,
        0xffefffffffffffff,
    ];
    let mut steps = 0;
    for x in d {
        for y in d {
            let [offset, maximum] = [x, y].map(f64::from_bits);
            let ok = offset.is_finite() && maximum.is_finite() && maximum >= 0.;
            let actual = k::aim_scroll_step(1, 1, offset, maximum, 0).unwrap();
            assert_eq!(actual, if ok { 3 } else { 0 }, "{x:x} {y:x}");
            steps += 1;
        }
    }
    println!("{rows} {steps}");
}
