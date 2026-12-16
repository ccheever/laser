// Generated differential. All answers come from the stock Cargo example.
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("TERM_BINDINGS"));
}
include!("expanded.inc");
mod decoder {
    pub fn split(d: &mut Decoder, bytes: &[u8], limit: usize) -> Vec<TermInput> {
        d.feed_windows(bytes, limit)
    }
    use exact_terminal::{Key, MouseEvent, MouseKind, TermInput};
    include!("decoder.inc");
    pub fn parse(spec: &str) -> Key {
        project(
            crate::k::term_keys_key_parse(spec.as_bytes()).unwrap(),
            spec,
        )
    }
}
struct Seed(u64);
impl Seed {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as u32
    }
    fn pick<'a, T>(&mut self, vals: &'a [T]) -> &'a T {
        &vals[self.next() as usize % vals.len()]
    }
}

fn stream(i: usize, seed: &mut Seed) -> Vec<u8> {
    let mut buf = Vec::new();
    let n = seed.next() % 5;
    for _ in 0..n {
        let a = seed.next();
        let b = seed.next() % 256;
        match seed.next() % 16 {
            0 => buf.push(a as u8),
            1 => buf.extend_from_slice(format!("\x1b[{};{b}u", a % 65537).as_bytes()),
            2 => buf.extend_from_slice(format!("\x1b[<{};{b};{}M", a % 68, a >> 16).as_bytes()),
            3 => buf.extend_from_slice(format!("\x1b[1;{}:{}A", a % 18, b % 5).as_bytes()),
            4 => buf.extend_from_slice(b"\x1b[200~"),
            5 => buf.extend_from_slice(b"\x1b[201~"),
            6 => buf.extend_from_slice(&[27, b'O', a as u8]),
            7 => buf.extend_from_slice(&[27, b'[', a as u8, b as u8]),
            8 => buf.extend_from_slice(&[27, b']', a as u8, b as u8, 7]),
            9 => buf.extend_from_slice(&[27, a as u8]),
            10 => buf.extend_from_slice(&[a as u8, b as u8, 0x7f]),
            11 => buf.extend_from_slice("日\u{301}🙂".as_bytes()),
            12 => buf.extend_from_slice(&[27, 27, 13, 10]),
            13 => buf.extend_from_slice(&[27, b'P', b'q', a as u8, 0x9c]),
            14 => buf.extend_from_slice(&[0xe2, 0x82, a as u8]),
            _ => buf.extend_from_slice(&[27, b'[', b'1', b';', b'1', b'R']),
        }
    }
    if i < 256 {
        buf = vec![i as u8];
    }
    if (256..512).contains(&i) {
        buf = vec![27, 91, i as u8];
    }
    if (512..544).contains(&i) {
        buf = format!("\x1b[1;{}R", i - 512).into_bytes();
    }
    if (544..576).contains(&i) {
        let code = [32, 55295, 55296, 57343, 57344, 32, 32, 32][i % 8];
        let mods = [65, 5, 5, 5, 5, 66, 129, 193][i % 8];
        buf = format!("\x1b[{code};{mods}u").into_bytes();
    }
    if i % 8192 == 0 {
        buf.extend_from_slice(
            b"\x1b[1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1:1A",
        );
    }
    buf
}
fn keyboard(count: usize) {
    let mut seed = Seed(0xb70f4720);
    let mut tried = 0;
    for i in 0..count {
        let bytes = stream(i, &mut seed);
        let mut stock = exact_terminal::Decoder::new();
        let mut k = decoder::Decoder::new();
        let mut windowed = decoder::Decoder::new();
        let expect = seed.next() % 2 == 1;
        stock.set_expect_cursor_pos(expect);
        k.set_expect_cursor_pos(expect);
        windowed.set_expect_cursor_pos(expect);
        let split = seed.next() as usize % (bytes.len() + 1);
        for chunk in [&bytes[..split], &bytes[split..], b"\x1b[201~Z"] {
            let left = stock.feed(chunk);
            let right = k.feed(chunk);
            let by_window = decoder::split(&mut windowed, chunk, i % 9 + 1);
            assert_eq!(
                (&left, stock.has_pending_escape(), stock.is_in_interaction()),
                (
                    &by_window,
                    windowed.has_pending_escape(),
                    windowed.is_in_interaction()
                ),
                "window {i} split {split} input {bytes:02x?} chunk {chunk:02x?}"
            );
            assert_eq!(
                (&left, stock.has_pending_escape(), stock.is_in_interaction()),
                (&right, k.has_pending_escape(), k.is_in_interaction()),
                "case {i} split {split} want CPR {expect} input {bytes:02x?} chunk {chunk:02x?}"
            );
            if seed.next() % 8 == 0 {
                let flushed = stock.flush_escape();
                assert_eq!(
                    flushed,
                    windowed.flush_escape(),
                    "window flush {i} {bytes:02x?}"
                );
                assert_eq!(flushed, k.flush_escape(), "case {i} {bytes:02x?}");
            }
        }
        tried += 1;
    }
    println!("decoder {tried}");
    println!("window {tried}");
}
use exact_terminal::{grid, Key, PixelFormat, RasterMode, ScaleFit};
include!("osc.inc");
#[allow(dead_code)]
mod images {
    include!("image_private.inc");
    pub fn cache(i: usize) {
        use super::k;
        let mut images = Images::with_limits(i % 23, i % 6);
        let prune = i % 3 == 0;
        let mut data = Vec::new();
        let mut keys = Vec::new();
        let mut rows = Vec::new();
        let mut visible = Vec::new();
        let names = ["z", "ab", "α", "a", "aa"];
        for (j, name) in names.iter().enumerate() {
            let key = k::TermKey {
                at: data.len() as u32,
                size: name.len() as u32,
            };
            data.extend_from_slice(name.as_bytes());
            keys.push(key);
            if (i >> j) & 1 != 0 {
                visible.push(key);
                images.by_node.insert(j as u32, name.to_string());
            }
            images.tick = ((i >> (j + 1)) % 5) as u64;
            let decoded = (i + j) % 4 != 0;
            images.record(
                name.to_string(),
                decoded.then(|| Decoded {
                    width: 1,
                    height: 1,
                    rgba: vec![0; 4],
                    png: vec![],
                }),
            );
            rows.extend([
                images.by_path[*name].bytes as u64,
                images.tick,
                2 * decoded as u64,
            ]);
        }
        let mut charge = [images.cached_bytes as u64];
        let mut remove = [0; 5];
        let res = k::term_image_cache(
            &data,
            &keys,
            &visible,
            &mut rows,
            &mut charge,
            images.byte_limit as u64,
            images.entry_limit as u32,
            prune,
            &mut [0; 20],
            &mut [0; 5],
            &mut remove,
        )
        .unwrap();
        assert_ne!(res, u32::MAX, "cache {i}");
        images.evict(prune);
        assert_eq!(images.cached_bytes as u64, charge[0], "charge {i}");
        for (j, name) in names.iter().enumerate() {
            assert_eq!(
                images.by_path.contains_key(*name),
                remove[j] == 0,
                "cache {i} {name}"
            );
        }
    }
    pub fn header(bytes: &[u8]) -> u64 {
        admitted_header(bytes).map_or(0, |(w, h)| u64::from(w) << 32 | u64::from(h))
    }
}
struct Links {
    links: Vec<String>,
}
include!("link.inc");
fn limits() {
    // Exercise the original insertion cast and the checked addition on reuse.
    let mut table = Links {
        links: vec!["x".into(); 65534],
    };
    let mut data = vec![b'x'; 65534];
    let mut ends: Vec<u32> = (1..=65534).collect();
    for url in ["a", "b", "c"] {
        let inserted = table.link(url);
        let result = k::term_grid_intern(url.as_bytes(), &data, &ends).unwrap();
        assert_eq!(result, (1 << 32) | u64::from(inserted));
        data.extend_from_slice(url.as_bytes());
        ends.push(data.len().try_into().unwrap());
        let reused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| table.link(url)));
        let expected = match reused {
            Ok(id) => u64::from(id),
            Err(reason) => {
                assert_eq!(
                    reason.downcast_ref::<&str>(),
                    Some(&"attempt to add with overflow")
                );
                u64::MAX - 1
            }
        };
        assert_eq!(
            k::term_grid_intern(url.as_bytes(), &data, &ends).unwrap(),
            expected
        );
    }
    assert_eq!(k::term_grid_intern(b"x", b"", &[1]).unwrap(), u64::MAX);
    assert_eq!(k::term_grid_intern(b"x", b"y", &[1, 0]).unwrap(), u64::MAX);
    for n in (1 << 20) - 4..=(1 << 20) + 1 {
        let mut bytes = b"\x1b[200~".to_vec();
        bytes.resize(bytes.len() + n, b'a');
        bytes.extend_from_slice("🙂bé\x1b[201~".as_bytes());
        let left = exact_terminal::Decoder::new().feed(&bytes);
        let right = decoder::Decoder::new().feed(&bytes);
        assert!(left == right, "paste prefix length {n}");
    }
}
fn chord(key: &Key) -> String {
    let (v, text) = match key {
        Key::Char(c) => (0x1000000 | *c as u32, ""),
        Key::Ctrl(c) => (0x2000000 | *c as u32, ""),
        Key::BackTab => (18, ""),
        Key::Named(s) => (0, *s),
        Key::Chord(s) => (0, s.as_str()),
    };
    let mut dst = vec![0; text.len() + 16];
    let n = k::term_keys_key_chord(v, text.as_bytes(), &mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
use exact_terminal::{COLUMN, ROW};
#[allow(dead_code)]
#[path = "../src/measure.rs"]
mod measure;

fn rows(i: usize, name: &str) {
    let s = name.as_bytes();
    let mut ends = vec![0; s.len()];
    let n = k::term_measure_boundaries(s, true, &mut ends).unwrap();
    ends.truncate(n as usize);
    let mut at = 0;
    let mut widths = vec![];
    for &end in &ends {
        let g = &name[at..end as usize];
        let v = k::term_measure_glyph(g.as_bytes()).unwrap();
        let actual = measure::glyphs(at, g).next();
        assert_eq!(
            actual.as_ref().map_or(0, |g| g.cols),
            v as usize & 255,
            "glyph {i} {g:?}"
        );
        if let Some(glyph) = actual {
            assert_eq!(
                glyph.text.as_str(),
                if v & 256 != 0 { "    " } else { g },
                "glyph {i} {g:?}"
            );
        }
        widths.push(u8::try_from(v & !256).unwrap());
        at = end as usize;
    }
    let wrap = i % 7 != 0;
    let preserve = i % 2 == 0;
    let max = u32::try_from(i % 13).unwrap();
    let mut words = vec![0; 3 * (s.len() + 1)];
    let n = k::term_measure_rows(s, &ends, &widths, max, wrap, preserve, &mut words).unwrap();
    let expected = measure::rows(name, wrap.then_some(max as usize), preserve)
        .flat_map(|(a, g, w)| {
            [
                u32::try_from(a).unwrap(),
                u32::try_from(a + g.len()).unwrap(),
                u32::try_from(w).unwrap(),
            ]
        })
        .collect::<Vec<_>>();
    assert_eq!(expected, &words[..3 * n as usize], "rows {i} {name:?}");
    let line = measure::Line {
        glyphs: measure::glyphs(0, name).collect(),
    };
    let widths: Vec<_> = line.glyphs.iter().map(|g| g.cols as u64).collect();
    assert_eq!(
        k::term_measure_line(&widths).unwrap(),
        line.cols() as u64,
        "line {i} {name:?}"
    );
    use measure::rows;
    let joined = name;
    let max_cols = wrap.then_some(max as usize);
    let preserve_ws = preserve;
    let rust = include!("metrics.inc");
    let mut dims = [0.; 3];
    assert!(k::term_measure_metrics(&words[..3 * n as usize], &mut dims).unwrap());
    assert_eq!(
        rust.map(f32::to_bits),
        dims.map(f32::to_bits),
        "metrics {i} {name:?}"
    );
}
fn stock_edit(
    mut value: String,
    range: std::ops::Range<usize>,
    replacement: &str,
) -> Option<(String, usize)> {
    use unicode_segmentation::UnicodeSegmentation;
    include!("edit.inc")
}
fn edits(i: usize, name: &str) {
    let replacement = ["", "x", "क्", "\u{301}", "\u{200d}", "👨", "\n", "\r\n"][i % 8];
    let a = (i / 8) % 15;
    let b = a + (i / 120) % 4;
    let expected = stock_edit(name.to_string(), a..b, replacement);
    let mut dst = vec![0; name.len() + replacement.len()];
    let mut ends = vec![0; dst.len()];
    let code = k::term_input_edit(
        name.as_bytes(),
        replacement.as_bytes(),
        a as u64,
        b as u64,
        &mut ends,
        &mut dst,
    )
    .unwrap();
    assert_ne!(code, u64::MAX, "edit {i} {name:?}");
    dst.truncate(code as u32 as usize);
    let actual =
        (code != u64::MAX - 1).then(|| (String::from_utf8(dst).unwrap(), (code >> 32) as usize));
    assert_eq!(
        expected, actual,
        "edit {i} {name:?} {a}..{b} {replacement:?}"
    );
    let chord = ["Escape", "Ctrl+", "日", "", name, "X", "ArrowUp"][i % 7];
    assert_eq!(
        name.split_ascii_whitespace().any(|tok| tok == chord),
        k::term_input_shortcut(name.as_bytes(), chord.as_bytes()).unwrap(),
        "shortcut {i} {name:?} {chord:?}"
    );
}
fn texts(count: usize) {
    let mut seed = Seed(0x17cd900d);
    let mut tried = 0;
    let atoms = [
        "",
        "é",
        "日",
        "🙂",
        "\u{200d}",
        "\u{301}",
        "\x1b[6n",
        "\x1b",
        "\r",
        "\n",
        "\r\n",
        "\t",
        " ",
        "Ctrl+",
        "Control+",
        "Alt+",
        "Shift+",
        "Esc",
        "Escape",
        "Enter",
        "Tab",
        "BackTab",
        "ArrowUp",
        "Delete",
        "X",
        "z",
        "Space",
        "Backspace",
        "contain",
        "cover",
        "stretch",
        "rgb",
        "rgba",
        "rgb24",
        "rgba32",
        "braille",
        "quadrant",
        "mosaic",
        "sextant",
        "blocks",
        "ansi",
        "https://",
        "%20",
        "/",
    ];
    let mut publication = Publication::default();
    for i in 0..count {
        publication.compare(i);
        images::cache(i);
        let mut name = String::new();
        for _ in 0..seed.next() % 7 {
            name.push_str(seed.pick(&atoms));
        }
        if i % 4 == 1 {
            name.push(char::from_u32(seed.next() % 0x110000).unwrap_or('\u{fffd}'));
        }
        if i < 256 {
            name = char::from(i as u8).to_string();
        }
        if i % 65536 == 0 {
            name.push_str(&"x".repeat(65536));
        }
        let s = name.as_bytes();
        let mut pos = 0;
        for piece in s.split_inclusive(|b| *b == 10) {
            let end = k::term_vt_piece(s, pos).unwrap();
            assert_eq!(end as usize, pos as usize + piece.len(), "vt {i} {name:?}");
            pos = end;
        }
        assert_eq!(k::term_vt_piece(s, pos).unwrap(), 0);
        assert_eq!(
            k::term_vt_trim(s).unwrap() as usize,
            name.trim_end().len(),
            "vt trim {i} {name:?}"
        );
        let mut stored = vec![0; s.len() + 1];
        let mut ends = [0];
        let size = k::term_vt_store(s, 0, &mut stored, &mut ends).unwrap();
        assert_eq!(ends, [size]);
        assert_eq!(
            &stored[..size as usize],
            format!("{}\n", name.trim_end()).as_bytes(),
            "VT row {i}"
        );
        rows(i, &name);
        edits(i, &name);
        field::compare(i, &name);
        routes(i, &name);
        let key = Key::parse(&name);
        assert_eq!(key, decoder::parse(&name), "parse {i} {name:?}");
        assert_eq!(key.chord(), chord(&key), "chord {i} {name:?}");
        assert_eq!(
            PixelFormat::parse(&name).map_or(0, |p| p as u32 + 1),
            k::term_surface_pixel_format_parse(s).unwrap(),
            "format {i} {name:?}"
        );
        assert_eq!(
            ScaleFit::parse(&name).map_or(0, |p| p as u32 + 1),
            k::term_surface_scale_fit_parse(s).unwrap(),
            "scale {i} {name:?}"
        );
        assert_eq!(
            RasterMode::parse(&name).map_or(0, |p| p as u32 + 1),
            k::term_surface_raster_mode_parse(s).unwrap(),
            "mode {i} {name:?}"
        );
        assert_eq!(
            grid::Grid::new(1, 1).link(&name) != 0,
            k::term_grid_link_valid(s).unwrap(),
            "link {i} {name:?}"
        );
        let mut table = grid::Grid::new(1, 1);
        let mut bytes = vec![0; s.len()];
        let mut ends = [0; 2];
        let id = table.link(&name);
        let result = k::term_grid_save_link(s, &mut bytes, &mut ends[..1]).unwrap();
        assert_eq!(id as u64, result & 0xffffffff, "links {i} {name:?}");
        let span = k::term_grid_url(&bytes, &ends[..1], id.into()).unwrap();
        if id == 0 {
            assert_eq!((result, span), (0, 0), "invalid {i} {name:?}");
        } else {
            assert_eq!(span, s.len() as u64, "url {i} {name:?}");
            assert_eq!(bytes, s, "payload {i} {name:?}");
            bytes.resize(s.len() * 2, 0);
            assert_eq!(
                k::term_grid_save_link(s, &mut bytes, &mut ends).unwrap(),
                table.link(&name) as u64,
                "duplicate {i} {name:?}"
            );
        }
        let multiline = seed.next() % 2 == 0;
        let pasted = &name;
        let clean = include!("paste.inc");
        let mut dst = vec![0; s.len()];
        let n = k::term_input_paste(s, multiline, &mut dst).unwrap();
        assert_eq!(
            clean.as_bytes(),
            &dst[..n as usize],
            "paste {i} {name:?} {multiline}"
        );
        let out = &name;
        let queries = include!("queries.inc");
        assert_eq!(
            u32::try_from(queries).unwrap(),
            k::term_vt_queries(s).unwrap(),
            "query {i} {name:?}"
        );
        let width = unicode_width::UnicodeWidthStr::width(name.as_str());
        assert_eq!(
            width as u64,
            k::term_measure_natural(s).unwrap(),
            "width {i} {name:?}"
        );
        assert_eq!(
            u32::try_from(exact_terminal::measure::cluster_cols(&name)).unwrap(),
            k::term_measure_cluster_cols(s).unwrap(),
            "cluster {i} {name:?}"
        );
        tried += 1;
    }
    for entry in [
        "parse",
        "chord",
        "format",
        "fit",
        "mode",
        "link",
        "paste",
        "query",
        "cluster",
        "width",
        "line",
        "metrics",
        "rows",
        "glyph",
        "edit",
        "shortcut",
        "piece",
        "trim",
        "field",
        "viewport",
        "motion",
        "publication",
        "cache",
        "overlay",
        "fixture",
    ] {
        println!("{entry} {tried}");
    }
}
fn binary(count: usize) {
    let mut seed = Seed(0xcfece111);
    let mut accepted = 0;
    let mut tried = 0;
    for i in 0..count {
        let mut png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
        for _ in 0..2 {
            let d = seed.next();
            let dim = *seed.pick(&[0, 1, 8192, 8193, u32::MAX, d % 16384, d]);
            png.extend_from_slice(&dim.to_be_bytes());
        }
        png.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
        match seed.next() % 4 {
            0 => png.truncate(seed.next() as usize % 34),
            1 => png[seed.next() as usize % 33] = seed.next() as u8,
            _ => (),
        }
        assert_eq!(
            {
                let answer = images::header(&png);
                accepted += usize::from(answer != 0);
                answer
            },
            k::term_image_header(&png).unwrap(),
            "png {i} {png:02x?}"
        );
        let mut buf =
            Vec::from(*seed.pick(&[&b""[..], b"x", b"\x1b]11;rgb:", b"\xc3\xa9", b"\xff"]));
        buf.extend_from_slice(b"\x1b]11;rgb:");
        for j in 0..*seed.pick(&[2, 3, 3, 3, 4]) {
            if j > 0 {
                buf.push(b'/');
            }
            for _ in 0..seed.next() % 7 {
                buf.push(*seed.pick(b"0123456789abcdef09ABCDEF+z"));
            }
        }
        buf.extend_from_slice(seed.pick(&[&b"\x07"[..], b"\x1b\\", b"\x1b\\x\x07", b"", b"\x07y"]));
        if i < 256 || seed.next() % 7 == 0 {
            buf.push(i as u8);
        }
        let mut span = [0; 2];
        let mut kept = buf.clone();
        let actual = k::term_unix_reply(&mut kept).unwrap();
        let mut rust = buf.clone();
        let want = parse_osc11_dark(&buf).map_or(0, |(dark, first, last)| {
            rust.drain(first..last);
            (if dark { 1u64 } else { 2 }) << 32 | rust.len() as u64
        });
        assert_eq!(actual, want, "startup {i} {buf:02x?}");
        assert_eq!(rust, &kept[..rust.len()], "startup bytes {i} {buf:02x?}");
        let code = k::term_unix_osc11(&buf, &mut span).unwrap();
        let expected = parse_osc11_dark(&buf).map(|(d, a, b)| {
            (
                if d { 1 } else { 2 },
                [u32::try_from(a).unwrap(), u32::try_from(b).unwrap()],
            )
        });
        assert_eq!(
            expected,
            (code != 0).then_some((code, span)),
            "OSC {i} {buf:02x?}"
        );
        tried += 1;
    }
    assert!(accepted > 0 && accepted < tried);
    println!("header {tried}\nosc {tried}");
}
fn environment(count: usize) {
    let mut seed = Seed(0x93acdf00);
    let mut tried = 0;
    for i in 0..count {
        let term = format!(
            "{}{}{}",
            seed.pick(&[
                "", "xterm", "kitty", "foot", "wezterm", "dumb", "unknown", "tmux", "linux",
                "rxvt", "ansi", "cygwin", "screen"
            ]),
            seed.pick(&["", "-", "=", "—"]),
            seed.pick(&["", "kitty", "256color", "direct", "extra", "色"])
        );
        let disabled = seed.next() % 5 == 0;
        let hint = *seed.pick(&["", "truecolor", "24bit", "yes", "TRUECOLOR", "1", "x"]);
        let req = *seed.pick(&["kitty", "iterm", "blocks", "auto", ""]);
        let program = *seed.pick(&["", "ghostty", "WezTerm", "iTerm.app", "x"]);
        let mux = seed.next() % 2 == 0;
        // Single-threaded example, all inputs are valid environment strings.
        for (k, v) in [
            ("TERM", &*term),
            ("COLORTERM", hint),
            ("NO_COLOR", if disabled { "1" } else { "" }),
            ("EXACT_TERM_IMAGES", req),
            ("TMUX", if mux { "x" } else { "" }),
            ("TERM_PROGRAM", program),
        ] {
            unsafe { std::env::set_var(k, v) }
        }
        assert_eq!(
            exact_terminal::ColorDepth::detect() as u32,
            k::term_color_color_depth_detect(disabled, term.as_bytes(), hint.as_bytes()).unwrap(),
            "color {i} {disabled} {term:?} {hint:?}"
        );
        assert_eq!(
            images::Protocol::detect() as u32 + 1,
            k::term_image_protocol(req.as_bytes(), mux, term.as_bytes(), program.as_bytes())
                .unwrap(),
            "protocol {i} {req:?} {mux} {term:?} {program:?}"
        );
        tried += 1;
    }
    println!("color {tried}\nprotocol {tried}");
}
use unicode_width::UnicodeWidthChar;
include!("scalar.inc");
fn scalars() {
    let mut tried = 0;
    for cp in (0..=0x110000).chain([u32::MAX]) {
        blit::compare(cp);
        let expected =
            sanitize_scalar(cp).map_or(0, |(c, w)| c as u32 | (u32::try_from(w).unwrap() << 24));
        assert_eq!(
            expected,
            k::term_raster_scalar(cp).unwrap(),
            "scalar {cp:x}"
        );
        tried += 1;
    }
    println!("scalar {tried}\nblit {tried}");
}
fn main() {
    streaming(1_000_000);
    palette_cases();
    more_cases(1_000_000);
    scalars();
    grapheme();
    limits();
    keyboard(1_000_000);
    texts(1_000_000);
    binary(1_000_000);
    environment(1_000_000);
}

fn grapheme() {
    use unicode_segmentation::UnicodeSegmentation;
    let mut tried = 0;
    let mut seed = Seed(0xff83206);
    let edges = [
        "",
        "a",
        "\r",
        "\n",
        "🇺",
        "👨\u{200d}",
        "क्",
        "\u{301}",
        "\u{1100}",
        "\u{1161}",
        "\u{11a8}",
        "\u{600}",
        "\u{fe0f}",
    ];
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let s = format!(
            "{}a{c}bक्{c}क👩\u{200d}{c}🇬{c}🇺{}",
            seed.pick(&edges),
            seed.pick(&edges)
        );
        let rust = s
            .grapheme_indices(true)
            .map(|(at, g)| u32::try_from(at + g.len()).unwrap())
            .collect::<Vec<_>>();
        let mut ends = [0; 96];
        let n = k::term_measure_boundaries(s.as_bytes(), false, &mut ends).unwrap();
        assert_eq!(rust, &ends[..n as usize], "grapheme U+{:X} {s:?}", c as u32);
        tried += 1;
    }
    println!("grapheme {tried}");
}

mod field {
    use super::k;
    use exact_terminal::measure::cluster_cols;
    use unicode_segmentation::UnicodeSegmentation;
    include!("field.inc");
    use exact_terminal::CellRect;
    #[derive(Default)]
    struct Commands {
        cursor: Option<(usize, usize)>,
        put: Vec<(i32, i32, String, usize)>,
    }
    impl Commands {
        fn put(&mut self, x: i32, y: i32, g: &str, width: usize, _: (), _: CellRect) {
            self.put.push((x, y, g.to_owned(), width))
        }
    }
    struct Painted {
        grid: Commands,
        fields: Vec<FieldHits>,
    }
    struct Context {
        caret: usize,
    }

    struct Motion {
        presented: Option<Presented>,
        companion: Companion,
    }
    struct Presented {
        fields: Vec<Field>,
    }
    struct Field {
        node: u32,
        width: usize,
    }
    struct Companion {
        nodes: std::collections::HashMap<u32, Meta>,
    }
    struct Meta {
        secure: bool,
    }
    enum After {
        Continue,
        At(usize),
    }
    impl Motion {
        fn apply(
            &self,
            text: &str,
            name: &str,
            pos: usize,
            multiline: bool,
        ) -> Result<Option<After>, ()> {
            let node = 1;
            include!("motion.inc")
        }
    }
    fn motion(i: usize, text: &str) {
        let name = [
            "Home",
            "End",
            "ArrowLeft",
            "ArrowRight",
            "ArrowUp",
            "ArrowDown",
            "unknown",
        ][i % 7];
        let multiline = i % 3 != 0;
        let secure = i % 5 == 0;
        let present = i % 11 != 0;
        let pos = i % 19;
        let width = 1 + i % 13;
        let state = Motion {
            presented: present.then_some(Presented {
                fields: vec![Field { node: 1, width }],
            }),
            companion: Companion {
                nodes: std::collections::HashMap::from([(1, Meta { secure })]),
            },
        };
        let want = match state.apply(text, name, pos, multiline).unwrap() {
            None => 1u64 << 32,
            Some(After::Continue) => 2u64 << 32,
            Some(After::At(p)) => p as u64,
        };
        let got = k::term_input_move(
            text.as_bytes(),
            name.as_bytes(),
            pos as u64,
            multiline,
            secure,
            present,
            width as u32,
            &mut vec![0; text.len()],
            &mut vec![0; 2 * (text.len() + 1)],
        )
        .unwrap();
        assert_eq!(got, want, "motion {i} {text:?} {name}");
    }
    fn viewport(i: usize, display: &str, multiline: bool, secure: bool) {
        let rect = CellRect {
            x: 1,
            y: 2,
            w: (i % 13) as i32,
            h: (i % 5) as i32,
        };
        let clip = CellRect {
            x: (i % 4) as i32,
            y: (i % 7) as i32,
            w: (i % 9) as i32,
            h: (i % 11) as i32,
        };
        let focused = i % 5 != 0;
        let showing_placeholder = i % 7 == 0;
        let node_id = 1;
        let ctx = Context { caret: i % 23 };
        let mut out = Painted {
            grid: Commands::default(),
            fields: Vec::new(),
        };
        let style = ();
        include!("viewport.inc");
        let mut stops = vec![0; 3 * (display.len() + 1)];
        let mut draw = vec![0; 4 + 6 * display.len()];
        let n = k::term_paint_layout(
            display.as_bytes(),
            rect.w.max(1) as u32,
            multiline,
            secure,
            showing_placeholder,
            focused,
            ctx.caret as u32,
            &[
                rect.x, rect.y, rect.w, rect.h, clip.x, clip.y, clip.w, clip.h,
            ],
            &mut vec![0; display.len()],
            &mut stops,
            &mut draw,
        )
        .unwrap() as usize;
        let expected = &out.fields[0].stops;
        assert_eq!(n, expected.len(), "viewport {i} {display:?}");
        for (j, &((y, x), index)) in expected.iter().enumerate() {
            assert_eq!(
                (
                    stops[2 * j],
                    stops[2 * j + 1],
                    stops[stops.len() - 1 - j] as usize
                ),
                (y, x, index),
                "viewport {i} {display:?}"
            );
        }
        assert_eq!(
            (draw[0] != 0).then_some((draw[1] as usize, draw[2] as usize)),
            out.grid.cursor,
            "cursor {i} {display:?}"
        );
        assert_eq!(
            draw[3] as usize,
            4 + 6 * out.grid.put.len(),
            "draw {i} {display:?}"
        );
        for (v, (x, y, g, w)) in draw[4..].chunks_exact(6).zip(out.grid.put) {
            let glyph = match v[5] {
                0 => &display[v[2] as usize..v[3] as usize],
                1 => "•",
                3 => " ",
                _ => unreachable!(),
            };
            assert_eq!(
                (v[0], v[1], glyph, v[4] as usize),
                (x, y, g.as_str(), w),
                "glyph {i} {display:?}"
            );
        }
    }

    pub fn compare(i: usize, text: &str) {
        let width = i % 11;
        let multi = i % 2 == 0;
        let secure = i % 3 == 0;
        viewport(i, text, multi, secure);
        motion(i, text);
        let layout = FieldLayout::new(text, width, multi, secure);
        let mut ends = vec![0; text.len()];
        let n = k::term_measure_boundaries(text.as_bytes(), false, &mut ends).unwrap();
        ends.truncate(n as usize);
        let mut start = 0;
        let mut glyphs = vec![];
        let widths = ends
            .iter()
            .map(|&e| {
                let g = &text[start..e as usize];
                start = e as usize;
                glyphs.push(g);
                u8::try_from(k::term_measure_cluster_cols(g.as_bytes()).unwrap()).unwrap()
            })
            .collect::<Vec<_>>();
        let mut out = vec![0; 4 * (ends.len() + 1)];
        assert!(
            k::term_paint_field(
                text.as_bytes(),
                &ends,
                &widths,
                u32::try_from(width).unwrap(),
                multi,
                secure,
                &mut out
            )
            .unwrap(),
            "field {i} {text:?}"
        );
        assert_eq!(layout.0.len(), out.len() / 4, "field {i} {text:?}");
        for (j, (c, t)) in layout.0.iter().zip(out.chunks_exact(4)).enumerate() {
            let glyph = match t[3] {
                0 => glyphs[j],
                1 => "•",
                2 => "",
                3 => " ",
                _ => unreachable!(),
            };
            assert_eq!(
                (c.at, c.width, c.glyph),
                ((t[0] as usize, t[1] as usize), t[2] as usize, glyph),
                "field {i} {text:?} stop {j}"
            );
        }
        let mut spans = vec![0; text.len() * 3];
        ends.resize(text.len(), 0);
        let size = k::term_reload_line(
            text.as_bytes(),
            u32::try_from(width).unwrap(),
            &mut ends,
            &mut spans,
        )
        .unwrap() as usize;
        if width > 0 && !text.is_empty() {
            let g = exact_terminal::render_overlay_grid(
                width,
                exact_terminal::OverlayTone::Info,
                text,
                &[],
                1,
            )
            .unwrap();
            let mut x = 0;
            for t in spans[..size].chunks_exact(3) {
                assert_eq!(
                    g.cell(x, 0).text.as_str(),
                    &text[t[0] as usize..t[1] as usize],
                    "overlay {i} {text:?}"
                );
                x += t[2] as usize;
            }
            for col in x..width {
                assert_eq!(g.cell(col, 0).text.as_str(), " ", "overlay {i} {text:?}");
            }
        } else {
            assert_eq!(size, 0);
        }
    }
}

fn routes(i: usize, text: &str) {
    use exact_engine_api::Reply;
    use exact_terminal::{FixtureHttp, HttpHandler};
    let verb = ["GET", "post", "PoSt", "get", text][i % 5];
    let url = ["/a", "/b", "/A", text][(i / 5) % 4];
    let mut http = FixtureHttp::default();
    let mut data = vec![];
    let mut ends = vec![];
    for (j, (a, b)) in [("GET", "/a"), ("post", "/b"), ("get", "/a"), ("GET", text)]
        .into_iter()
        .enumerate()
    {
        http.on(a, b, u16::try_from(j + 1).unwrap(), text);
        let mut dst = vec![0; a.len()];
        let n = k::term_handlers_text(0, a.as_bytes(), b.as_bytes(), &mut dst).unwrap();
        data.extend_from_slice(&dst[..n as usize]);
        ends.push(u32::try_from(data.len()).unwrap());
        data.extend_from_slice(b.as_bytes());
        ends.push(u32::try_from(data.len()).unwrap());
    }
    let Reply::Response { status, body, .. } = http.fetch(verb, url, None) else {
        unreachable!()
    };
    let entries: Vec<_> = (1..=4)
        .map(|status| k::TermResponse {
            status,
            at: 0,
            size: text.len() as u32,
        })
        .collect();
    let mut out = vec![0; text.len() + url.len() + verb.len() + 40];
    let reply = k::term_handlers_reply(
        verb.as_bytes(),
        url.as_bytes(),
        &data,
        &ends,
        text.as_bytes(),
        &entries,
        &mut out,
    )
    .unwrap();
    assert_eq!(status, (reply >> 32) as u16, "fixture status {i}");
    assert_eq!(status != 404, reply >> 48 != 0, "fixture headers {i}");
    assert_eq!(body, &out[..reply as u32 as usize], "fixture response {i}");
    let id = k::term_handlers_find(verb.as_bytes(), url.as_bytes(), &data, &ends).unwrap();
    assert_eq!(
        if status == 404 { 0 } else { status as u32 },
        id,
        "route {i} {verb:?} {url:?}"
    );
    if status == 404 {
        let mut msg = vec![0; verb.len() + url.len() + 40];
        let n = k::term_handlers_text(3, verb.as_bytes(), url.as_bytes(), &mut msg).unwrap();
        assert_eq!(body, &msg[..n as usize], "refusal {i} {verb:?} {url:?}");
    }
}

#[derive(Default)]
struct Publication {
    shown_at_frame: std::collections::HashMap<u32, u64>,
    slots: Vec<k::TermShown>,
}
struct Visible {
    shown: Vec<u32>,
}
impl Publication {
    fn compare(&mut self, i: usize) {
        let frame_no = i as u64 + 1;
        let painted = Visible {
            shown: (0..i % 17)
                .map(|j| match j % 5 {
                    0 => u32::MAX,
                    1 => 0,
                    _ => ((i * 3 + j * 6) % 29) as u32,
                })
                .collect(),
        };
        include!("publication.inc");
        let mut next = vec![k::TermShown::default(); painted.shown.len() * 2];
        assert!(
            k::term_host_publish(&self.slots, frame_no, &painted.shown, &[], &mut next).unwrap(),
            "publication {i}"
        );
        self.slots = next;
        assert_eq!(
            self.shown_at_frame.len(),
            self.slots.iter().filter(|r| r.used != 0).count(),
            "publication {i}"
        );
        for (&node, &frame) in &self.shown_at_frame {
            let idx = k::term_host_armed(&self.slots, node).unwrap();
            assert_ne!(idx, 0, "publication {i} node {node}");
            let r = self.slots[idx as usize - 1];
            assert_eq!((r.node, r.frame), (node, frame), "publication {i}");
        }
        assert_eq!(
            k::term_host_armed(&self.slots, 77).unwrap(),
            0,
            "publication {i}"
        );
    }
}

mod blit {
    use super::{k, sanitize_scalar};
    use exact_terminal::{cell_flag, CellRect, Rgb, Style, CELL_STRIDE};
    #[derive(Default)]
    struct Grid(Vec<(i32, i32, char, usize, Style)>);
    impl Grid {
        fn put(&mut self, x: i32, y: i32, s: &str, w: usize, style: Style, _: CellRect) {
            self.0.push((x, y, s.chars().next().unwrap(), w, style))
        }
    }
    include!("blit.inc");
    pub fn compare(cp: u32) {
        let mut data = [0u8; 48];
        for (i, row) in data.chunks_exact_mut(12).enumerate() {
            row[..4].copy_from_slice(&cp.wrapping_add(i as u32).to_le_bytes());
            row[4..8].copy_from_slice(&[1, 2, 3, cp as u8]);
            row[8..11].copy_from_slice(&[4, 5, 6]);
        }
        let bytes = &data[..48 - (cp % 13) as usize];
        let rect = CellRect {
            x: 0,
            y: 1,
            w: 2,
            h: 2,
        };
        let visible = CellRect {
            x: (cp % 2) as i32,
            y: (cp % 3) as i32,
            w: (cp % 4) as i32,
            h: (cp % 5) as i32,
        };
        let mut grid = Grid::default();
        blit_cells_raw(&mut grid, rect, visible, 2, 2, bytes);
        let mut dst = [0; 24];
        let n = k::term_raster_cells(
            &[0, 1, 2, 2, visible.x, visible.y, visible.w, visible.h],
            2,
            2,
            bytes,
            &mut dst,
        )
        .unwrap();
        assert_eq!(n as usize, grid.0.len() * 6, "blit {cp:x}");
        for (t, (x, y, c, w, s)) in dst.chunks_exact(6).zip(grid.0) {
            let rgb = |color: Option<Rgb>| {
                color.map_or(0x1000000, |Rgb(r, g, b)| u32::from_be_bytes([0, r, g, b]))
            };
            let flags = s.bold as u32
                | (s.faint as u32) << 1
                | (s.italic as u32) << 2
                | (s.underline as u32) << 3
                | (s.reverse as u32) << 4;
            assert_eq!(
                t,
                [
                    x as u32,
                    y as u32,
                    c as u32 | (w as u32) << 24,
                    rgb(s.fg),
                    rgb(s.bg),
                    flags
                ],
                "blit {cp:x}"
            );
        }
    }
}

include!("clusters.inc");

fn streaming(n: usize) {
    use unicode_segmentation::UnicodeSegmentation;
    let mut seed = Seed(0x3cb8662e1);
    let units = [
        " ",
        " ",
        "  ",
        "a",
        "b",
        "\r",
        "\r\n",
        "\n",
        "ab ",
        "\t",
        "\0",
        "🇬",
        "🇧",
        "界",
        "x\u{301}",
        "\u{301}",
        "👩\u{200d}",
        "💻",
        "क्",
        "क",
        "\u{600}",
        "ᄀ",
        "ᅡ",
        "ᆨ",
        "🌟",
    ];
    let mut compared = 0;
    let mut check = |text: &str, limit: Option<usize>, pre: bool, window: usize, batch: usize| {
        assert!(
            term_chunks(text, false, window).eq(text.grapheme_indices(true)),
            "{text:?}"
        );
        let want = measure::rows(text, limit, pre).collect::<Vec<_>>();
        let got = term_long_rows(text, limit, pre, window, batch).collect::<Vec<_>>();
        assert_eq!(got, want, "{text:?} {limit:?} {pre} {window} {batch}");
        let dims = term_dimensions(got.iter().map(|r| r.2), batch);
        let w = want.iter().map(|r| r.2).max().unwrap_or(0);
        assert_eq!(dims, [w as f32 * COLUMN, want.len() as f32 * ROW, ROW]);
        compared += 1;
    };
    check(
        &format!(
            "a{} \r\n{}",
            "\u{301}".repeat(100_000),
            "abc \t界".repeat(125_000)
        ),
        Some(23),
        false,
        TERM_WINDOW,
        TERM_BATCH,
    );
    for i in 0..n {
        let mut text = String::new();
        for _ in 0..seed.next() % 23 {
            text.push_str(seed.pick(&units));
        }
        let limit = match i % 12 {
            0 => None,
            1 => Some(usize::MAX),
            c => Some(c - 2),
        };
        check(
            &text,
            limit,
            seed.next() % 2 == 1,
            4 + (seed.next() % 10) as usize,
            1 + (seed.next() % 8) as usize,
        );
        let x = ((seed.next() as u64) << 32) | seed.next() as u64;
        let mut totals = [0, x - 1];
        let mut dims = [0.; 3];
        assert!(k::term_measure_totals(&[x], &mut totals, &mut dims).unwrap());
        assert_eq!(dims, [x as f32 * COLUMN, x as f32 * ROW, ROW]);
    }
    println!("stream {compared}");
}
