// Extra private-state probes compiled in a separate test run in scratch.
#[cfg(test)]
mod limits {
    use super::{Context, RECORDING_POINTS};
    use exact_canvas::list::{Op, Op::*, Writer};

    fn record(ops: &[(Op, &[f64])]) -> Vec<u8> {
        let mut w = Writer::new();
        for &(op, data) in ops {
            w.op(op, data);
        }
        w.finish()
    }

    fn check(cx: &mut Context, list: &[u8]) {
        let before = cx.retained;
        let result = cx.translate(&[list]);
        let status = match result {
            Ok(pass) => format!("ok {}", pass.0.len()),
            Err(e) => format!("{e:?} {e}"),
        };
        println!(
            "CP {before} {list:02x?} {status} {} {}",
            cx.retained, cx.state.dash_points
        );
    }

    #[test]
    fn boundary() {
        let missing = std::panic::catch_unwind(|| Context::new([1, 1]).unwrap().stops(42));
        assert!(missing.is_err());
        assert_eq!(
            crate::dashes::Refusal::from(exact_gpu_painter::Exhausted),
            crate::dashes::Refusal::Exhausted
        );
        let mut left = exact_gpu_painter::Allowance(usize::MAX);
        crate::dashes::Centreline::default()
            .again(&mut left)
            .unwrap();
        assert_eq!(left.0, usize::MAX);
        for size in [[0, 1], [1, 0], [1, 1], [u32::MAX, 1]] {
            println!("CP {size:?} {:?}", Context::new(size).map(|c| c.size()));
        }
        let mut cx = Context::new([16, 16]).unwrap();
        for list in [
            b"".as_slice(),
            b"abcdefgh",
            b"EC2D\x02\0\0\0",
            b"EC2D\x01\0\0\0\xfe\0\0\0\0\0\0\0",
        ] {
            check(&mut cx, list);
        }
        let g = (LinearGradient, &[1., 1., 1., 5., 5.][..]);
        let stop = (ColorStop, &[1., 0., 0., 0., 0., 1.][..]);
        let rect = (FillRect, &[0., 0., 8., 8.][..]);
        let path = (MoveTo, &[0., 0.][..]);
        let line = (LineTo, &[2., 4.][..]);
        let line2 = (LineTo, &[4., 4.][..]);
        let shade = (ShadowColor, &[1., 2., 3., 1.][..]);
        let off = (ShadowOffset, &[2., 1.][..]);
        let image = (Op::Image, &[1., 97.][..]);
        let dash = (LineDash, &[1., 1.][..]);
        let retry = record(&[rect]);
        let invalid: &[&[(Op, &[f64])]] = &[
            &[(FillColor, &[-f64::from_bits(1), 0., 0., 0.])],
            &[(StrokeColor, &[256., 0., 0., 0.])],
            &[(ShadowColor, &[0., 0., 0., 1.01])],
            &[(GlobalAlpha, &[1.01])],
            &[(GlobalAlpha, &[-1.])],
            &[(RadialGradient, &[1., 0., 0., -1., 0., 0., 1.])],
            &[(RadialGradient, &[1., 0., 0., 1., 0., 0., -1.])],
            &[g, g],
            &[g, (ColorStop, &[1., 1.1, 1., 1., 1., 1.])],
            &[g, (ColorStop, &[1., -0.1, 1., 1., 1., 1.])],
            &[(LineDash, &[0.])],
            &[(LineDash, &[-1., 1.])],
            &[(PutImageData, &[0., 0., 1., 1., 4294967296.])],
            &[(PutImageData, &[0., 0., 1., 1., -1.])],
            &[(PutImageData, &[0., 0., 1., 1., 0.5])],
        ];
        for ops in invalid {
            let mut cx = Context::new([16, 16])
                .unwrap()
                .with_dashes(crate::dash_double::COVERS_NOTHING);
            check(&mut cx, &record(ops));
        }
        let cases: &[&[(Op, &[f64])]] = &[
            &[path, line, line2, (Clip, &[0.])],
            &[g, stop, (FillGradient, &[1.]), rect],
            &[image, (DrawImage, &[1., 0., 0., 1., 1., 0., 0., 5., 5.])],
            &[(ClearRect, &[2., 2., 4., 4.])],
            &[(StrokeRect, &[0., 0., 4., 4.])],
            &[path, line, (Stroke, &[])],
            &[shade, off, path, line, line2, (Fill, &[0.])],
            &[shade, off, path, line, (Stroke, &[])],
            &[rect],
            &[shade, off, rect],
            &[(PutImageData, &[0., 0., 1., 1., 4294967295.])],
            &[dash, shade, off, path, line, (Stroke, &[])],
            &[(Save, &[]), dash, (Restore, &[]), rect],
        ];
        for ops in cases {
            let list = record(ops);
            for credit in 0..=48 {
                let counter = Box::leak(Box::new(crate::dash_double::Counting::default()));
                let mut cx = Context::new([16, 16]).unwrap().with_dashes(counter);
                cx.add_image(
                    "a",
                    crate::Image {
                        width: 1,
                        height: 1,
                        pixels: vec![[1, 2, 3, 255]],
                    },
                )
                .unwrap();
                cx.retained = RECORDING_POINTS - credit;
                check(&mut cx, &list);
                check(&mut cx, &retry);
                println!("CP cuts {}", counter.cuts());
            }
        }
    }
}
