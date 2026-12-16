use exact_gpu_painter::*;
#[path = "adapter/document.rs"]
mod document;
use painter_math_reference as math;
use std::time::Instant;

fn next(s: &mut u32) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    *s
}

// Serialize old wire layouts independently of both encoders.
fn legacy(doc: &ExglDoc, version: u16) -> Vec<u8> {
    let mut v = EXGL_MAGIC.to_vec();
    v.extend(version.to_le_bytes());
    v.extend(doc.flags.to_le_bytes());
    v.extend((doc.lines.len() as u32).to_le_bytes());
    if version == 2 {
        v.extend((doc.source_text.len() as u32).to_le_bytes());
        v.extend(doc.source_text.bytes());
    }
    for line in &doc.lines {
        for f in [
            line.origin_x,
            line.origin_y,
            line.baseline,
            line.used,
            line.height,
        ] {
            v.extend(f.to_le_bytes())
        }
        v.extend((line.runs.len() as u32).to_le_bytes());
        for r in &line.runs {
            v.extend(r.face_index.to_le_bytes());
            v.extend(r.size_bits.to_le_bytes());
            v.extend((r.glyphs.len() as u32).to_le_bytes());
            for g in &r.glyphs {
                v.extend(g.gid.to_le_bytes());
                v.extend(g.x.to_le_bytes());
                v.extend(g.y.to_le_bytes());
                if version == 2 {
                    v.extend(g.advance.to_le_bytes());
                    v.extend(g.source_start.to_le_bytes());
                    v.extend(g.source_end.to_le_bytes());
                }
            }
        }
    }
    v
}

fn grammar(seed: &mut u32) {
    let mut accepted = 0;
    let mut rejected = 0;
    let mut encoded = 0;
    let mut versions = [0; 3];
    for i in 0..1_200_000 {
        let n = next(seed);
        let version = (i % 3 + 1) as u16;
        let text = [
            "",
            "a",
            "\0\n\r",
            "ß✨",
            "😀\n",
            "a\u{301}",
            "\u{10ffff}",
            "\u{80}",
        ][n as usize % 8];
        let mut doc = ExglDoc {
            version,
            flags: n as u16,
            rtl: n & 0x8000 != 0,
            source_text: text.to_string(),
            lines: vec![],
        };
        for j in 0..((n >> 5) % 3) {
            let mut line = ExglLine {
                origin_x: (n as i32) as f32,
                origin_y: -0.,
                baseline: j as f32,
                used: 1.,
                height: 12.,
                runs: vec![],
            };
            for k in 0..((n >> 9) % 3) {
                let mut run = ExglRun {
                    face_index: next(seed),
                    size_bits: (8. + k as f32).to_bits(),
                    color_rgba: next(seed),
                    decorations: i as u8,
                    glyphs: vec![],
                };
                for _ in 0..((n >> 13) % 4) {
                    let x = next(seed);
                    run.glyphs.push(ExglGlyph {
                        gid: x as u16,
                        x: f32::from_bits(x & 0xfeffffff),
                        y: -0.,
                        advance: 1.5,
                        source_start: 0,
                        source_end: text.len() as u32,
                    });
                }
                line.runs.push(run);
            }
            doc.lines.push(line);
        }
        let v3 = encode_exgl_v3(&doc);
        let words = document::words(&doc);
        let mut buf = vec![0; v3.len()];
        let length = gp_exgl::gp_encode_exgl_v3(&words, &mut buf).unwrap();
        assert!(
            length == v3.len() as i64 && buf == v3,
            "EXGL encode case {i}: {words:x?}"
        );
        encoded += 1;
        let mut bytes = if version == 3 {
            v3
        } else {
            legacy(&doc, version)
        };
        let m = next(seed) as usize;
        let pos = m % bytes.len();
        match i % 13 {
            0 => bytes.truncate(pos),
            1 => bytes[pos] ^= 1 << (n % 8),
            2 => bytes.push(n as u8),
            3 => bytes[4] = (i / 13) as u8,
            4 => bytes[8..12].fill(255),
            5 if version != 1 => bytes[12..16].fill(255),
            6 if version != 1 && !text.is_empty() => bytes[16] = (i / 13) as u8,
            7 if version != 1 => {
                let bad: &[u8] = [
                    &b"\xc0\x80"[..],
                    &b"\xed\xa0\x80"[..],
                    &b"\xf4\x90\x80\x80"[..],
                    &b"\xe2"[..],
                ][m % 4];
                bytes[12..16].copy_from_slice(&(bad.len() as u32).to_le_bytes());
                bytes.splice(16..16 + text.len(), bad.iter().copied());
            }
            8 if pos + 4 <= bytes.len() => {
                bytes[pos..pos + 4].copy_from_slice(&f32::INFINITY.to_le_bytes())
            }
            9 => bytes[0] ^= 255,
            _ => {}
        }
        let mut dst = vec![0; bytes.len() + 5];
        let status = gp_exgl::gp_decode_exgl(&bytes, &mut dst)
            .unwrap_or_else(|err| panic!("{err:?} input {bytes:x?}"));
        let ok = match decode_exgl(&bytes) {
            Ok(d) => {
                accepted += 1;
                versions[d.version as usize - 1] += 1;
                let result = document::words(&d);
                status == result.len() as i64 && result == dst[..result.len()]
            }
            Err(msg) => {
                rejected += 1;
                let mut buffer = [0; 64];
                let size = gp_exgl::gp_exgl_error((-status) as u32, &mut buffer).unwrap();
                status < 0 && buffer.get(..size as usize) == Some(msg.as_bytes())
            }
        };
        assert!(ok, "EXGL decode case {i} status {status}, input {bytes:x?}");
    }
    assert!(versions.iter().all(|n| *n > 0) && rejected > 0);
    println!(
        "exgl {encoded} {accepted} {rejected} {} {} {}",
        versions[0], versions[1], versions[2]
    );
}

