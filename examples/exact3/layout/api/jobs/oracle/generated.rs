// The generator is independent of the patched workspace. Both libraries
// receive the same bytes, offsets, font bits and glyphs.
use exact_layout::*;
use jobs_k::ffi as k;

struct Stream(u64);
impl Stream {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as u32
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[self.next() as usize % xs.len()]
    }
    fn number(&mut self) -> f32 {
        let bits = self.next();
        f32::from_bits(self.pick(&[
            0, 0x80000000, 1, 0x80000001, 0x7fc00001, 0x7f800001, 0x7f800000, 0xff800000,
            0x7f7fffff, 0x41800000, bits,
        ]))
    }
}
fn main() {
    let seed = 0x9e3779b97f4a7c15_u64;
    let mut rng = Stream(seed);
    let mut font_cases = 0usize;
    let mut fonts = Stream(0x63d0_5618_73be_401c);
    let mut counts = [0u64; 9];
    let mut text = String::new();
    let mut words = Vec::new();
    for n in [65535, 65536, 65537] {
        let first = vec![b'x'; n];
        let mut second = first.clone();
        for equal in [true, false] {
            if !equal { second[n-1] = b'y'; }
            assert_ne!(first.as_ptr(), second.as_ptr());
            let got = k::la_jobs_cache(true, false, &first, &second).unwrap();
            assert_eq!(got, if n <= 65536 && first == second { 2 } else { 0 },
                       "standing n={n} equal={equal}");
            counts[3] += 1;
        }
    }
    for case in 0..1_000_000usize {
        text.clear();
        for _ in 0..rng.next() % 13 {
            text.push(rng.pick(&[
                'a', ' ', '\0', '\n', '\r', '\t', '\u{7f}', 'é', '中', '🪐', '\u{301}', '\u{200d}',
                'א',
            ]));
        }
        if case % 16384 == 0 {
            text = "x".repeat(rng.pick(&[65535, 65536, 65537, 131073]));
        }
        compare_fonts(&text, &mut fonts);
        font_cases += 1;
        let n = text.len();
        let mut bytes = text.as_bytes().to_vec();
        match case % 6 {
            0 => bytes.push((case / 6) as u8),
            1 => bytes.extend_from_slice(rng.pick(&[
                &[0xc0, 0x80][..],
                &[0xf4, 0x90, 0x80, 0x80],
                &[0xed, 0xa0, 0x80],
                &[0xe2, 0x82],
                &[0x80],
            ])),
            2 if n != 0 => bytes[rng.next() as usize % n] = rng.next() as u8,
            _ => {}
        }
        let valid = std::str::from_utf8(&bytes);
        let end = valid.as_ref().map_or_else(|e| e.valid_up_to(), |s| s.len());
        let status = k::base_validate(&bytes).unwrap();
        assert_eq!(
            (status as u32 as usize, status == bytes.len() as u64),
            (end, valid.is_ok()),
            "seed={seed} case={case} bytes={bytes:?}"
        );
        counts[0] += 1;
        counts[1] += u64::from(valid.is_err());
        if case % 4 == 0 {
            bytes.clear();
            bytes.extend_from_slice(text.as_bytes());
        }
        let start = rng.pick(&[0, n, n / 2, n.saturating_sub(1), n.min(65536)]);
        let stop = (start + 65536).min(n);
        assert_eq!(
            k::la_jobs_window(start as u64, n as u64).unwrap(),
            stop as u64,
            "case={case} n={n} start={start}"
        );
        let same = n == bytes.len() && text.as_bytes()[start..stop] == bytes[start..stop];
        let expected = if !same {
            0
        } else if stop == n {
            1
        } else {
            stop as u64
        };
        let got = k::la_jobs_compare(
            &text.as_bytes()[start..stop],
            bytes.get(start..stop).unwrap_or_default(),
            start as u64,
            n as u64,
            bytes.len() as u64,
        )
        .unwrap();
        assert_eq!(
            got, expected,
            "seed={seed} case={case} text={text:?} other={bytes:?} start={start}"
        );
        counts[2] += 1;
        let standing = case % 7 != 0;
        // Long samples are multiples of 16384. Vary identity independently.
        let identity = if n >= 65535 { (case / 16384) % 3 == 0 } else { case % 4 == 0 };
        let expected = if !standing || identity {
            1
        } else if n <= 65536 && text.as_bytes() == bytes {
            2
        } else {
            0
        };
        let got = k::la_jobs_cache(
            standing,
            identity,
            &text.as_bytes()[..n.min(65537)],
            &bytes[..bytes.len().min(65537)],
        )
        .unwrap();
        assert_eq!(
            got, expected,
            "case={case} standing={standing} identity={identity} text={text:?} bytes={bytes:?}"
        );
        counts[3] += 1;
        let mut ends = [0, n, 0, n];
        let pos = rng.next() as usize % (n + 1);
        if case % 3 == 0 {
            ends[(case / 3) % 4] = rng.pick(&[
                pos,
                n + 1,
                n,
                0,
                u32::MAX as usize,
                u32::MAX as usize + 1,
                usize::MAX,
            ]);
        }
        let level = BidiLevel((rng.next() & 255) as u8);
        let size = if case % 5 == 0 { rng.number() } else { 16. };
        let font = FontId(3).at_size(size);
        let req = ShapeRequest {
            paragraph: &text,
            shared: None,
            target: ends[0]..ends[1],
            context: ends[2]..ends[3],
            font,
            features: FeatureSetId(0),
            level,
            script: Script(0),
            lang: Lang(0),
        };
        let mut key = [0u64; 12];
        key[1..5].copy_from_slice(&ends.map(|i| i as u64));
        key[5] = 3;
        key[6] = font.size().to_bits().into();
        key[8] = level.0.into();
        let edges = ends.map(|i| text.as_bytes().get(i).copied().unwrap_or(0));
        assert_eq!(
            k::la_jobs_request_valid(&key, n as u64, &edges).unwrap(),
            req.is_valid(),
            "seed={seed} case={case} {req:?}"
        );
        counts[4] += 1;
        counts[5] += u64::from(req.is_valid());
        let len = if case % 1000 == 0 {
            rng.pick(&[1023, 1024, 1025, 2048, 2049, 3000])
        } else {
            (rng.next() % 6) as usize
        };
        let mut glyphs = vec![
            Glyph {
                id: 0,
                advance: 1.,
                x_offset: 0.,
                y_offset: 0.,
                cluster: 0
            };
            len
        ];
        if len != 0 && case % 3 != 1 {
            let at = rng.pick(&[0, len - 1, (len - 1).min(1023), (len - 1).min(1024)]);
            glyphs[at].cluster = rng.pick(&[pos as u32, 1, 0, u32::MAX, n as u32]);
            match case % 5 {
                0 => glyphs[at].advance = rng.number(),
                1 => glyphs[at].x_offset = rng.number(),
                2 => glyphs[at].y_offset = rng.number(),
                _ => {}
            }
        }
        let run = ShapedRun {
            glyphs: glyphs.into(),
            font: if case % 13 == 0 {
                font.at_size(rng.number())
            } else {
                font
            },
            unsafe_to_break: None,
            unsafe_to_concat: None,
        };
        let mut begin = 0;
        let accept = loop {
            let end = k::la_jobs_glyph_end(begin as u64, len as u64).unwrap() as usize;
            assert_eq!(
                end,
                (begin + 1024).min(len),
                "case={case} begin={begin} len={len}"
            );
            words.clear();
            for g in &run.glyphs[begin..end] {
                words.extend([
                    g.id,
                    g.advance.to_bits(),
                    g.x_offset.to_bits(),
                    g.y_offset.to_bits(),
                    g.cluster,
                ]);
            }
            let prev = if begin == 0 {
                0
            } else {
                run.glyphs[begin - 1].cluster
            };
            let ok = k::la_jobs_validate(
                &key,
                text.as_bytes(),
                n as u64,
                &edges,
                run.font.size().to_bits(),
                &words,
                begin == 0,
                prev,
            )
            .unwrap();
            counts[8] += 1;
            match k::la_jobs_shape_stage(end as u64, len as u64, ok).unwrap() {
                0 => break false,
                1 => begin = end,
                2 => break true,
                _ => unreachable!(),
            }
        };
        assert_eq!(
            accept,
            req.accepts(&run),
            "seed={seed} case={case} {req:?} {run:?}"
        );
        counts[6] += 1;
        counts[7] += u64::from(accept);
    }
    assert_eq!(font_cases, 1_000_000);
    std::fs::write("font_cases.txt", font_cases.to_string()).unwrap();
    println!("{seed} {} 1000000 {}", counts.map(|n| n.to_string()).join(" "),compare_text_frames());
}

