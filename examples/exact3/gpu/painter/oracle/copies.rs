pub fn copy_cases() {
    use std::sync::Arc;
    struct Sample;
    impl std::fmt::Debug for Sample {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("sample")
        }
    }
    impl crate::Shade for Sample {
        fn sample(&self, _: u32, _: u32) -> [f32; 4] {
            [0.5; 4]
        }
    }
    fn span(x: u32, y: u32, width: u32, mask: bool) -> RowSpan {
        RowSpan {
            x,
            y,
            width,
            bytes: if mask {
                vec![127; width as usize]
            } else {
                vec![]
            },
        }
    }
    fn words(v: &[RowSpan]) -> Vec<u32> {
        v.iter()
            .flat_map(|s| [s.x, s.y, s.width, s.bytes.len() as u32])
            .collect()
    }
    fn hex(v: &[u32]) -> String {
        if v.is_empty() {
            return "-".into();
        }
        v.iter()
            .flat_map(|w| w.to_le_bytes())
            .map(|x| format!("{x:02x}"))
            .collect()
    }
    for i in 0..30u32 {
        let fractional = i % 4 == 0;
        let op = if fractional {
            CompositeOp::SourceOut
        } else {
            CompositeOp::Overlay
        };
        let shaded = i % 3 == 0;
        let shape = match i {
            0 | 1 | 2 => vec![
                span(245, 2, 22, true),
                span(400, 20, 20, false),
                span(1, 3, 7, false),
                span(243, 3, 8, true),
            ],
            3 => (0..120).map(|j| span(0, j, 256, j % 2 == 0)).collect(),
            5 => vec![
                span(0, 0, 3, false),
                span(259, 0, 3, false),
                span(515, 0, 4, true),
            ],
            6 => vec![span(0, 0, 8, false), span(256, 0, 8, false)],
            7 => vec![],
            9 | 10 | 11 | 29 => vec![span(0, 0, 1, false)],
            12 => (0..240).map(|_| span(0, 0, 64, true)).collect(),
            _ => (0..20)
                .map(|j| {
                    span(
                        (i * 73 + j * 59) % 790,
                        (j * 17 + i * 31) % 350,
                        1 + (i * 4 + j * 19) % 370,
                        j % 2 == 0,
                    )
                })
                .collect(),
        };
        let extent = if fractional {
            vec![
                span(0, 0, 514, true),
                span(0, 21, 379, true),
                span(300, 94, 83, false),
            ]
        } else {
            vec![]
        };
        let ink = if shaded {
            Ink::Shaded(Arc::new(Sample))
        } else {
            Ink::Solid([1.; 4])
        };
        let mut plan = Copies::default();
        if i == 29 {plan.spent.copies=4095;}
        if i == 9 {
            plan.spent.copies = 4096;
        }
        if i == 10 {
            plan.spent.breaks = 256;
        }
        if i == 11 {
            plan.spent.pixels = 4194304;
        }
        let initial = [
            plan.spent.copies,
            plan.spent.breaks,
            plan.spent.pixels as u32,
        ];
        let mut out = VecDeque::new();
        let scissor = Rect {
            x: 0,
            y: 0,
            width: 2048,
            height: 2048,
        };
        let src = words(&shape);
        let erase = words(&extent);
        let result = batches(
            op,
            shape,
            fractional.then_some(extent),
            ink,
            scissor,
            &mut plan,
            &mut out,
        );
        let code = match result {
            Ok(()) => 0,
            Err(s) if s.contains("fractional clip") => 5,
            Err(_) => 4,
        };
        let mut expected = vec![
            code,
            plan.spent.copies,
            plan.spent.breaks,
            plan.spent.pixels as u32,
            out.len() as u32,
        ];
        for batch in out {
            let (a, b) = batch.group.unwrap_or_default();
            let spans = batch.spans.as_slice();
            expected.extend([
                batch.pipeline,
                spans.len() as u32,
                batch.copies.len() as u32,
                a,
                b,
            ]);
            expected.extend(words(spans));
            for r in batch.copies {
                expected.extend([r.x, r.y, r.width, r.height]);
            }
        }
        println!(
            "{} {fractional} {shaded} {} {} {} {}",
            op as u32,
            hex(&initial),
            hex(&src),
            hex(&erase),
            hex(&expected)
        );
    }
}
