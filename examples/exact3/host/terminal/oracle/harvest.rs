// Run as a Cargo example against the pinned library.
use exact_terminal::raster::sextant_char;
use std::io::Write;

fn main() {
    let mut f = std::fs::File::create(std::env::var_os("TERM_VECTORS").unwrap()).unwrap();
    // Includes every pattern in sextant_table_covers_all_64_patterns.
    for mask in 0..=u8::MAX {
        writeln!(f, "sextant {mask} {}", sextant_char(mask) as u32).unwrap();
    }

    colors(&mut f);
    transition::vectors(&mut f);
    fitting::vectors(&mut f);
    screens::vectors(&mut f);
    fields::vectors(&mut f);
    polling::vectors(&mut f);
    private_rules(&mut f);
    keyboard(&mut f);
    effects(&mut f);
    wraps(&mut f);
    geometry(&mut f);
    surface(&mut f);
    image_reference::vectors(&mut f);
}

use exact_terminal::grid;
#[path = "../src/color.rs"]
mod color;
use color::ColorDepth;
use grid::Rgb;

fn colors(f: &mut std::fs::File) {
    for (term, hint) in [
        ("xterm-256color", "truecolor"),
        ("xterm-256color", ""),
        ("screen", ""),
        ("xterm-kitty", ""),
        ("dumb", "truecolor"),
        ("vt100", ""),
        ("", ""),
        ("", "1"),
        ("", "11"),
        ("unknown-terminal", ""),
        ("unknown", "24bit"),
        ("foo", "24bit"),
        ("256color", "a"),
        ("x-direct", ""),
        ("-direct", ""),
        ("direct", ""),
        ("wezterm", ""),
        ("foot", ""),
        ("foot-extra", ""),
        ("256color-s", ""),
        ("xterma", ""),
        ("xterm-", ""),
        ("rxvt", ""),
        ("tmux", ""),
        ("linux", ""),
        ("ansi", ""),
        ("cygwin", ""),
        ("z", "yes"),
    ] {
        for disabled in [false, true] {
            std::env::set_var("TERM", term);
            std::env::set_var("COLORTERM", hint);
            if disabled { std::env::set_var("NO_COLOR", "1"); } else { std::env::remove_var("NO_COLOR"); }
            let value = exact_terminal::ColorDepth::detect() as u8;
            writeln!(f, "env {disabled} _{term} _{hint} {value}").unwrap();
        }
    }
    let mut seed = 0x12345678_u32;
    let mut values = vec![
        0, 0xffffff, 0xff0000, 0x0a141e, 0xc86400, 0x404040, 0x808080, 0xc0c0c0,
    ];
    for x in [
        7, 8, 12, 13, 47, 48, 49, 64, 65, 95, 114, 115, 116, 154, 155, 156, 194, 195, 196, 234,
        235, 236, 243,
    ] {
        values.extend([x << 16, x << 8, x, x * 0x10101]);
    }
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        values.push(seed & 0xffffff);
    }
    for raw in values {
        let rgb = Rgb((raw >> 16) as u8, (raw >> 8) as u8, raw as u8);
        for depth in [
            ColorDepth::Ansi16,
            ColorDepth::Ansi256,
            ColorDepth::TrueColor,
            ColorDepth::Monochrome,
        ] {
            let reduced = depth
                .reduce(rgb)
                .map_or(0x1000000, |Rgb(r, g, b)| u32::from_be_bytes([0, r, g, b]));
            let mut fg = String::new();
            let mut bg = String::new();
            depth.write(&mut fg, rgb, false);
            depth.write(&mut bg, rgb, true);
            writeln!(f, "color {} {raw} {reduced} _{fg} _{bg}", depth as u8).unwrap();
        }
    }
    for x in 0..=255u8 {
        let mut buf = String::new();
        ColorDepth::TrueColor.write(&mut buf, Rgb(x, x, x), false);
        writeln!(f, "digit {x} {buf}").unwrap();
    }
}