// Reconstruct real TextFrame inputs with high node generations, mixed
// signs, fractional widths, invalid replies and saturated dimensions.
// The Rust arm uses the pinned unit implementation and iterator order.
fn compare_text_frames() -> usize {
    let mut rng = Stream(0xdd87a10417e39055);
    let mut advances = Vec::new();
    let mut refused = 0;
    for case in 0..1_000_000 {
        let node = (u64::from(rng.next()) << 32) | u64::from(rng.next());
        let size = u64::from(rng.next());
        let failed = rng.next() % 8 == 0;
        let px = f64::from(rng.next() as i32) / 65536.;
        advances.clear();
        for _ in 0..rng.next() % 9 {
            let a = if rng.next() % 16 == 0 {
                rng.number()
            } else {
                (rng.next() as i32 as f32) / 65536.
            };
            advances.push(a);
        }
        let mut state = [0; 11];
        assert_eq!(k::la_jobs_text_frame(&mut state,node,size,false,0,&[],px).unwrap(),1);
        assert_eq!(k::la_jobs_text_frame(&mut state,node,size,false,0,&[],px).unwrap(),3);
        assert_eq!(&state[1..7], &[node,0,size,size,4,1]);
        let status = if failed { 2 } else { 1 };
        let split = if !failed && case % 2 == 0 { advances.len()/2 } else { 0 };
        if split != 0 {
            assert_eq!(k::la_jobs_text_frame(&mut state,node,size,false,4,&advances[..split],px).unwrap(),1);
            assert_eq!(state[0],2);
        }
        let action = k::la_jobs_text_frame(&mut state,node,size,false,status,&advances[split..],px).unwrap();
        let total = if failed { 0. } else { advances.iter().copied().map(f64::from).sum() };
        let height = LayoutUnit::from_f64(px,Rounding::Trunc).unwrap();
        match LayoutUnit::from_f64(total,Rounding::Ceil) {
            Ok(width) => {
                assert_eq!(action,4,"case={case} total={total:?}");
                assert_eq!(state[7] as i32,width.raw());
                assert_eq!(state[8] as i32,height.raw());
                assert_eq!(state[9],u64::from(failed));
                assert_eq!(state[10],2);
            }
            Err(_) => {
                assert_eq!(action,6,"case={case} total={total:?}");
                assert_eq!(state[0],2);
                refused += 1;
            }
        }
    }
    refused
}

