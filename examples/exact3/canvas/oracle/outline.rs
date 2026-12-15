use exact_canvas::geom;
include!(env!("OUTLINE"));
fn outlines() {
    use outline::*;
    let mut seed = 12u32;
    for i in 0..89 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = (seed as i32 as f64) / 1e8;
        let m = match i {
            80 => Matrix::new(1., 2., 0., 1., x, x),
            81 => Matrix::new(1., 0., 2., 1., x, x),
            82 => Matrix::new(1., 0., 0., 2., x, x),
            83 => Matrix::new(2., 0., 0., 1., x, x),
            _ => match i % 8 {
                0 => Matrix::IDENTITY,
                1 => Matrix::new(1., 0., 0., 1., x, x),
                2 => Matrix::new(1., 2., -3., 4., 5., 6.),
                3 => Matrix::new(x, 0., 0., 1., 1e45, -1e45),
                4 => Matrix::new(0., 1., -1., 0., 5., 6.),
                5 => Matrix::new(0., 0., 0., 0., 0., 0.),
                6 => Matrix::new(-1., 0., 0., 3., x, x),
                _ => Matrix::new(x, 0., 0., -x, 2., 4.),
            },
        };
        let mut expected = doubles(&clamped(m).operands());
        if let Some(inv) = inverse(m) {
            expected.extend(doubles(&inv.operands()));
        }
        emit("opposite", &doubles(&m.operands()), &expected);
        let mut o = Outline::Empty;
        let mut data = vec![];
        let mut ans = vec![];
        let mut apply = |op: u8, a: &[f64]| {
            data.extend([op, u8::try_from(a.len()).expect("length exceeds u8")]);
            data.extend(doubles(a));
            match op {
                0 => o.move_to(a[0], a[1]),
                1 => o.line_to(a[0], a[1]),
                2 => o.close(),
                3 => o.other(),
                4 => o = o.rect(a[0], a[1], a[2], a[3]),
                5 => o.through(m),
                _ => unreachable!(),
            }
            ans.push(o.rectangle() as u8);
            match o {
                Outline::Empty => ans.push(0),
                Outline::Other => ans.push(6),
                Outline::Lines {
                    points,
                    count,
                    closed,
                } => {
                    ans.extend([count, closed as u8]);
                    for p in &points[..count as usize] {
                        for v in p {
                            ans.extend(v.to_le_bytes())
                        }
                    }
                }
            }
        };
        if i >= 86 {
            apply(0, &[1., 2.]);
            for j in 0..(i - 86) {
                apply(1, &[j as f64, 3.]);
            }
            apply(0, &[9., 8.]);
        } else if i == 84 {
            // Closed three-point path with the fourth point still zero.
            apply(0, &[0., 1.]);
            apply(1, &[1., 1.]);
            apply(1, &[1., 0.]);
            apply(2, &[]);
        } else if i % 3 == 0 {
            apply(4, &[x, 1., 1.25, 5.])
        } else {
            apply(2, &[]);
            apply(1, &[3., 4.]);
            apply(0, &[0., 0.]);
            apply(1, &[0., 1.]);
            apply(1, &[x, 1.]);
            apply(1, &[x, 0.]);
            if i % 3 == 1 {
                apply(1, &[0., if i % 2 == 0 { 1. } else { 0. }]);
            }
            if i % 7 == 0 {
                apply(1, &[1., 2.]);
                apply(1, &[1., 2.]);
            }
            apply(2, &[]);
        }
        apply(5, &m.operands());
        match i % 4 {
            0 => apply(0, &[0., 1.]),
            1 => apply(1, &[1., 2.]),
            2 => apply(4, &[0., 0., 3., 4.]),
            _ => apply(3, &[]),
        }
        emit("outline", &data, &ans);
    }
}