fn geometry(f: &mut std::fs::File) {
    use exact_terminal::{columns, paint::snap_rect, pointer::*, CellRect as Rect, Grid, Painted};
    let rect = |x, y, w, h| Rect { x, y, w, h };
    for (a, w, b, v) in [
        (0, 0, 0, 0),
        (-1, 3, 1, 4),
        (3, 0, 4, 4),
        (2, 2, 4, 2),
        (5, 8, 1, 2),
        (2, -1, -2, 10),
        (1, 2, 1, 2),
        (3, 5, 4, 3),
    ] {
        let r = rect(a, 0, w, 1).intersect(rect(b, 0, v, 1));
        writeln!(f, "axis {a} {w} {b} {v} {} {}", r.x, r.w).unwrap();
    }
    let outer = rect(-1, 0, 4, 4);
    let inner = rect(0, 1, 2, 2);
    for kind in 0..6 {
        let mut p = Painted {
            grid: Grid::new(1, 1),
            hits: vec![],
            fields: vec![],
            scrollers: vec![],
            images: vec![],
            layer: None,
            runs: vec![],
            shown: vec![],
        };
        if kind > 0 {
            p.hits = vec![(1, outer), (2, inner)];
            p.scrollers = vec![(1, outer, 2.), (2, inner, 4.)];
        }
        if kind >= 2 {
            p.runs = vec![(1, inner, "a".into()), (2, rect(1, 2, 1, 1), "b".into())];
        }
        if kind == 3 {
            p.layer = Some(inner);
        }
        if kind>=4 {
            p.layer = Some(if kind==4 {rect(0,0,3,1)} else {rect(0,0,1,3)});
            p.runs.clear();
            p.hits = vec![(100,rect(0,0,5,5))];
            p.scrollers = vec![(200,rect(0,0,5,5),1.)];
        }
        for c in -2..=3 {
            for r in -1..=4 {
                let hit = match hit_test(&p, c, r) {
                    Hit::Run { node, .. } => 0x40000000 | node,
                    Hit::Node(n) => n,
                    Hit::None => 0,
                    Hit::OutsideLayer => 0x80000000,
                };
                let s = scroller_at(&p, c, r).map_or(0, |t| t.0);
                let first = primary_scroller(&p).map_or(0, |t| t.0);
                writeln!(f, "pointer {kind} {c} {r} {hit} {s} {first}").unwrap();
            }
        }
    }
    for val in [
        -16., -8., -4., -3.9999998, 0., 3.9999998, 4., 7.919, 7.92, 8., 12., 15.9, 24., 100.,
    ] {
        for extent in [-8., 0., 4., 8., 16., 48.] {
            let p = snap_rect(val, val, extent, extent);
            writeln!(
                f,
                "snap {} {} {} {} {} {}",
                val.to_bits(),
                extent.to_bits(),
                p.x,
                p.y,
                p.w,
                p.h
            )
            .unwrap();
        }
    }
    for val in [
        -16_f32,
        0.,
        7.919,
        7.92,
        8.,
        15.91,
        15.92,
        24.,
        1e20,
        8. * (1u64 << 63) as f32,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
    ] {
        writeln!(f, "columns {} {}", val.to_bits(), columns(val)).unwrap();
    }
    for url in [
        "https://safe.example/ok",
        "https://evil.example/\x1b]52;c;AAAA\x07",
        "https://evil.example/\x07bell",
        "https://evil.example/\u{009b}2J",
        "https://evil.example/\n",
        "",
        "\x7f",
        "界",
        "a\u{a0}",
    ] {
        writeln!(
            f,
            "url _{} {}",
            hex(url.as_bytes()),
            Grid::new(1, 1).link(url) != 0
        )
        .unwrap();
    }
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn surface(f: &mut std::fs::File) {
    use exact_terminal::{
        CellFrame, PixelFormat, PixelFrame, RasterMode, ScaleFit, SurfaceFrame, SurfaceStore,
    };
    for name in [
        "",
        "rgb",
        "rgb24",
        "rgba",
        "rgba32",
        "RGB",
        "sextant",
        "sextants",
        "halfblock",
        "half-block",
        "blocks",
        "quadrant",
        "quadrants",
        "braille",
        "ascii",
        "shape",
        "shapes",
        "ansi",
        "mosaic",
        "art",
        "artistic",
        "contain",
        "cover",
        "stretch",
        "rgb242",
        "contain ",
        "a",
    ] {
        let format = PixelFormat::parse(name).map_or(0, |p| p as u32 + 1);
        let mode = RasterMode::parse(name).map_or(0, |p| p as u32 + 1);
        let fit = ScaleFit::parse(name).map_or(0, |p| p as u32 + 1);
        writeln!(f, "format _{} {format} {mode} {fit}", hex(name.as_bytes())).unwrap();
    }
    for stride in [3, 4, 12] {
        for (w, h, n) in [
            (0, 1, 0),
            (1, 0, 0),
            (1, 1, stride),
            (1, 1, stride - 1),
            (1, 1, stride + 1),
            (2, 2, stride * 4),
            (u32::MAX, u32::MAX, 0),
            (u32::MAX, 1, 0),
        ] {
            let data = vec![0u8; n].into();
            let error = if stride == 12 {
                CellFrame::new(w as usize, h as usize, data).err()
            } else {
                let fmt = if stride == 3 {
                    PixelFormat::Rgb24
                } else {
                    PixelFormat::Rgba32
                };
                PixelFrame::new(w, h, fmt, RasterMode::Sextant, ScaleFit::Contain, data).err()
            };
            let (status, need) = match &error {
                None => (0, n.min(w as usize * h as usize * stride) as u64),
                Some(e) if e.ends_with("overflow") => (1, 0),
                Some(e) if e.ends_with("> 0") => (2, 0),
                Some(e) => (
                    3,
                    e.split("need at least ")
                        .nth(1)
                        .unwrap()
                        .split_whitespace()
                        .next()
                        .unwrap()
                        .parse()
                        .unwrap(),
                ),
            };
            writeln!(
                f,
                "frame {w} {h} {stride} {n} {status} {need} _{}",
                hex(error.as_deref().unwrap_or("").as_bytes())
            )
            .unwrap();
        }
    }
    let store = SurfaceStore::new();
    store.register("video");
    for (op, node, a, b, token, guard) in [
        (0, 10, 40, 20, 0, false),
        (0, 10, 40, 20, 0, false),
        (3, 0, 1, 0, 65, true),
        (2, 0, 0, 0, 0, false),
        (2, 0, 0, 0, 0, false),
        (0, 22, 40, 20, 0, false),
        (3, 0, 1, 0, 88, true),
        (3, 0, 3, 0, 66, true),
        (3, 0, 0, 0, 49, false),
        (3, 0, 0, 0, 50, false),
        (5, 0, 4, 0, 0, false),
        (5, 0, 1, 0, 0, false),
        (3, 0, 3, 0, 67, true),
        (1, 33, 40, 20, 0, false),
        (1, 33, 12, 6, 0, false),
        (0, 34, 12, 6, 0, false),
        (3, 0, 4, 0, 68, true),
        (0, 34, 0, 6, 0, false),
        (1, 34, 12, 6, 0, false),
        (4, 0, 0, 0, 0, false),
        (4, 0, 0, 0, 0, false),
        (3, 0, 5, 0, 69, true),
        (0, 34, 12, 0, 0, false),
        (0, 34, 12, 6, 0, false),
        (0, 34, 12, 7, 0, false),
        (5, 0, 0, 0, 0, false),
        (3, 0, 7, 0, 70, true),
    ] {
        let mounts = [("video".to_string(), node, a as usize, b as usize)];
        let before = store.generation();
        let mut ack = None;
        let result = match op {
            0 => store.sync_layout(&mounts).len(),
            1 => store.rebind_after_reload(&mounts).len(),
            2 => store.sync_layout(&[]).len(),
            3 => {
                let mut data = [0; 12];
                data[0] = token;
                data[4..8].copy_from_slice(&[255, 128, 64, 1]);
                let frame = SurfaceFrame::Cells(CellFrame::new(1, 1, data.into()).unwrap());
                let got = store.present("video", frame, guard.then_some(a));
                ack = Some(got);
                if before == store.generation() {
                    2
                } else if got.dropped {
                    3
                } else {
                    1
                }
            }
            4 => {
                store.clear("video");
                usize::from(before != store.generation())
            }
            _ => {
                ack = store.mark_presented(a as u32).first().map(|v| v.1);
                usize::from(ack.is_some())
            }
        };
        let g = store.geometry("video");
        let id = store.get_frame("video").map_or(0, |f| match f.as_ref() {
            SurfaceFrame::Cells(c) => c.data[0],
            _ => unreachable!(),
        });
        let (sub, pres, flush) = ack.map_or((0, 0, 0), |v| {
            (v.submitted_gen, v.presented_gen, v.last_flush_ms)
        });
        writeln!(f,"slot {op} {node} {a} {b} {token} {guard} {result} {} {} {} {id} {} {} {sub} {pres} {flush}",g.cols,g.rows,g.mount_gen,store.generation(),ack.is_some()).unwrap();
    }
}

mod image_reference {
    use super::hex;
    use std::io::Write;
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/image_private.inc"
    ));

    pub fn vectors(f: &mut std::fs::File) {
        for (request, mux, term, prog) in [
            ("kitty", "x", "", ""),
            ("iterm", "x", "", ""),
            ("blocks", "", "kitty", ""),
            ("", "x", "kitty", ""),
            ("", "", "xterm-kitty", ""),
            ("", "", "", "ghostty"),
            ("", "", "", "WezTerm"),
            ("", "", "", "iTerm.app"),
            ("", "", "", ""),
            ("x", "", "foo", "x"),
        ] {
            for (k, v) in [
                ("EXACT_TERM_IMAGES", request),
                ("TMUX", mux),
                ("TERM", term),
                ("TERM_PROGRAM", prog),
            ] {
                // Single-threaded oracle. Only the environment sampler reads these.
                unsafe {
                    std::env::set_var(k, v);
                }
            }
            writeln!(
                f,
                "protocol _{} {} _{} _{} {}",
                hex(request.as_bytes()),
                !mux.is_empty(),
                hex(term.as_bytes()),
                hex(prog.as_bytes()),
                Protocol::detect() as u32 + 1
            )
            .unwrap();
        }
        for p in [Protocol::Kitty, Protocol::Iterm, Protocol::Blocks] {
            for n in [0, 1, 2, 3, 4, 3072, 3073] {
                let img = Decoded {
                    width: 1,
                    height: 1,
                    rgba: vec![],
                    png: (0..n).map(|i| i as u8).collect(),
                };
                let mut buf = String::new();
                p.write(&mut buf, &img, 23, 10);
                writeln!(f, "emit {} {n} _{}", p as u32 + 1, hex(buf.as_bytes())).unwrap();
            }
        }
        for (w, h, cols, rows) in [
            (1, 1, 0, 0),
            (1, 1, 4, 5),
            (3, 5, 2, 2),
            (16, 15, 1, 1),
            (7, 11, 4, 3),
            (1, 31, 2, 1),
        ] {
            let img = Decoded {
                width: w,
                height: h,
                rgba: (0..w * h * 4).map(|i| (i * 37 + 13) as u8).collect(),
                png: vec![],
            };
            let mut pixels = vec![];
            for (t, b) in img.half_blocks(cols, rows).into_iter().flatten() {
                for Rgb(r, g, b) in [t, b] {
                    pixels.extend_from_slice(&[b, g, r, 0]);
                }
            }
            writeln!(f, "half {w} {h} {cols} {rows} _{}", hex(&pixels)).unwrap();
        }
        for (_, mut bytes, _) in header_cases() {
            header(f, &bytes);
            if bytes.len() >= 33 {
                bytes.truncate(33);
                header(f, &bytes);
                for i in 0..16 {
                    bytes[i] ^= 1;
                    header(f, &bytes);
                    bytes[i] ^= 1;
                }
            }
        }
        header(f, &forged_png(1, 0));
        for (w, h) in [(2, 2), (1, 1)] {
            let img = Decoded {
                width: w,
                height: h,
                rgba: vec![
                    10, 20, 30, 255, 255, 128, 0, 128, 255, 255, 0, 0, 128, 255, 30, 254,
                ],
                png: vec![],
            };
            for x in [0, 1, 2, 5] {
                for y in [0, 1, 2, 5] {
                    let Rgb(r, g, b) = img.at(x, y);
                    writeln!(
                        f,
                        "pixel _{} {w} {h} {x} {y} {}",
                        hex(&img.rgba),
                        u32::from_be_bytes([0, r, g, b])
                    )
                    .unwrap();
                }
            }
        }
        for seed in 0..24 {
            let limit = seed * 5;
            let cap = seed % 9;
            let prune = seed % 2 == 0;
            let mut images = Images::with_limits(limit, cap);
            let mut rows = Vec::new();
            for i in 0..8 {
                let key = format!("i{i}");
                images.tick = ((i * 3 + seed) % 5) as u64;
                let shown = (i + seed) % 5 == 0;
                let valid = (i + seed) % 3 != 1;
                if shown {
                    images.by_node.insert(i as u32, key.clone());
                }
                images.record(
                    key.clone(),
                    valid.then(|| Decoded {
                        width: 1,
                        height: 1,
                        rgba: vec![0; 4 * (i + 1)],
                        png: vec![],
                    }),
                );
                rows.extend([
                    images.by_path[&key].bytes as u64,
                    images.tick,
                    shown as u64 + 2 * valid as u64,
                ]);
            }
            let charge = images.cached_bytes;
            images.evict(prune);
            let mut mask = 0;
            for i in 0..8 {
                if !images.by_path.contains_key(&format!("i{i}")) {
                    mask |= 1 << i;
                }
            }
            let rows: Vec<u8> = rows.into_iter().map(|x| x as u8).collect();
            writeln!(
                f,
                "evict _{} {charge} {limit} {cap} {prune} {mask}",
                hex(&rows)
            )
            .unwrap();
        }
    }
    fn header(f: &mut std::fs::File, s: &[u8]) {
        let result = admitted_header(s).map_or(0, |(w, h)| (u64::from(w) << 32) | u64::from(h));
        writeln!(f, "header _{} {result}", hex(s)).unwrap();
    }
}

