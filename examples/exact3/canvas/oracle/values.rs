use exact_canvas::{font, geom::*, Causes, DomException, DrawError, ImageData};
fn doubles(values: &[f64]) -> Vec<u8> {
    values.iter().flat_map(|n| n.to_le_bytes()).collect()
}
fn values() {
    for i in 0..=255 {
        let c = Causes(i);
        for other in [Causes(i.rotate_left(1)), Causes(1)] {
            let mut a = vec![
                c.is_empty() as u8,
                c.has(other) as u8,
                c.with(other).0,
                exact_canvas::composite_clips_extent(i as usize) as u8,
            ];
            blob(&mut a, c.primary().as_bytes());
            blob(&mut a, c.names().join(",").as_bytes());
            blob(
                &mut a,
                exact_canvas::COMPOSITE
                    .get(i as usize)
                    .unwrap_or(&"")
                    .as_bytes(),
            );
            emit("causes", &[i, other.0], &a);
        }
    }
    for (name, message) in [
        ("", ""),
        ("", "draw failed"),
        ("RangeError", "negative radius"),
        ("TypeError", "bad π"),
    ] {
        let e = if name.is_empty() {
            DrawError::from(message)
        } else {
            DrawError::from(DomException {
                name,
                message: message.into(),
            })
        };
        emit(
            "error",
            &[name.as_bytes(), b"\0", message.as_bytes()].concat(),
            e.to_string().as_bytes(),
        );
    }
    let mut seed = 917u32;
    for i in 0..70 {
        let mut f = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as i32) as f64 / 65536.
        };
        let mut a = Matrix::new(f(), f(), f(), f(), f(), f());
        let mut b = Matrix::new(f(), f(), f(), f(), f(), f());
        if i == 0 {
            a = Matrix::new(1., 0., 0., 1., 10., 0.);
            b = Matrix::new(2., 0., 0., 2., 0., 0.);
        }
        if i == 1 {
            a = Matrix::IDENTITY;
            b = Matrix::new(0., 0., 0., 1., 0., 0.);
        }
        let m = a.then(b);
        let mut answer = m.operands().to_vec();
        let p = m.apply(1., 1.);
        answer.extend([m.det(), p.0, p.1]);
        if let Some(inv) = m.invert() {
            answer.extend(inv.operands());
        }
        emit(
            "matrix",
            &[doubles(&a.operands()), doubles(&b.operands())].concat(),
            &doubles(&answer),
        );
        let r = font::RawMetrics::from_slice(&[
            23.0146484375,
            -0.7861328125,
            24.080078125,
            7.197265625,
            0.185546875,
            10.,
            2.,
            8.15625,
            1.84375,
            8.,
            -2.,
        ]);
        let params = [i % 5, (i / 5) % 7, i / 35];
        let t = font::metrics(&r, params[0], params[1], params[2] != 0);
        emit(
            "metrics",
            &[params.to_vec(), doubles(&r.to_array())].concat(),
            &doubles(&[
                t.width,
                t.actual_bounding_box_left,
                t.actual_bounding_box_right,
                t.font_bounding_box_ascent,
                t.font_bounding_box_descent,
                t.actual_bounding_box_ascent,
                t.actual_bounding_box_descent,
                t.em_height_ascent,
                t.em_height_descent,
                t.hanging_baseline,
                t.alphabetic_baseline,
                t.ideographic_baseline,
            ]),
        );
    }
    for (w, h) in [
        (0, 1),
        (u32::MAX, u32::MAX),
        (65536, 65536),
        (7, 9),
        (1, 1),
        (9, 0),
    ] {
        for mode in 0..2 {
            let result = if mode == 0 {
                ImageData::new_with_sw(w, h)
            } else {
                Context2d::new().create_image_data_with_sw_and_sh(w as f64, h as f64)
            };
            let a = match result {
                Ok(im) => [vec![0], im.data].concat(),
                Err(e) => [vec![1], e.to_string().into_bytes()].concat(),
            };
            emit(
                "image",
                &[vec![mode], doubles(&[w as f64, h as f64])].concat(),
                &a,
            );
        }
    }
    for s in [
        "",
        "Hello World",
        "A\tB\n𝄞\r",
        "\u{000c}π",
        "three   spaces",
    ] {
        for width in [None, Some(4.), Some(100.), Some(f64::INFINITY), Some(-1.)] {
            let ctx = Context2d::new();
            ctx.set_letter_spacing("1em");
            ctx.set_word_spacing("1ex");
            ctx.set_font("20px serif");
            ctx.set_direction("rtl");
            ctx.set_text_align("start");
            ctx.set_text_baseline("top");
            let m = ctx.measure_text(s).unwrap();
            if let Some(w) = width {
                ctx.fill_text_with_max_width(s, 10., 60., w).unwrap()
            } else {
                ctx.fill_text(s, 10., 60.).unwrap()
            }
            let mut a = doubles(&[m.width]);
            for b in ctx.take_lists() {
                for r in records(&b).unwrap() {
                    if r.op == Op::FillText {
                        a.extend(doubles(&r.operands().collect::<Vec<_>>()));
                    }
                }
            }
            emit(
                "text",
                &[
                    vec![width.is_some() as u8],
                    doubles(&[width.unwrap_or(0.)]),
                    s.as_bytes().to_vec(),
                ]
                .concat(),
                &a,
            );
        }
    }
}
