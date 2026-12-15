fn geometry() {
    interior_cases();
    use exact_core::layout_seam::LayoutKind;
    use exact_core_layout::{font_index, leaf_policy, scroll, terminal};
    for kind in LayoutKind::ALL {
        let [a, b] = leaf_policy(kind);
        emit(4, &[kind as u32], &[terminal::kind_id(kind), a, b]);
    }
    for family in [0, 1, 2, 3, 4, 5, 6, 7, 8, 13, 255, 65535] {
        for slant in [0, 2] {
            emit(
                5,
                &[family as u32, slant as u32],
                &[font_index(family, slant)],
            );
        }
    }
    for (y, h) in [
        (-80 * 64, 180 * 64),
        (i32::MAX, 1),
        (i32::MIN, -1),
        (-1, 1),
        (0, 0),
    ] {
        let a = [0, 0, 200 * 64, 100 * 64, 0, y, 300 * 64, h, 0, 0, 0, 0];
        emit(6, &a.map(|x| x as u32), &scroll(a));
        let b = [5, -2, 9, 7, 3, y, 5, h, 1, 4, 9, 16];
        emit(6, &b.map(|x| x as u32), &scroll(b));
    }
    for v in [
        i32::MIN,
        i32::MIN + 1,
        -1024,
        -768,
        -513,
        -512,
        -511,
        -256,
        -1,
        0,
        255,
        256,
        511,
        512,
        513,
        i32::MAX,
    ] {
        let mut a = vec![
            v as u32,
            0,
            1,
            2,
            2f32.to_bits(),
            3,
            0x7fc01234,
            1,
            9f32.to_bits(),
        ];
        for _ in 0..10 {
            a.extend([1, v as u32]);
        }
        a.push(0);
        emit(7, &a, &terminal::quantized(&a));
    }
    for bits in [
        0,
        0x80000000,
        0x7fc12345,
        0x7f800000,
        0xff800000,
        0x7f7fffff,
        1e20f32.to_bits(),
        (-1e20f32).to_bits(),
        0x5affffff,
        0x5b000000,
        0x5b000001,
        1,
        0x80000001,
        0x00800000,
        0x807fffff,
        4f32.to_bits(),
        8f32.to_bits(),
        (-8f32).to_bits(),
        (-3.5f32).to_bits(),
        12f32.to_bits(),
        24f32.to_bits(),
    ] {
        let mut a = vec![0, 0, bits, 2, bits, 3, bits, 2, bits];
        for i in 0..10 {
            if i == 5 {
                a.extend([0, 0]);
            } else {
                a.extend([2, bits]);
            }
        }
        a.push(0);
        emit(7, &a, &terminal::quantized(&a));
    }
}

fn interior_cases() {
    use exact_core::layout_seam::LayoutKind;
    for kind in LayoutKind::ALL {
        for (scroll, sides) in [
            (false, [0; 8]),
            (true, [1, 2, 3, 4, -1, -2, -3, -4]),
            (true, [i32::MAX, i32::MIN, 0, 7, 1, -1, -1, 3]),
            (false, [0, 0, 0, 0, 0, 0, 0, 5]),
        ] {
            let (native, result) = exact_core_layout::interior(kind, scroll, sides);
            let mut src = vec![kind as u32, native as u32, scroll as u32];
            src.extend(sides.map(|x| x as u32));
            emit(26, &src, &result);
        }
    }
}