fn keyboard(f: &mut std::fs::File) {
    use exact_terminal::{Decoder, Key, TermInput as Event};
    fn tag(k: &Key) -> u32 {
        match k {
            Key::Named(s) => {
                1 + [
                    "Enter",
                    "Escape",
                    "Tab",
                    "Backspace",
                    "Delete",
                    "ArrowUp",
                    "ArrowDown",
                    "ArrowRight",
                    "ArrowLeft",
                    "Home",
                    "End",
                    "PageUp",
                    "PageDown",
                    "F1",
                    "F2",
                    "F3",
                    "F4",
                ]
                .iter()
                .position(|v| v == s)
                .unwrap() as u32
            }
            Key::BackTab => 18,
            Key::Char(c) => 0x1000000 | *c as u32,
            Key::Ctrl(c) => 0x2000000 | *c as u32,
            Key::Chord(_) => 19,
        }
    }
    for spec in [
        "Enter",
        "Escape",
        "Esc",
        "Tab",
        "Shift+Tab",
        "BackTab",
        "Backspace",
        "Delete",
        "ArrowUp",
        "ArrowDown",
        "ArrowLeft",
        "ArrowRight",
        "Home",
        "End",
        "PageUp",
        "PageDown",
        "Space",
        "A",
        "Z",
        "a",
        " ",
        "界",
        "Ctrl+",
        "Ctrl+z",
        "Ctrl+Y",
        "Control+c",
        "Control+界",
        "Control+abc",
        "F3",
        "Shift+Enter",
        "",
        "\0",
    ] {
        let key = Key::parse(spec);
        writeln!(
            f,
            "key _{} {} _{}",
            hex(spec.as_bytes()),
            tag(&key),
            hex(key.chord().as_bytes())
        )
        .unwrap();
    }
    let mut decoder = Decoder::new();
    for (bytes, expected, flush) in [
        (&b"\x1b[?9u\x1b[9;2:3u\x1b[1;1:3B"[..], false, false),
        (
            b"\x1b[1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1A",
            false,
            false,
        ),
        (
            b"\x1b[1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1A",
            false,
            false,
        ),
        (b"\xe9\x1b", false, false),
        (b"[A", false, false),
        (b"\xc2", false, false),
        (b"\x80", false, false),
        (b"\xcd\x7f\xb5\x1b\xa5\x1ba", false, false),
        (b"\x1b[200~\x1bO\xea\x1b\x1b\r\n\x1b[201~", false, false),
        (b"\x1bP\x9cY\x9cZ\x1bP2?q\x9cY\x18", false, false),
        (b"\x1b[  A\x1b[   A\x1b[<2;2;2 M", false, false),
        (b"\x1b[27u\x1b[1?23Aa", false, false),
        (b"\x1bP 3q\x9cZ\x18X", false, false),
        (b"\x1b[200~\xe9Y\x1b[201~", false, false),
        (b"\xed\x9f\xbf\xed\xa0\x80\xe1\xa0\x80", false, false),
        (b"\xe2\x1b\r\n", false, false),
        (b"\x1b[9;2:1u", false, false),
        (b"\x1b[27;2;9~", false, false),
        (b"\x1b[1;1:2B", false, false),
        (b"iAB\x7f!\r\x1b", false, true),
        (b"\x1b", false, false),
        (b"[A", false, false),
        (b"\x1b\x1b", false, true),
        (b"\x1bOA\x1bOB\x1bOP\x1bOQ\x1bOR\x1bOS\x1bOZ", false, false),
        (b"\x1b[1;2R", false, false),
        (b"\x1b[1;2R", true, false),
        (b"\x1b[1;1R", true, false),
        (b"\x1b[1;1R", false, false),
        (b"\x1b[1;15R", true, false),
        (b"\x1b[1;15R", false, false),
        (b"\x1b[1;16R", true, false),
        (b"\x1b[1;16R", false, false),
        (b"\x1b[1;17R", true, false),
        (b"\x1b[1;17R", false, false),
        (b"\x1b[2;16R", true, false),
        (b"\x1b[2;16R", false, false),
        (b"\x1b[1;16:3R", true, false),
        (b"\x1b[1;16:3R", false, false),
        (b"\x1b[1;16R\x1b[1;16R", true, false),
        (b"\x1b[1;16R\x1b[1;16R", false, false),
        (b"\x1b[65534;3u", true, false),
        (b"\x1b[65534;3u", false, false),
        (b"\x1b[65535;3u", true, false),
        (b"\x1b[65535;3u", false, false),
        (b"\x1b[32;1u", false, false),
        (b"\x1b[32;64u", false, false),
        (b"\x1b[32;65u", false, false),
        (b"\x1b[32;66u", false, false),
        (b"\x1b[32;129u", false, false),
        (b"\x1b[32;193u", false, false),
        (b"\x1b[32;194u", false, false),
        (b"\x1b[55295;5u", false, false),
        (b"\x1b[55296;5u", false, false),
        (b"\x1b[57342;5u", false, false),
        (b"\x1b[57343;5u", false, false),
        (b"\x1b[57344;5u", false, false),
        (b"\x1b[65536;3u", true, false),
        (b"\x1b[65536;3u", false, false),
        (b"\x1b[99999;3u", true, false),
        (b"\x1b[99999;3u", false, false),
        (b"\x1b[64;5u", true, false),
        (b"\x1b[64;5u", false, false),
        (b"\x1b[64;13u", true, false),
        (b"\x1b[64;13u", false, false),
        (b"\x1b[@x\x1b[1?Ay", false, false),
        (b"\xf0\x8f\xbf\xbf", false, false),
        (b"\xf0\x90\x80\x80", false, false),
        (b"\xf1\x80\x80\x80", false, false),
        (b"\xf4\x8f\xbf\xbf", false, false),
        (b"\xf4\x90\xbf\xbf", false, false),
        (b"\x1b[97;9u", true, false),
        (b"\x1b[97;9u", false, false),
        (b"\x1b[97;69u", true, false),
        (b"\x1b[97;69u", false, false),
        (b"\x1b[200~hi\x1b\x1b\x1b\rbye\x1b[201~", false, false),
        (b"\x1b[200~abc\r", false, false),
        (b"\ndef\x1b[201~", false, false),
        (
            b"\x1b[<64;1;2M\x1b[<0;0;1m\x1b[<65;2;4M\x1b[<32;6;3M",
            false,
            false,
        ),
        (
            b"\x1b[<0;10;4M\x1b[H\x1b[F\x1b[Z\x1b[6~\x1b[5~\x1b[3~",
            false,
            false,
        ),
        (b"\x1bO", false, false),
        (b"F\x1b[E\x1b[2~\x01\t\n\x08\x1c\x1a", false, false),
        (b"\xe7\x95", false, false),
        (b"\x8c\x1b\r\x1bx\x1b[1;8A", false, false),
        (b"\xc2\x80a\x9f\xff", false, false),
        (b"\xe2X\xe0\x80\x80\xf4\x90\x80\x80", false, false),
        (b"\xf0\x9f", false, false),
        (b"c\xe2\x1b[A", false, false),
        (b"\x1b]0;caption\x07Z\x1bXdiscard\x18", false, false),
        (b"\x1b[1?A\x1b[3\x01~", false, false),
        (b"\x1b[1 2A\x1b[<0;9;9M", false, false),
        (b"\x1b[200~\xffA\x80\xc2\x9f\x1b[201~", false, false),
        (b"\x1bPq\x07hidden\x9cY", false, false),
        (b"\x1b[9;1:3u\x1b[9;1:2u", false, false),
        (b"\x1b(0\x1b(B\x1b]x\x1b\\", false, false),
    ] {
        decoder.set_expect_cursor_pos(expected);
        let mut events = decoder.feed(bytes);
        if flush {
            events.extend(decoder.flush_escape());
        }
        let mut enc = Vec::new();
        for e in events {
            match e {
                Event::Key(k) => {
                    enc.extend(tag(&k).to_le_bytes());
                    if let Key::Chord(c) = k {
                        enc.push(c.len().try_into().unwrap());
                        enc.extend(c.as_bytes());
                    }
                }
                Event::Paste(s) => {
                    enc.extend(30u32.to_le_bytes());
                    enc.push(s.len().try_into().unwrap());
                    enc.extend(s.as_bytes());
                }
                Event::Mouse(m) => {
                    enc.extend((32 + m.kind as u32).to_le_bytes());
                    enc.extend([m.col as u8, m.row as u8]);
                }
                Event::CursorPos { row, col } => {
                    enc.extend(31u32.to_le_bytes());
                    enc.extend([row as u8, col as u8]);
                }
            }
        }
        writeln!(
            f,
            "decode _{} {expected} {flush} _{} {} {}",
            hex(bytes),
            hex(&enc),
            decoder.has_pending_escape(),
            decoder.is_in_interaction()
        )
        .unwrap();
    }
}

