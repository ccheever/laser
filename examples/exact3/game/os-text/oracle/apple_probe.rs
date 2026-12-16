// The only changes to the stock backend are the imported link names.
// Both implementations share the actual Exact3 painter types.
#![allow(dead_code)]
mod apple_host;
include!("emulator/lib.rs");
mod stock_apple;
use std::cell::RefCell;

#[derive(Default, Debug)]
struct Case {
    trace: Vec<u64>,
    fail: u32,
    runs: isize,
    n: isize,
    indices: [isize; 4],
    primary: Vec<u8>,
    traits: u32,
    gid: u16,
    f: [f64; 13],
}
impl Case {
    fn name(&self, p: usize) -> &[u8] {
        if p == 22 {
            b"AppleColorEmOJi"
        } else {
            &self.primary
        }
    }
    fn standard() -> Self {
        Self {
            runs: 2,
            n: 3,
            indices: [0, 1, 2, 3],
            primary: b"UI".to_vec(),
            f: [20., 2., 1., 208., 24., 1., 2., 3., 4., -0.25, 0.5, 2., 4.],
            gid: 55,
            ..Default::default()
        }
    }
}
thread_local! {static HOST:RefCell<Case>=RefCell::new(Case::standard());}
fn with<T>(f: impl FnOnce(&mut Case) -> T) -> T {
    HOST.with(|c| f(&mut c.borrow_mut()))
}
fn take() -> Vec<u64> {
    with(|c| std::mem::take(&mut c.trace))
}
fn bits(x: f32) -> u32 {
    if x.is_nan() {
        f32::NAN.to_bits()
    } else {
        x.to_bits()
    }
}
fn equal(a: &ExglLine, b: &ExglLine) {
    let metrics = |v: &ExglLine| [v.origin_x, v.origin_y, v.baseline, v.height, v.used].map(bits);
    assert_eq!(metrics(a), metrics(b));
    assert_eq!(a.runs.len(), b.runs.len());
    for (x, y) in a.runs.iter().zip(&b.runs) {
        let run = |r: &exact_gpu_painter::ExglRun| {
            (
                r.face_index,
                r.size_bits,
                r.color_rgba,
                r.decorations,
                r.glyphs.len(),
            )
        };
        assert_eq!(run(x), run(y));
        for (u, v) in x.glyphs.iter().zip(&y.glyphs) {
            let g = |z: &exact_gpu_painter::ExglGlyph| {
                (
                    z.gid,
                    bits(z.x),
                    bits(z.y),
                    bits(z.advance),
                    z.source_start,
                    z.source_end,
                )
            };
            assert_eq!(g(u), g(v));
        }
    }
}
fn pixels(a: Option<GlyphBitmap>, b: Option<GlyphBitmap>) {
    let bytes = |x: GlyphBitmap| {
        (
            x.width,
            x.height,
            x.bearing_x,
            x.bearing_y,
            x.format,
            x.pixels,
        )
    };
    assert_eq!(a.map(bytes), b.map(bytes));
}
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn metric(&mut self, axis: usize) -> f64 {
        let r = self.next();
        match r % 64 {
            0 => -0.,
            1 => 0.,
            2 => f64::INFINITY,
            3 => f64::NEG_INFINITY,
            4 => f64::NAN,
            5 => f64::from_bits(1),
            6 => f32::from_bits(1) as f64,
            7 => f32::MAX as f64,
            8 => f32::MIN as f64,
            9 => f64::from_bits(r),
            10 => f32::from_bits(r as u32) as f64,
            11 => 0.05f32 as f64,
            12 => -1.,
            13 => 255.,
            14 => 254.,
            15 => 1.,
            16 => 16.,
            17 => 24.,
            18 => 32768.,
            19 => -32768.,
            _ => ((r >> 16) % 64) as f64 / 8. - if axis < 11 { 3. } else { 0. },
        }
    }
}