fn math_cases(seed: &mut u32) {
    let mut counts = [0u32; 4];
    let mut diffs = [0u32; 4];
    let mut worst = [0u64; 4];
    let mut compare = |i: usize, actual: u64, reference: u64, platform: u64, arg: u64| {
        let sign = if i == 3 { 1u64 << 63 } else { 1u64 << 31 };
        let nan = |v: u64| {
            if i == 3 {
                f64::from_bits(v).is_nan()
            } else {
                f32::from_bits(v as u32).is_nan()
            }
        };
        let same = |v| v == reference || (nan(v) && nan(reference));
        assert!(
            same(actual),
            "math {i} input {arg:x}: actual {actual:x}, reference {reference:x}"
        );
        counts[i] += 1;
        if !same(platform) {
            let rank = |v: u64| {
                if v & sign == 0 {
                    v | sign
                } else {
                    (!v) & (sign - 1)
                }
            };
            diffs[i] += 1;
            worst[i] = worst[i].max(rank(reference).abs_diff(rank(platform)));
        }
    };
    for _ in 0..200_000 {
        let (x, y) = (next(seed), next(seed));
        let (a, b) = (f32::from_bits(x), f32::from_bits(y));
        let (s, c) = math::sincosf(a);
        let (u, v) = a.sin_cos();
        for (i, r, h) in [(0, s, u), (1, c, v)] {
            compare(
                i,
                gp_k::base_sincosf(x, i == 1).unwrap() as u64,
                r.to_bits() as u64,
                h.to_bits() as u64,
                x.into(),
            );
        }
        compare(
            2,
            gp_k::base_hypotf(x, y).unwrap().into(),
            math::hypotf(a, b).to_bits().into(),
            a.hypot(b).to_bits().into(),
            (u64::from(x) << 32) | u64::from(y),
        );
        let z = -(x as f64) / 5_500_000.;
        compare(
            3,
            gp_k::base_exp(z.to_bits()).unwrap(),
            math::exp(z).to_bits(),
            z.exp().to_bits(),
            z.to_bits(),
        );
    }
    for (i, name) in ["sin", "cos", "hypot", "exp"].iter().enumerate() {
        println!("math {name} {} {} {}", counts[i], diffs[i], worst[i]);
    }
}

fn growth() {
    for n in [2000, 8000, 20000] {
        let mut p = Path::new();
        p.move_to(0., 1000.);
        for i in 1..=n {
            p.line_to((i % 2) as f32 * 99., (n - i) as f32 * 1000. / n as f32);
        }
        let t = Transform::identity();
        let mut src = vec![];
        for c in p.flatten(t) {
            src.extend([c.points.len() as u32, c.closed as u32]);
            src.extend(c.points.into_iter().flatten().map(f32::to_bits));
        }
        let start = Instant::now();
        let result = rasterize(&p, FillRule::NonZero, t, 100, 1000);
        let rust = start.elapsed().as_micros();
        let mut expected = vec![0; 10];
        for s in result.spans {
            expected.extend([s.x, s.y, s.width, s.bytes.len() as u32]);
            expected.extend(s.bytes.into_iter().map(u32::from));
        }
        let mut dst = vec![0; expected.len()];
        let start = Instant::now();
        let size = gp_k::gp_raster(&src, 0, 100, 1000, false, &mut dst).unwrap();
        let k = start.elapsed().as_micros();
        assert_eq!(size, expected.len() as u64);
        assert!(dst == expected, "descending edges {n}");
        println!("growth {n} {rust} {k} {size}");
    }
}

fn zero_bounds() {
    let arm = cfg!(target_arch = "aarch64");
    let mut matched = 0;
    for a in [0f32, -0.] {
        for b in [0f32, -0.] {
            let (a, b) = std::hint::black_box((a, b));
            for (low, expected) in [(true, a.min(b)), (false, a.max(b))] {
                assert_eq!(
                    gp_k::gp_target_bound(a, b, low, arm).unwrap(),
                    expected.to_bits()
                );
                matched += 1;
            }
        }
    }
    println!("zero_bounds {matched}");
}

// Also compare the public f32 output to the untouched crate using the
// host exp. Internal f64 differences must not leak into these results.
fn gaussian() {
    let mut seed = 0x34d4_2519;
    let mut matched = 0;
    for i in 0..200_000 {
        let bits = next(&mut seed);
        let sigma = match i {
            0 => f32::NAN,
            1 => f32::INFINITY,
            2 => f32::NEG_INFINITY,
            3 => -0.,
            4 => 0.,
            _ if i % 2 == 0 => (bits as f32) / 268435456.,
            _ => f32::from_bits(bits),
        };
        let (radius, weights) = gaussian_weights(sigma);
        let mut got = [0; 36];
        let r = gp_k::gp_gaussian_weights(sigma, &mut got).unwrap();
        assert_eq!(radius, r, "radius for {:08x}", sigma.to_bits());
        assert_eq!(weights.map(f32::to_bits), got, "weights for {:08x}", sigma.to_bits());
        matched += 1;
    }
    println!("gaussian {matched}");
}

fn main() {
    zero_bounds();
    gaussian();
    let mut seed = 0x9ca8_ba13;
    math_cases(&mut seed);
    growth();
    grammar(&mut seed);
}