include!("osc.inc");

fn effects(f: &mut std::fs::File) {
    use exact_engine_api::Reply;
    use exact_terminal::{render_overlay_grid, CallHandler, FixtureHttp, HttpHandler, OverlayTone};
    for tone in [
        OverlayTone::Info,
        OverlayTone::Warn,
        OverlayTone::Error,
        OverlayTone::Success,
    ] {
        for (cols, n, limit, head) in [
            (0, 2, 3, "h"),
            (1, 2, 0, "h"),
            (1, 0, 2, ""),
            (10, 0, 2, "ok"),
            (12, 1, 3, "ERR"),
            (2, 2, 2, "h"),
            (3, 2, 3, "h"),
            (4, 3, 1, "h"),
        ] {
            let grid = render_overlay_grid(cols, tone, head, &vec![String::from("d"); n], limit);
            let (rows, bg, fg) = grid.map_or((0, 0, 0), |g| {
                let st = g.cell(0, 0).style;
                let rgb = |Rgb(r, g, b)| u32::from_be_bytes([0, r, g, b]);
                (g.rows, rgb(st.bg.unwrap()), rgb(st.fg.unwrap()))
            });
            writeln!(
                f,
                "overlay {cols} {} {n} {limit} {} {rows} {bg} {fg}",
                tone as u32,
                !head.is_empty()
            )
            .unwrap();
        }
    }
    for s in [
        &b""[..],
        b"xyz",
        b"X\x1b]11;rgb:0/0/0\x07Q",
        b"\x1b]11;rgb:ff/ff/ff\x1b\\",
        b"\x1b]11;rgb:0/0/0",
        b"\x1b]11;rgb:0//0\x07",
        b"\x1b]11;rgb:a/b/c/d\x07",
        b"\x1b]11;rgb:f/f\x07",
        b"\x1b]11;rgb:z/0/0\x07",
        b"\x1b]11;rgb:ffff/00/1234\x07",
        b"\x1b]11;rgb:fffffffff/00/00\x07",
        b"\x1b]11;rgb:+f/00/00\x07",
        b"\x1b]11;rgb:ff/ff/ff\x07\xff",
    ] {
        let (code, start, end) =
            parse_osc11_dark(s).map_or((0, 0, 0), |(dark, a, b)| (if dark { 1 } else { 2 }, a, b));
        writeln!(f, "osc _{} {code} {start} {end}", hex(s)).unwrap();
    }
    let mut http = FixtureHttp::default();
    for (i, (verb, path)) in [("get", "/a"), ("post", "/a"), ("GET", "/a"), ("get", "/b")]
        .iter()
        .enumerate()
    {
        http.on(verb, path, i as u16 + 1, "");
    }
    for (method, path) in [
        ("GET", "/a"),
        ("pOsT", "/a"),
        ("get", "/b"),
        ("GET", "/A"),
        ("x", "/a"),
        ("gez", "/a"),
        ("", ""),
    ] {
        let Reply::Response {
            status,
            headers,
            body,
        } = http.fetch(method, path, None)
        else {
            unreachable!()
        };
        let call = ().call(path, &[]).unwrap_err();
        let Reply::Failed { message, .. } = ().fetch(method, path, None) else {
            unreachable!()
        };
        let (a, b) = headers.first().cloned().unwrap_or_default();
        let mut registered = FixtureHttp::default();
        registered.on(method, path, 200, "");
        writeln!(
            f,
            "fixture _{} _{} {} _{} _{} _{} _{} _{} _{}",
            hex(method.as_bytes()),
            hex(path.as_bytes()),
            if status == 404 { 0 } else { status },
            hex(registered.routes[0].0.as_bytes()),
            hex(call.as_bytes()),
            hex(message.as_bytes()),
            hex(&body),
            hex(a.as_bytes()),
            hex(b.as_bytes())
        )
        .unwrap();
    }
}

