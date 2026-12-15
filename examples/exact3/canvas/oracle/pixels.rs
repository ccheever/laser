fn operands(ctx: &Context2d, op: Op, skip: usize, limit: usize) -> Vec<u8> {
    let mut words = vec![];
    for b in ctx.take_lists() {
        for r in records(&b).unwrap() {
            if r.op == op {
                words.extend(r.operands().skip(skip).take(limit));
            }
        }
    }
    doubles(&words)
}
fn pixels() {
    for n in [0usize, 1, 3, 4, 7, 8, 12, 24, 36, 60] {
        for w in [0u32, 1, 2, 3] {
            for h in [None, Some(0u32), Some(2), Some(3)] {
                let mut data = vec![h.is_some() as u8];
                data.extend(w.to_le_bytes());
                data.extend(h.unwrap_or(0).to_le_bytes());
                data.extend((n as u64).to_le_bytes());
                let mut result = vec![];
                match ImageData::new_with_u8_clamped_array_and_sh(vec![17; n], w, h) {
                    Ok(im) => {
                        result.push(0);
                        result.extend(im.height.to_le_bytes());
                    }
                    Err(e) => {
                        result.push(1);
                        result.extend(e.to_string().as_bytes());
                    }
                }
                emit("array", &data, &result);
            }
        }
    }
    let image = ImageData::new_with_u8_clamped_array_and_sh((0..48).collect(), 4, Some(3)).unwrap();
    let mut seed = 123456u32;
    for i in 0..80 {
        let ctx = Context2d::new();
        let env = exact_canvas::Env::default();
        exact_canvas::images_in(&env.images).answer("pic", Ok((4, 3)), &[]);
        ctx.set_env(env);
        let n = [2, 4, 8][i % 3];
        let mut args = [0.; 8];
        for v in &mut args {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *v = ((seed >> 15) % 41) as f64 / 4. - 5.;
        }
        if i == 2 {
            args = [-1., -2., 8., 9., 1., 2., 16., 27.];
        }
        if i == 5 {
            args = [4., 3., -5., -4., 10., 20., -3., -4.];
        }
        if i == 8 {
            args[2] = 0.;
        }
        if i == 9 {
            args[1] = f64::NAN;
        }
        let [x, y, w, h, u, v, a, b] = args;
        match n {
            2 => ctx.draw_image_with_image_handle("pic", x, y),
            4 => ctx.draw_image_with_image_handle_and_dw_and_dh("pic", x, y, w, h),
            _ => ctx.draw_image_with_image_handle_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                "pic", x, y, w, h, u, v, a, b,
            ),
        }
        .unwrap();
        emit(
            "draw",
            &doubles(&args[..n]),
            &operands(&ctx, Op::DrawImage, 1, 8),
        );
        let mut data = doubles(&args[..6]);
        data.extend(&image.data);
        let mut output = vec![];
        match ctx.put_image_data_with_dirty_x_and_dirty_y_and_dirty_width_and_dirty_height(
            &image, x, y, w, h, u, v,
        ) {
            Ok(()) => {
                output.push(0);
                output.extend(operands(&ctx, Op::PutImageData, 0, 16));
            }
            Err(e) => {
                output.push(1);
                output.extend(e.to_string().as_bytes());
            }
        }
        emit("put", &data, &output);
    }
}
fn measured() {
    struct Engine;
    impl exact_canvas::TextEngine for Engine {
        fn measure(&self, _: &exact_canvas::TextRun<'_>) -> font::RawMetrics {
            font::RawMetrics::from_slice(&[27., 1., 2., 3., 4., 5., 6., 7., 8., 9., -10.])
        }
    }
    for (a, align) in ["start", "end", "left", "right", "center"]
        .into_iter()
        .enumerate()
    {
        for (b, baseline) in [
            "top",
            "hanging",
            "middle",
            "alphabetic",
            "ideographic",
            "bottom",
        ]
        .into_iter()
        .enumerate()
        {
            for rtl in [false, true] {
                let ctx = Context2d::new();
                ctx.set_env(exact_canvas::Env {
                    text: Some(std::sync::Arc::new(Engine)),
                    rtl,
                    ..Default::default()
                });
                ctx.set_text_align(align);
                ctx.set_text_baseline(baseline);
                let width = if (a + b) % 2 == 0 { 14. } else { 42. };
                ctx.stroke_text_with_max_width("A", 1., 12., width).unwrap();
                let mut data = vec![a as u8, b as u8, rtl as u8];
                data.extend(doubles(&[
                    width, 27., 1., 2., 3., 4., 5., 6., 7., 8., 9., -10.,
                ]));
                emit("position", &data, &operands(&ctx, Op::StrokeText, 0, 4));
            }
        }
    }
}