fn compare_fonts(text: &str, rng: &mut Stream) {
    let mut shaper = DeterministicShaper { em: rng.number() };
    let style = FontStyle {
        font: FontId(rng.next()).at_size(rng.number()), size: rng.number(),
        weight: rng.next() as u16, features: FeatureSetId(rng.next()),
    };
    let lang = Lang(rng.next());
    let (index, size) = (style.font.0, style.font.size().to_bits());
    let m = shaper.metrics(style.font);
    let mut row = [0; 7];
    k::la_jobs_font_metrics(shaper.em.to_bits(), index, size, &mut row).unwrap();
    let expected = [m.ascent, m.descent, m.line_gap, m.x_height, m.alphabetic_baseline,
                    m.ideographic_baseline, m.hanging_baseline].map(|v| u64::from(v.to_bits()));
    assert_eq!(row, expected, "em bits {:x}", shaper.em.to_bits());
    let mut response = [0; 5];
    k::la_jobs_font_fallback(text.len() as u64, index, size, style.size.to_bits(),
        style.weight.into(), style.features.0, lang.0, &mut response).unwrap();
    let fallback = shaper.fallback(text, &style, lang);
    let expected = match fallback.as_slice() {
        [] => [0; 5],
        [(span, f)] => [1, span.start as u64, span.end as u64, f.0.into(), f.size().to_bits().into()],
        _ => panic!("unexpected deterministic fallback"),
    };
    assert_eq!(response, expected);
    let c = shaper.capabilities();
    let flags = k::la_jobs_font_capabilities().unwrap();
    assert_eq!([flags&1!=0, flags&2!=0, flags&4!=0],
               [c.range_in_context, c.unsafe_to_break, c.unsafe_to_concat]);
}