use exact_terminal::{COLUMN, ROW};
#[path = "../src/measure.rs"]
mod measure;
fn wraps(f: &mut std::fs::File) {
    use exact_scene::text::{AxisOffer, WhiteSpace};
    use measure::columns;
    struct Para {
        white_space: WhiteSpace,
    }
    struct Req {
        paragraph: Para,
        width: AxisOffer,
    }
    for (space, white_space) in [
        WhiteSpace::Normal,
        WhiteSpace::Pre,
        WhiteSpace::PreWrap,
        WhiteSpace::Nowrap,
    ]
    .into_iter()
    .enumerate()
    {
        for (kind, w) in [
            (0, 0.0),
            (1, 0.0),
            (2, -1.0),
            (2, 0.0),
            (2, 7.99),
            (2, 40.0),
            (2, f32::INFINITY),
        ] {
            let request = Req {
                paragraph: Para { white_space },
                width: match kind {
                    0 => AxisOffer::MaxContent,
                    1 => AxisOffer::MinContent,
                    _ => AxisOffer::Definite(w),
                },
            };
            let (max, pre) = include!("offer.inc");
            let flags = (pre as u64) << 33
                | (max.is_some() as u64) << 32
                | max.unwrap_or(0).min(u32::MAX as usize) as u64;
            writeln!(f, "offer {space} {kind} {} {flags}", w.to_bits()).unwrap();
        }
    }
    for g in [
        "",
        "a",
        "\r\n",
        "\t",
        "\r",
        "\n",
        "\x00",
        "a\x1b",
        "\u{9f}",
        "日本語",
        "\u{301}",
        "👩‍💻",
        "\u{e0100}",
        "⚡",
    ] {
        writeln!(
            f,
            "cluster _{} {} {}",
            hex(g.as_bytes()),
            unicode_width::UnicodeWidthStr::width(g),
            measure::cluster_cols(g)
        )
        .unwrap();
    }
    use unicode_segmentation::UnicodeSegmentation;
    for text in [
        "",
        "ab   界\r\n\tX\n",
        "hello world",
        "日本語",
        "ab cd",
        " ab",
        "a\u{301}z",
        "क्\u{200d}क\u{1100}\u{1161}\u{11a8}",
        "🇬🇧🇺🇸🇪",
        "👩\u{200d}💻👍🏽",
        "\u{600}ab\u{fe0f}",
        "\n\n\r",
        "    ",
        "a  b c \n  y",
        "a\tb",
    ] {
        let mut ends = Vec::new();
        let mut widths = Vec::new();
        let mut base = 0;
        for raw in text.split('\n') {
            if base > 0 {
                ends.push(base as u8);
                widths.push(0);
            }
            for (i, g) in raw.grapheme_indices(true) {
                ends.push((base + i + g.len()) as u8);
                widths.push(measure::cluster_cols(g) as u8);
            }
            base += raw.len() + 1;
        }
        for max in [None, Some(0), Some(1), Some(2), Some(3), Some(4), Some(6)] {
            for preserve in [false, true] {
                let triples = measure::rows(text, max, preserve)
                    .flat_map(|(start, row, n)| [start as u8, (start + row.len()) as u8, n as u8])
                    .collect::<Vec<_>>();
                writeln!(
                    f,
                    "wrap _{} _{} _{} {} {} {} _{}",
                    hex(text.as_bytes()),
                    hex(&ends),
                    hex(&widths),
                    max.unwrap_or(0),
                    max.is_some(),
                    preserve,
                    hex(&triples)
                )
                .unwrap();
            }
        }
    }
}

