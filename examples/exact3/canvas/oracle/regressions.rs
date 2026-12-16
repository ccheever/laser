// Identical observations in the stock executable and the integrated tests.
// Each group has a separate assertion, independent of the legacy probe.
pub fn observations(group: usize) -> String {
    use subject::{
        color, context, font, list, seam, Causes, Context2d, DrawError, Frame, Matrix, Path2d,
        TextEngine,
    };
    match group {
        0 => {
            let flags = Causes::FRAME.with(Causes::MOUNT);
            let bits = (
                flags.has(Causes::FRAME),
                flags.has(Causes::SIZE),
                flags.is_empty(),
                Causes(0).is_empty(),
                flags.names(),
                flags.primary(),
            );
            let messages = (
                DrawError::from("message").to_string(),
                list::Malformed("broken".into()).to_string(),
                color::alpha_text(0.375),
            );
            let extent: Vec<_> = (0..26).map(subject::composite_clips_extent).collect();
            format!("{bits:?} {messages:?} {extent:?} {:?}", Frame::default())
        }
        1 => {
            let raw = font::Estimate.measure(&font::TextRun {
                text: "a b😀",
                font: &subject::Font::default(),
                rtl: true,
                kerning: 0,
                letter_spacing: 2.,
                word_spacing: 3.,
            });
            let shifts = [0, 1, 2, 3, 4, 5].map(|b| font::baseline_shift(&raw, b));
            let metrics = (
                raw.to_array(),
                shifts,
                font::align_fraction(1, true),
                font::align_fraction(2, false),
                font::length_px("3.5em", false),
            );
            let mut args = vec![];
            list::text_operands("é🌻", &mut args);
            let mut w = list::Writer::new();
            w.op(list::Op::LineDash, &args);
            let n = w.ops();
            let b = w.finish();
            let row = &list::records(&b).unwrap()[0];
            let words = (
                row.op.name(),
                row.op.arity(),
                list::Op::MoveTo.arity(),
                list::text_at(row, 0),
                n,
            );
            format!("{metrics:?} {words:?}")
        }
        2 => {
            let ctx = Context2d::new();
            for _ in 0..26217 {
                ctx.fill_rect(2., 1., 3., 5.);
            }
            format!(
                "{:?}",
                ctx.take_lists().iter().map(Vec::len).collect::<Vec<_>>()
            )
        }
        3 => {
            let ctx = Context2d::new();
            let env = context::Env::default();
            let images = context::images_in(&env.images);
            ctx.set_env(env);
            ctx.draw_image_with_image_handle("α", 1., 2.).unwrap();
            let requests = images.take_requests();
            let subscribers = images.answer("α", Ok((7, 9)), &[15]);
            ctx.draw_image_with_image_handle("α", 3., 4.).unwrap();
            let invalid = ctx.create_pattern_with_image_handle("α", "bogus").err();
            let pattern = ctx
                .create_pattern_with_image_handle("α", "repeat-y")
                .unwrap()
                .unwrap();
            pattern.set_transform(&Matrix::default()).unwrap();
            ctx.set_fill_style_canvas_pattern(&pattern);
            let gradient = ctx.create_linear_gradient(0., 1., 2., 3.).unwrap();
            let equality = (pattern == pattern.clone(), gradient == gradient.clone());
            format!(
                "{requests:?} {subscribers:?} {invalid:?} {equality:?} {:?}",
                ctx.take_lists()
            )
        }
        4 => {
            let ctx = Context2d::new();
            let p = Path2d::new_with_path_string("M0 3L4 9");
            p.add_path(&p);
            let error = p.arc(0., 0., -7., 1., 3.).unwrap_err();
            ctx.stroke_with_path(&p);
            format!("{error:?} {:?}", ctx.take_lists())
        }
        5 => {
            // Cross actual boundaries with a valid record and a failed finite scan.
            let mut w = list::Writer::new();
            w.op(list::Op::LineDash, &vec![1.; 131073]);
            w.op(list::Op::StrokeText, &[1., 2., 3., 4.]);
            let mut b = w.finish();
            let scan = list::draws_text(&b);
            let rows = list::records(&b).unwrap().len();
            let pass = list::check(&b, &mut vec![]);
            b[1048592..1048600].copy_from_slice(&f64::NAN.to_le_bytes());
            let fail = list::check(&b, &mut vec![]);
            let stray = seam::base64_decode(&("=".repeat(16383) + "Y=W=Jj==A"));
            let long=format!("{}{{\"lists\":[\"YQ\"],\"frame\":true,\"error\":\"\\ud83d\\ude00\",\"notes\":[\"ä\"]}}"," ".repeat(16379));
            let error = seam::reply(&(" ".repeat(32769) + "{123"));
            let parsed = seam::reply(&long);
            format!("{scan} {rows} {pass:?} {fail:?} {stray:?} {error:?} {parsed:?}")
        }
        6 => {
            // Zero-filled pages stay sparse. Read only the headers and tail.
            let limit = 1usize << 32;
            let mut bytes = vec![0; limit + 24];
            bytes.truncate(limit + 16);
            let zero = &bytes[..limit];
            let invalid = (
                list::draws_text(zero),
                list::records(zero).unwrap_err(),
                list::check(zero, &mut vec![]),
                seam::reply(std::str::from_utf8(zero).unwrap()),
            );
            bytes[..8].copy_from_slice(&list::Writer::new().finish());
            bytes[8..12].copy_from_slice(&(list::Op::LineDash as u32).to_le_bytes());
            bytes[12..16].copy_from_slice(&536870912u32.to_le_bytes());
            let rows = list::records(&bytes).unwrap();
            let big = (
                rows.len(),
                rows[0].len(),
                rows[0].at(536870911),
                list::draws_text(&bytes),
            );
            bytes.extend_from_slice(&(list::Op::FillText as u32).to_le_bytes());
            bytes.extend_from_slice(&0u32.to_le_bytes());
            let tail = list::draws_text(&bytes);
            bytes[limit + 16..limit + 20].copy_from_slice(&u32::MAX.to_le_bytes());
            let message = list::records(&bytes).unwrap_err();
            format!("{invalid:?} {big:?} {tail} {message:?}")
        }
        _ => unreachable!(),
    }
}
