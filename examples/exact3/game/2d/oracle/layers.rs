pub(super) fn checks() {
    use crate::report::Sample;
    use crate::row;
    for (n, w, h) in [
        (0, 1, 1),
        (1, 0, 1),
        (1, 1, 0),
        (1, 1, 1),
        (256, 1, 2),
        (257, 1, 1),
        (2, 3, 2),
    ] {
        let bytes =
            std::panic::catch_unwind(|| Layers::new(n, [w, h]).pixels.len()).unwrap_or_default();
        row("layerbytes", &[n, w, h, bytes as u32]);
    }
    for filter in [Filter::Nearest, Filter::Linear] {
        let mut arrays = Arrays::default();
        let mut l = Layers::new(2, [3, 2]);
        for (i, v) in l.pixels.iter_mut().enumerate() {
            *v = (i + of(filter)) as u8;
        }
        arrays.ask(filter, l);
        for (layer, rect) in [
            (0, [0, 0, 3, 2]),
            (1, [1, 1, 1, 1]),
            (2, [0, 0, 1, 1]),
            (0, [1, 2, 1, 1]),
            (0, [2, 1, 2, 1]),
            (1, [0, 0, 0, 1]),
            (1, [0, 0, 1, 0]),
            (0, [u32::MAX, 0, 1, 1]),
        ] {
            for flip in 0..4 {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    arrays
                        .place(
                            Region::Layer {
                                filter,
                                layer,
                                rect,
                            },
                            [flip & 1 != 0, flip & 2 != 0],
                            &mut Vec2::new(0., 0.),
                        )
                        .unwrap()
                }));
                let mut words = vec![layer, of(filter) as u32, flip, result.is_err() as u32];
                words.extend(rect);
                if let Ok((uv, at, kind)) = result {
                    words.extend(uv.map(f32::to_bits));
                    words.extend([
                        u32::from_le_bytes(at),
                        kind,
                        u32::from_le_bytes(arrays.sample(kind, at)),
                        u32::from_le_bytes(arrays.sample(1, at)),
                    ]);
                }
                row("layer", &words);
            }
        }
    }
}