mod transition {
    use super::{grid::Style, ColorDepth, Rgb};
    use std::io::Write;
    include!("sgr.inc");
    fn style(i: u64) -> Style {
        let get = |v: u64| {
            let [absent, r, g, b] = ((v & 0x1ffffff) as u32).to_be_bytes();
            (absent == 0).then_some(Rgb(r, g, b))
        };
        Style {
            fg: get(i >> 6),
            bg: get(i >> 31),
            bold: i & 1 != 0,
            faint: i & 2 != 0,
            italic: i & 4 != 0,
            underline: i & 8 != 0,
            reverse: i & 16 != 0,
            strike: i & 32 != 0,
            link: 0,
        }
    }
    pub fn vectors(f: &mut std::fs::File) {
        let blank = 0x80000040000000u64;
        let rgb = (0x112233u64 << 6) | (0xff0000u64 << 31);
        for colors in [
            ColorDepth::Monochrome,
            ColorDepth::Ansi16,
            ColorDepth::Ansi256,
            ColorDepth::TrueColor,
        ] {
            for n in 0..64 {
                for (a, b) in [
                    (blank | n, blank | (63 - n)),
                    (1 << 56, rgb | n),
                    (rgb | 3, blank | n),
                    (rgb | n, rgb | n),
                ] {
                    let mut out = String::new();
                    sgr_colors(&mut out, (a >> 56 == 0).then(|| style(a)), style(b), colors);
                    writeln!(
                        f,
                        "sgr {a} {b} {} _{}",
                        colors as u8,
                        super::hex(out.as_bytes())
                    )
                    .unwrap();
                }
            }
        }
    }
}