include!("apple_answer.rs");
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--answer") {
        return apple_answer();
    }
    if std::env::args().nth(1).as_deref() == Some("--vectors") {
        return vectors();
    }
    let mut random = Random(0x6774_6170_706c_6501);
    let mut index = 0;
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        if std::thread::current().name() == Some("main") {
            if let Some(s) = p.payload_as_str() {
                if s.contains("overflow") {
                    return;
                }
            }
        }
        default_hook(p)
    }));
    let mut shapes = 0u32;
    let mut rasters = 0u32;
    let mut lookups = 0u32;
    // Keep sessions across insertions, duplicate names, capacity, failed
    // retains and a return to the first face after a full table.
    for batch in 0..=1000 {
        with(|c| *c = Case::standard());
        let mut a = stock_apple::AppleCoreText::new();
        let init = take();
        let mut b = apple_ffi::AppleCoreText::new();
        assert_eq!(init, take());
        for j in 0..1000 {
            let seed = random.0;
            let mut size = 24f32;
            let mut raster = 16f32;
            let mut text = String::new();
            if batch == 0 {
                text.push_str("a🔥É\0漢");
                with(|c| {
                    c.fail = if j < 42 { j } else { 0 };
                    c.primary = match j {
                        43 => vec![0xff, 0xe0, 0x80],
                        44 => vec![0xe1, 0x81],
                        45 => b"eMoJi".to_vec(),
                        46 => vec![],
                        47 => b"UI\0trailing".to_vec(),
                        48 => b"UI".to_vec(),
                        _ => format!("UI-{j}").into_bytes(),
                    };
                });
            } else {
                for _ in 0..random.next() % 11 {
                    let cp = match random.next() % 8 {
                        0 => 0,
                        1 => 65535,
                        2 => 65536,
                        3 => 0x10ffff,
                        4 => 0x1f525,
                        5 => 0x200d,
                        _ => (random.next() % 0x110000) as u32,
                    };
                    text.push(char::from_u32(cp).unwrap_or('a'));
                }
                size = random.metric(0) as f32;
                raster = random.metric(1) as f32;
                with(|c| {
                    c.fail = (random.next() % 96) as u32;
                    if c.fail <= 2 {
                        c.fail = 0
                    }
                    c.n = match random.next() % 12 {
                        0 => 0,
                        1 => -1,
                        _ => (random.next() % 4) as isize + 1,
                    };
                    c.runs = match random.next() % 12 {
                        0 => 0,
                        1 => -1,
                        2 => 2,
                        _ => 1,
                    };
                    c.gid = random.next() as u16;
                    c.traits = random.next() as u32;
                    for k in 0..13 {
                        c.f[k] = random.metric(k)
                    }
                    // Keep the common draw path cheap while exercising both
                    // i32 overflows and the finite f64 boundary in isolation.
                    for k in 9..13 {
                        if c.f[k].is_finite() && c.f[k].abs() > 1e8 && j % 20 != 0 {
                            c.f[k] = 2.
                        }
                    }
                    c.primary.clear();
                    for _ in 0..random.next() % 11 {
                        c.primary.push(random.next() as u8)
                    }
                    for i in &mut c.indices {
                        *i = match random.next() % 10 {
                            0 => isize::MIN,
                            1 => isize::MAX,
                            2 => 0x1_0000_0000i64 as isize,
                            _ => (random.next() % 25) as isize - 2,
                        }
                    }
                });
            }
            let color = random.next() as u32;
            let deco = random.next() as u8;
            let bold = index % 2 == 0;
            let check = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let x = a.shape_line(&text, size, bold, color, deco);
                let trace = take();
                let y = b.shape_line(&text, size, bold, color, deco);
                assert_eq!(trace, take());
                equal(&x, &y);
                shapes += 1;
                assert_eq!(a.face_count(), b.face_count());
                let slot = match index % 10 {
                    0 => u32::MAX,
                    1 => a.face_count() as u32,
                    2 => 0,
                    _ => x.runs.first().map_or(0, |r| r.face_index),
                };
                assert_eq!(a.face_name(slot), b.face_name(slot));
                lookups += 1;
                let gid = random.next() as u16;
                let left = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    a.rasterize(slot, gid, raster.to_bits())
                }));
                let trace = take();
                let right = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    b.rasterize(slot, gid, raster.to_bits())
                }));
                assert_eq!(trace, take());
                match (left, right) {
                    (Ok(m), Ok(n)) => pixels(m, n),
                    (Err(_), Err(e)) => {
                        assert_eq!(e.downcast_ref::<&str>(), Some(&"glyph bounds overflow"))
                    }
                    _ => panic!("only one rasterizer panicked"),
                }
                rasters += 1;
            }));
            if let Err(e) = check {
                eprintln!("Apple input {index} seed {seed:x} {text:?} {size:?} {raster:?}");
                with(|c| eprintln!("{c:?}"));
                std::panic::resume_unwind(e)
            }
            index += 1;
        }
        for i in 0..=a.face_count() as u32 {
            assert_eq!(a.face_name(i), b.face_name(i))
        }
        drop(a);
        let released = take();
        drop(b);
        assert_eq!(released, take());
    }
    println!("{{\"apple_shape\":{shapes},\"apple_raster\":{rasters},\"apple_face\":{lookups}}}");
}

// Generate a compact independent stock recording for the three K test arms.
fn vectors() {
    let mut a = stock_apple::AppleCoreText::new();
    with(|c| {
        c.f[3] = -0.;
        c.f[6] = 0.;
        c.f[7] = -0.;
        c.indices = [0, 2, 1, 3];
        c.n = 4;
    });
    let line = a.shape_line("a🔥É", 24., true, 0x12345678, 3);
    let mut words = vec![bits(line.baseline), bits(line.used), bits(line.height)];
    let mut n = 1;
    for run in line.runs {
        n += 1;
        words.extend([
            run.face_index,
            run.size_bits,
            run.color_rgba,
            run.decorations.into(),
        ]);
        for g in &run.glyphs {
            words.extend([
                bits(g.x),
                bits(g.y),
                bits(g.advance),
                g.source_start,
                g.source_end,
            ]);
        }
        let m = a
            .rasterize(run.face_index, run.glyphs[0].gid, run.size_bits)
            .unwrap();
        words.extend([
            m.width,
            m.height,
            m.bearing_x as i32 as u32,
            m.bearing_y as i32 as u32,
            m.pixels.len() as u32,
        ]);
        n += 1;
    }
    let raw = words
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .map(|x| format!("{x:02x}"))
        .collect::<String>();
    println!("got_apple {n} {raw}");
}