mod fitting {
    use exact_terminal::{CellRect, ScaleFit};
    use std::io::Write;
    include!("fit.inc");
    pub fn vectors(f: &mut std::fs::File) {
        for (w, h, sw, sh) in [
            (1, 1, 1, 1),
            (10, 5, 3, 2),
            (10, 3, 1, 900),
            (2, 4, 600, 1),
            (11, 7, 90, 49),
        ] {
            for (cw, ch) in [(0, 0), (8, 16), (9, 17), (1, 1)] {
                for (tag, fit) in [
                    (1, ScaleFit::Contain),
                    (2, ScaleFit::Cover),
                    (3, ScaleFit::Stretch),
                ] {
                    let (d, a, b, c, e) =
                        fit_rect(CellRect { x: -1, y: 2, w, h }, sw, sh, fit, (cw, ch));
                    let data = [d.x, d.y, d.w, d.h]
                        .into_iter()
                        .flat_map(i32::to_le_bytes)
                        .chain([a, b, c, e].into_iter().flat_map(f64::to_le_bytes))
                        .collect::<Vec<_>>();
                    writeln!(
                        f,
                        "fit {w} {h} {sw} {sh} {tag} {cw} {ch} _{}",
                        super::hex(&data)
                    )
                    .unwrap();
                }
            }
        }
    }
}

mod screens {
    use exact_terminal::grid::{Cell, Grid, Rgb, Style};
    use std::io::Write;
    include!("pack.inc");
    pub fn vectors(f: &mut std::fs::File) {
        for width in [0, 1, 6] {
            let mut old = Grid::new(width, 2);
            let mut new = Grid::new(width, 2);
            let mut prev = Vec::new();
            for (g, url, pattern) in [(&mut old, "old", "X"), (&mut new, "new", "Y")] {
                let clip = g.bounds();
                let link = g.link(url);
                g.put(
                    0,
                    0,
                    "a",
                    1,
                    Style {
                        link,
                        bold: true,
                        ..Style::default()
                    },
                    clip,
                );
                g.put(
                    1,
                    1,
                    "界",
                    2,
                    Style {
                        fg: Some(Rgb(30, 3, 200)),
                        ..Style::default()
                    },
                    clip,
                );
                g.put(
                    3,
                    1,
                    pattern,
                    1,
                    Style {
                        reverse: true,
                        ..Style::default()
                    },
                    clip,
                );
                g.put(4, 1, "\u{3000}", 2, Style::default(), clip);
                g.cursor = Some((2, 1));
                prev.push(pack_cells(
                    (0..width * 2).map(|i| g.cell(i % width, i / width)),
                    |i| (i == link).then_some(url),
                ));
            }
            for mode in 0..=6 {
                let mut at = 0;
                let out = match mode {
                    0 => new.text(),
                    1 => new.row_sgr(0),
                    2 => new.ansi(),
                    3 => new.diff(Some(&old)),
                    4 => {
                        let mut out = String::new();
                        at = new.diff_relative(&old, &mut out);
                        out
                    }
                    5 => new.diff(None),
                    _ => new.diff(Some(&new)),
                };
                let saved = match mode {
                    3 | 4 => prev[0].clone(),
                    6 => prev[1].clone(),
                    _ => vec![],
                };
                let data = if mode == 1 {
                    pack_cells((0..width).map(|x| new.cell(x, 0)), |i| {
                        (i == 1).then_some("new")
                    })
                } else {
                    prev[1].clone()
                };
                let tag = if mode > 4 { 3 } else { mode };
                let rows = if mode == 1 { 1 } else { 2 };
                writeln!(
                    f,
                    "screen {tag} {width} {rows} _{} _{} {} {at} _{}",
                    super::hex(&data),
                    super::hex(&saved),
                    matches!(mode, 3 | 4 | 6),
                    super::hex(out.as_bytes())
                )
                .unwrap();
            }
        }
    }
}

mod fields {
    use exact_terminal::measure::cluster_cols;
    use std::io::Write;
    use unicode_segmentation::UnicodeSegmentation;
    include!("field.inc");
    pub fn vectors(f: &mut std::fs::File) {
        for text in [
            "",
            "a\r\nb\n",
            "界a\t\x1b",
            "a\u{301}b",
            "👩‍💻 abc",
            "a b\nc",
            "\n\n",
        ] {
            let ends = text
                .grapheme_indices(true)
                .map(|(i, g)| (i + g.len()) as u8)
                .collect::<Vec<_>>();
            let widths = text
                .graphemes(true)
                .map(|g| cluster_cols(g) as u8)
                .collect::<Vec<_>>();
            for width in [0, 1, 2, 4] {
                for multi in [false, true] {
                    for secure in [false, true] {
                        let layout = FieldLayout::new(text, width, multi, secure);
                        let mut result = Vec::new();
                        for (i, c) in layout.0.iter().enumerate() {
                            let tag = if c.glyph.is_empty() {
                                2
                            } else if secure {
                                1
                            } else if c.glyph == " " && text.graphemes(true).nth(i) != Some(" ") {
                                3
                            } else {
                                0
                            };
                            result.extend([
                                c.at.0 as u8,
                                c.at.1 as u8,
                                c.width as u8,
                                tag,
                                layout.vertical(i, true) as u8,
                                layout.vertical(i, false) as u8,
                            ]);
                        }
                        writeln!(
                            f,
                            "field _{} _{} _{} {width} {multi} {secure} _{}",
                            super::hex(text.as_bytes()),
                            super::hex(&ends),
                            super::hex(&widths),
                            super::hex(&result)
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
}

mod polling {
    use rustix::event::PollFlags;
    use std::io::Write;
    struct Returned(PollFlags);
    impl Returned {
        fn revents(&self) -> PollFlags {
            self.0
        }
    }
    fn decode(
        fds: [Returned; 3],
        wake_idx: Option<usize>,
        extra_idx: Option<usize>,
    ) -> std::io::Result<Option<(bool, bool, bool, bool, bool)>> {
        include!("poll.inc")
    }
    pub fn vectors(f: &mut std::fs::File) {
        let flags = [
            PollFlags::empty(),
            PollFlags::IN,
            PollFlags::HUP,
            PollFlags::ERR,
            PollFlags::OUT,
            PollFlags::IN | PollFlags::HUP,
            PollFlags::IN | PollFlags::OUT,
            PollFlags::NVAL,
        ];
        let bits = |p: PollFlags| {
            [
                PollFlags::IN,
                PollFlags::OUT,
                PollFlags::HUP,
                PollFlags::ERR,
                PollFlags::NVAL,
            ]
            .into_iter()
            .enumerate()
            .fold(0, |b, (i, mask)| b | ((p.contains(mask) as u32) << i))
        };
        for input in flags {
            for wake in flags {
                for extra in flags {
                    let (a, b, c, d, e) = decode(
                        [Returned(input), Returned(wake), Returned(extra)],
                        Some(1),
                        Some(2),
                    )
                    .unwrap()
                    .unwrap();
                    let result = (a as u32)
                        | ((b as u32) << 1)
                        | ((c as u32) << 2)
                        | ((d as u32) << 3)
                        | ((e as u32) << 4);
                    writeln!(
                        f,
                        "poll {} {} {} {result}",
                        bits(input),
                        bits(wake),
                        bits(extra)
                    )
                    .unwrap();
                }
            }
        }
    }
}

fn private_rules(f: &mut std::fs::File) {
    for block in ["start", "center", "end", "nearest", ""] {
        for (rel_y, th, ph, cur, content_h) in [
            (0f32, 0f32, 2f32, 0f32, 0f32),
            (f32::NAN, 2., 8., -0., 25.),
            (-0., 0., 2., -0., 14.),
            (-1.5, 4., 8., 7., 32.),
            (20., 2., 8., 15., 31.),
            (111., 24., 7., 55., 112.),
            (1., 5., 8., 1., 30.),
            (12., 4., 5., 0., 34.),
        ] {
            let v = include!("scroll.inc");
            writeln!(
                f,
                "scroll {} {} {} {} {} _{} {}",
                rel_y.to_bits(),
                th.to_bits(),
                ph.to_bits(),
                cur.to_bits(),
                content_h.to_bits(),
                hex(block.as_bytes()),
                v.to_bits()
            )
            .unwrap();
        }
    }
    for pasted in [
        "",
        "\r",
        "\n",
        "\r\n",
        "a\r\nb\t\x1bc",
        "界\u{80}👩‍💻",
        "A\r\r\nB\n",
    ] {
        for multiline in [false, true] {
            let answer = include!("paste.inc");
            writeln!(
                f,
                "paste _{} {multiline} _{}",
                hex(pasted.as_bytes()),
                hex(answer.as_bytes())
            )
            .unwrap();
        }
    }
    for out in [
        "",
        "a",
        "\x1b[6n",
        "\x1b[6n\x1b[6n",
        "\x1b[6",
        "a\x1b[6nb\x1b[6nc",
    ] {
        let n = include!("queries.inc");
        writeln!(f, "queries _{} {n}", hex(out.as_bytes())).unwrap();
    }
    for (total, top, layer) in [
        (0usize, 0usize, 0usize),
        (3, 7, 1),
        (80, 30, 0),
        (30, 29, 3),
        (15, 2, 22),
    ] {
        let live_total = total.saturating_sub(top);
        for (rows, overlay_rows) in [(1usize, 0usize), (2, 0), (4, 1), (5, 3), (10, 4)] {
            let (from, show) = include!("view.inc");
            writeln!(
                f,
                "view {total} {top} {rows} {overlay_rows} {layer} {from} {show}"
            )
            .unwrap();
        }
    }
}
