// One deterministic stream. Every round exercises the parsers on new
// compositions. The baseline comes from the original crate bodies.
use super::*;
use exact_core::scene_delta::StringProperty;
use std::fmt::Write;
const SEED: u64 = 0x1d03a554923b78d;
struct Gen(u64);
impl Gen {
    fn word(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.word() as usize % xs.len()]
    }
    fn number(&mut self) -> String {
        let sign = self.pick(&["", "+", "-", "\t", "\u{a0}-"]);
        let tail = self.pick(&["", " ", "e-8", "E+2", "e309", "e-400", "e", ".", "0", "\0"]);
        match self.word() % 5 {
            0 => self
                .pick(&[
                    "any",
                    "Any",
                    "NaN",
                    "-0",
                    "0",
                    "inf",
                    "",
                    "-3",
                    "+1.1",
                    "5e-324",
                    "3.4028235e+38",
                ])
                .to_string(),
            1 => format!("{sign}{}{tail}", self.word()),
            _ => format!(
                "{sign}{}.{:03}{tail}",
                self.word() % 120,
                self.word() % 1000
            ),
        }
    }
}

fn keyboard(text: &str) {
    let mut dst = [0; 5];
    let status = k::ce_parse_keyboard_event(text.as_bytes(), &mut dst).unwrap();
    let Some((key, exact_plan::Value::Record(row))) = fields::parse_keyboard_event(text) else {
        assert_eq!(status, 2, "{text:?}");
        return;
    };
    assert_eq!(status, 0, "{text:?}");
    let [a, b, c, d, f] = dst;
    assert_eq!(key, &text[a as usize..(a + b) as usize], "{text:?}");
    assert_eq!(
        row[5].as_str().unwrap(),
        &text[c as usize..(c + d) as usize],
        "{text:?}"
    );
    for (bit, i) in [1, 2, 3, 4, 6, 7].into_iter().enumerate() {
        assert_eq!(row[i].as_bool(), Some((f >> bit) & 1 == 1), "{text:?}");
    }
}

fn window(text: &str) {
    let mut row = [0; 4];
    let rc = k::ce_windowed_children(4, 31, u32::MAX, 8, text.as_bytes(), &mut row).unwrap();
    match fields::window(text) {
        Some((node, list, Err(x))) => assert_eq!(
            (rc, row),
            (0, [node.into(), list.into(), 1, x as u64]),
            "{text:?}"
        ),
        Some((_, _, Ok(x))) => {
            assert_eq!((rc, row[2]), (0, 0), "{text:?}");
            assert_eq!(x, &text[row[3] as usize..], "{text:?}");
        }
        None => assert_eq!(rc, 5, "{text:?}"),
    }
}

fn md(input: &str, w: &mut Vec<u32>, out: &mut Vec<u8>) {
    let expected = fields::markdown_text(input);
    if input.len()>64 {
        assert_eq!(paged_text(input),expected,"small Markdown loans {input:?}");
    }
    loop {
        let got = k::ce_markdown_text(input.as_bytes(), w, out)
            .unwrap_or_else(|e| panic!("{input:?}: {e:?}"));
        if got == -1 {
            w.resize((w.len() * 2).max(w[0] as usize), 0);
        } else if got == -3 {
            out.resize(out.len() * 2, 0);
        } else {
            assert_eq!(got, expected.len() as i64, "{input:?}");
            assert_eq!(&out[..got as usize], expected.as_bytes(), "{input:?}");
            return;
        }
    }
}

fn xst(data: &[u8]) {
    let mut index = vec![0; 1 + data.len() / 38];
    let rc = k::ce_site_read(data, b"abc", &mut index).unwrap();
    let paged = paged::read(data, b"abc");
    assert_eq!(paged.as_ref().err().copied().unwrap_or(0),rc,"paged XST {data:?}");
    match site_impl::DevelopmentSites::read(data, b"abc") {
        Err(e) => {
            assert!(matches!(rc, 2 | 3), "{data:?} status {rc}");
            let mut dst = [0; 96];
            let n = k::ce_site_error(rc, &mut dst).unwrap();
            assert_eq!(&dst[..n as usize], e.as_bytes(), "{data:?}");
        }
        Ok(mut map) => {
            assert_eq!(rc, 0, "{data:?}");
            let mut paged = paged.unwrap();
            let mut files = vec![0; index.len()];
            for id in [2, 0, u32::MAX, 1, 2] {
                let mut row = [0; 4];
                let status = k::ce_site_node(data, &index, id, &mut files, &mut row).unwrap();
                assert_eq!(paged.lookup(data,id), (status==0).then_some(row));
                if let Some(site) = map.node_site(id) {
                    let s = site.source;
                    assert_eq!((status, row), (0, [id, s.file, s.start, s.end]), "{data:?}");
                } else {
                    assert_eq!(status, 5, "{data:?}");
                }
            }
            let paths = map.sources();
            assert_eq!(paged.sources(data),paths);
            assert_eq!(files[0] as usize, paths.len(), "{data:?}");
            for (i, path) in paths.iter().enumerate() {
                let span = k::ce_site_sources(data, &files, i as u32).unwrap();
                let a = (span >> 32) as usize;
                assert_eq!(
                    &data[a..a + span as u32 as usize],
                    path.as_bytes(),
                    "{data:?}"
                );
            }
        }
    }
}

fn date_time(g: &mut Gen) {
    for kind in [3, 4] {
        let text = if kind == 3 {
            format!(
                "{:04}-{:02}-{:02}",
                g.word() % 10002,
                g.word() % 15,
                g.word() % 34
            )
        } else {
            format!("{:02}:{:02}", g.word() % 28, g.word() % 64)
        };
        let tail = g.pick(&["", "", ":00", "Z", " ", "\r", "x"]);
        let other = format!("{text}{tail}");
        let parse = |s: &str| {
            if kind == 3 {
                exact_stdlib::time::iso_day(s).map(|d| d as f32)
            } else {
                exact_core_plan::clock_minutes(s).map(f32::from)
            }
        };
        let (a, b) = (parse(&text), parse(&other));
        let mut row = [0; 5];
        let status = k::ce_form_control_row(
            kind,
            1,
            2,
            3,
            4,
            5,
            false,
            b"",
            text.as_bytes(),
            other.as_bytes(),
            b"",
            &[],
            &mut [0; 2],
            &mut row,
        )
        .unwrap();
        let flags = (a.is_some() as u32) * 8 + (b.is_some() as u32) * 16;
        if flags == 0 {
            assert_eq!(status, 5, "{kind} {text:?} {other:?}");
        } else {
            assert_eq!(
                (status, row),
                (
                    0,
                    [
                        flags,
                        0,
                        a.unwrap_or_default().to_bits(),
                        b.unwrap_or_default().to_bits(),
                        0
                    ]
                ),
                "{kind} {text:?} {other:?}"
            );
        }
    }
}

fn columns(g: &mut Gen, i: u64) {
    let (low, high, step, value) = (g.number(), g.number(), g.number(), g.number());
    let scheme = g.pick(&[
        "http", "hTTps", "file+1", "../..", "α", "z:", "", "a/b", "f.9", "a_b",
    ]);
    let sep = g.pick(&[":", "://", "/", "", "\0"]);
    let src = format!("{scheme}{sep}{:x}", g.word());
    let text = g.pick(&[
        "",
        "lazy",
        "LAZY",
        "MaRkDown",
        "top",
        "left bottom",
        "end start",
        "top top",
        "disabled",
        "clear-glass",
        "gray",
        "placeholder",
        "💡",
        "\0",
    ]);
    let suffix = g.pick(&["", "", " left", "\t", "\u{2002}", "x"]);
    let word = format!("{text}{suffix}");
    let scalar = char::from_u32(i as u32).unwrap_or('\0').to_string();
    let row = node(
        &[(StringProperty::Value, &value)],
        &[
            (PropId::Min, &low),
            (PropId::Max, &high),
            (PropId::Step, &step),
            (PropId::Src, &src),
            (PropId::AccessibilityKeyShortcuts, &scalar),
            (PropId::NavigationSplit, &word),
            (PropId::Loading, &word),
            (PropId::Markup, &word),
            (PropId::ButtonStyle, &word),
            (PropId::SafeAreaExtend, &word),
            (PropId::NativeViewModuleName, &word),
            (PropId::NativeViewProps, &src),
        ],
    );
    let p = &row.properties;
    let (a, b, c) = fields::range_bounds_from_props(p);
    let mut bounds = [0; 3];
    assert_eq!(
        k::ce_range_bounds_from_props(
            low.as_bytes(),
            high.as_bytes(),
            step.as_bytes(),
            fields_zero::range(),
            0,
            0,
            0,
            &mut bounds
        )
        .unwrap(),
        0
    );
    assert_eq!(
        bounds,
        [a.to_bits(), b.to_bits(), c.unwrap_or_default().to_bits()],
        "{low:?} {high:?} {step:?}"
    );
    let (raw,shown) = fields::range_input(p);
    let got = k::ce_sanitize_range_value(bounds[0],bounds[1],bounds[2],raw.to_bits()).unwrap();
    assert!(got==shown.to_bits() || (shown.is_nan() && f64::from_bits(got).is_nan()),
            "sanitize {low:?} {high:?} {step:?} {value:?}: {got:x} vs {:x}",shown.to_bits());
    let mut form = [0;5];
    let mut state = [0;2];
    assert_eq!(k::ce_form_control_row(5,1,2,3,4,5,false,b"",low.as_bytes(),
        high.as_bytes(),value.as_bytes(),&bounds,&mut state,&mut form).unwrap(),0);
    let mut expected = [4,(shown as f32).to_bits(),(a as f32).to_bits(),
                        (b as f32).to_bits(),(c.unwrap_or_default() as f32).to_bits()];
    if shown.is_nan() && f32::from_bits(form[1]).is_nan() { expected[1]=form[1]; }
    assert_eq!(form,expected,"range form {low:?} {high:?} {step:?} {value:?}");
    let span=(b-a).max(0.0);
    let expected_state=if span>0.0 {
        [32,(((shown-a)/span).clamp(0.,1.)*1e6+0.5) as u32]
    } else { [0,0] };
    assert_eq!(state,expected_state,"range state {low:?} {high:?} {step:?} {value:?}");
    // An independent sub-nanosecond step exposes rounding precision.
    let fine = (i.wrapping_mul(0x9e3779b97f4a7c15) >> 11) as f64 / (1u64 << 53) as f64;
    let expected = fields::sanitize_range_value(0.,1.,Some(1e-10),fine);
    assert_eq!(k::ce_sanitize_range_value(0,1f64.to_bits(),1e-10f64.to_bits(),
        fine.to_bits()).unwrap(),expected.to_bits(),"fine range {fine:?}");
    assert_eq!(
        k::ce_progress_valued_state(true, value.as_bytes(), high.as_bytes()).unwrap(),
        fields::progress_valued_state(p).unwrap().unwrap() as i64,
        "{value:?} {high:?}"
    );
    assert_eq!(
        k::ce_video_props(true, b"video", src.as_bytes(), 0).unwrap(),
        fields::video_props(p).unwrap().flags as i64,
        "{src:?}"
    );
    assert_eq!(
        k::ce_shortcut_prop(scalar.as_bytes()).unwrap(),
        fields::shortcut_prop(p).is_some(),
        "{scalar:?}"
    );
    let bytes = word.as_bytes();
    assert_eq!(
        k::ce_is_split_placeholder(bytes).unwrap(),
        helpers::is_split_placeholder(&row),
        "{word:?}"
    );
    assert_eq!(
        k::ce_navigates(false, false, bytes).unwrap(),
        helpers::navigates(&row),
        "{word:?}"
    );
    assert_eq!(
        k::ce_image_edges(false, bytes).unwrap(),
        fields::image_edges(&row).unwrap(),
        "{word:?}"
    );
    assert_eq!(
        k::ce_button_policy(true, bytes, false).unwrap(),
        fields::button_policy(p),
        "{word:?}"
    );
    assert_eq!(
        k::ce_image_is_lazy(bytes).unwrap(),
        fields::image_is_lazy(p),
        "{word:?}"
    );
    assert_eq!(
        k::ce_markdown(bytes).unwrap(),
        fields::markdown(p),
        "{word:?}"
    );
    let mut dst = [0; 128];
    let len = k::ce_native_view_payload(bytes, src.as_bytes(), true, &mut dst).unwrap();
    assert_eq!(
        &dst[..len as usize],
        fields::native_view_payload(p)
            .unwrap_or_default()
            .as_bytes(),
        "{word:?} {src:?}"
    );
}

fn grid_zeros() {
    for r in [0u32, 1<<31] {
        for c in [0u32, 1<<31] {
            let (mode,gap) = fields::spacing(3,0,r,c,-1.,true);
            let mut row = [0;9];
            assert_eq!(k::ce_material_row(1,b"",b"",false,3,(-1f64).to_bits(),3,
                0,10|fields_zero::grid(),r,c,0,&[],&mut row).unwrap(),0);
            assert_eq!((row[2],row[3]),(mode,gap.to_bits()),"grid {r} {c}");
        }
    }
}

pub fn run(count: u64) {
    grid_zeros();
    let mut g = Gen(SEED);
    let mut completed = 0;
    let mut tags = [false; 256];
    let mut scratch = vec![0; 65536];
    let mut dst = vec![0; 256];
    for i in 0..count {
        let mut chord = String::new();
        for _ in 0..g.word() % 6 {
            chord.push_str(g.pick(&["Shift+", "Control+", "Meta+", "Alt+", "Ctrl+", "+"]));
        }
        chord.push_str(g.pick(&["", "ß", "+", "\0", "X", "Enter", "🦋"]));
        if g.word() & 1 == 1 {
            write!(
                chord,
                "\n{}{}",
                g.pick(&["KeyA", "Digit1", "!", "", "F_", "\u{7f}"]),
                g.pick(&[
                    "\ntrue",
                    "\ntrue\nfalse",
                    "\nfalse\ntrue",
                    "\nTrue",
                    "",
                    "\nfalse\n"
                ])
            )
            .unwrap();
        }
        keyboard(&chord);
        use exact_plan::Opcode;
        let tag = i as u8;
        tags[tag as usize] = true;
        let mut code = i.wrapping_mul(0x435f9411582eb293).to_le_bytes();
        code[0] = if i % 3 == 0 { tag } else { Opcode::Str as u8 };
        code[5] = if i % 7 == 0 {
            tag
        } else {
            Opcode::Return as u8
        };
        let expr = &code[..if i % 2 == 0 { 6 } else { (i / 2 % 9) as usize }];
        let literal = exact_core_plan::direct(expr, Opcode::Str);
        let token = k::ce_fields_binding(
            true,
            false,
            1,
            1,
            2,
            3,
            4,
            expr,
            Opcode::Str as u8,
            Opcode::Return as u8,
        )
        .unwrap();
        assert_eq!(
            token,
            literal.map_or(1u64 << 32, |x| (5u64 << 32) | u64::from(x)),
            "{expr:?}"
        );
        let shortcut = format!(
            "{chord}{}{}+{}",
            [" ", "\t", "\u{2003}", ""][i as usize % 4],
            ["cmd", "COMMAND", "meta", "control", "cmd+"][i as usize % 5],
            [",", "Comma", "comma", "", "a", " ,", "COMMA"][i as usize % 7]
        );
        let settings = exact_core_plan::native_tables::appkit_settings_shortcut(&shortcut);
        assert_eq!(
            k::ce_target_prop(true, false, false, shortcut.as_bytes()).unwrap(),
            if settings { 2 } else { 0 },
            "{shortcut:?}"
        );
        let prefix = g.pick(&["gap/", "gap/", "row/", "gap", "/", ""]);
        let key = match g.word() % 5 {
            0 => format!("{prefix}{}0", g.word()),
            1 => format!("{prefix}+{}", g.word()),
            2 => format!("{prefix}{chord}"),
            _ => format!("{prefix}{}", g.word()),
        };
        window(&key);
        let bits = g.word();
        let mut out = [0; 64];
        let mut shown = [0; 3];
        let n = k::ce_carried(&[0, 3, bits], b"", &mut shown, &mut out).unwrap();
        assert_eq!(
            &out[..n as usize],
            format!("{:?}", f64::from_bits(bits)).as_bytes(),
            "{bits}"
        );
        let mut doc = String::new();
        for _ in 0..g.word() % 8 {
            doc.push_str(g.pick(&[
                "*",
                "**",
                "_",
                "~",
                "[",
                "]",
                "(",
                ")",
                "[x](y)",
                "\x60",
                "\x60\x60 ",
                "\n",
                "\r\n",
                "> ",
                "# ",
                "- ",
                "\0",
                "ab",
                "中",
                "\\",
                "[^b]",
                "https://a.b/",
                " ",
                "\t",
                "🚏",
            ]));
        }
        md(&doc, &mut scratch, &mut dst);
        let mut body = Vec::new();
        for j in 0..g.word() % 5 {
            let kind = match g.word() % 5 {
                0 => i as u8,
                1 => (g.word() % 9) as u8,
                _ => 0,
            };
            let random = g.word();
            let id = *g.pick(&[0, 1, 2, j, random, u32::MAX as u64]);
            let path = *g.pick(&[
                b"".as_slice(),
                b".",
                b"..",
                b"a/b",
                b"a\\b",
                b"a/../x",
                b"\xff",
                b"\0",
                b"k",
                "例".as_bytes(),
            ]);
            body.extend(entry(kind, id, path, [j as u32, 10, 1, 1, 1, 3]));
        }
        if g.word() % 7 == 0 {
            body.extend([9; 33]);
        }
        if !body.is_empty() && g.word() % 6 == 0 {
            let pos = g.word() as usize % body.len();
            body[pos] = i as u8;
        }
        let mut data = table(&body);
        match g.word() % 10 {
            0 => data[4] ^= 1,
            1 => data[0] ^= 1,
            2 => data.truncate(g.word() as usize % data.len()),
            3 => *data.last_mut().unwrap() ^= 1,
            _ => {}
        }
        xst(&data);
        date_time(&mut g);
        columns(&mut g, i);
        completed += 1;
        if i % 10000 == 9999 {
            eprintln!("generated {}", i + 1);
        }
    }
    for doc in [
        "[".repeat(2000),
        "*".repeat(2000),
        "\x60".repeat(2000),
        "> ".repeat(1000),
        "é text\n".repeat(8500),
    ] {
        md(&doc, &mut scratch, &mut dst);
    }
    let mut scalars = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let s = c.to_string();
        assert_eq!(
            k::ce_shortcut_prop(s.as_bytes()).unwrap(),
            !c.is_whitespace(),
            "{c:?}"
        );
        scalars += 1;
    }
    println!("seed\t{SEED}");
    println!("unicode\t{scalars}");
    println!("rounds\t{completed}");
    println!("opcode_tags\t{}", tags.iter().filter(|&&t| t).count());
    for tag in 0..=255 {
        xst(&table(&entry(tag, u64::MAX, b"p", [0, 1, 1, 1, 1, 1])));
    }
    for n in [0, 1, 55, 56, 63, 64, 65, 127, 128, 129, 16385] {
        let plan = vec![21; n];
        let mut data = b"XST\x01".to_vec();
        data.extend(site_impl::digest(&plan));
        data.extend(entry(0,1,&vec![b'a'; n+1], [1,2,1,1,1,2]));
        data.extend(site_impl::digest(&data));
        let mut paged = paged::read(&data,&plan).unwrap();
        assert_eq!(paged.lookup(&data,1), Some([1,0,1,2]));
        assert_eq!(paged.sources(&data),vec!["a".repeat(n+1)]);
    }
    scaling();
}

fn scaling() {
    let ord = helpers::order();
    for n in [500, 1000, 2000, 4000, 8000, 16000] {
        let mut body = Vec::new();
        let mut rows = Vec::new();
        for i in (0..n as u64).rev() {
            body.extend(entry(0, i, b"path", [0, 1, 1, 1, 1, 1]));
            rows.push(exact_scene::Removal::new(i, ord[0]));
        }
        let data = table(&body);
        let mut index = vec![0; n + 1];
        let start = Instant::now();
        black_box(site_impl::DevelopmentSites::read(&data, b"abc").unwrap());
        let rust = start.elapsed();
        let start = Instant::now();
        assert_eq!(k::ce_site_read(&data, b"abc", &mut index).unwrap(), 0);
        let laser = start.elapsed();
        assert_eq!(index[0], n as u32);
        for (i, &pos) in index[1..].iter().enumerate() {
            assert_eq!(
                u64::from_le_bytes(data[pos as usize + 1..][..8].try_into().unwrap()),
                i as u64
            );
        }
        println!("read\t{n}\t{}\t{}", rust.as_nanos(), laser.as_nanos());
        let (mut tables, mut keys): (Vec<_>, Vec<_>) =
            rows.iter().map(|r| (r.table, r.key)).unzip();
        let start = Instant::now();
        helpers::sort_removals(&mut rows);
        let rust = start.elapsed();
        let start = Instant::now();
        assert_eq!(
            k::ce_sort_removals(&ord, &mut tables, &mut keys).unwrap(),
            0
        );
        let laser = start.elapsed();
        for (i, r) in rows.iter().enumerate() {
            assert_eq!((tables[i], keys[i]), (r.table, r.key));
        }
        println!("sort\t{n}\t{}\t{}", rust.as_nanos(), laser.as_nanos());
    }

    // Stable ties across pages, equal keys on different unknown tables,
    // and all eight bytes varying on random keys.
    for n in [1, 2, 3, 31, 257, 1_000, 10_000, 100_000] {
        let mut state = 0x6d5a3b91981eu64;
        let mut rows = Vec::new();
        for i in 0..n {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let (table, key) = if i % 4 == 0 {
                (u32::MAX - (i % 7), 5)
            } else {
                (ord[(state >> 32) as usize % ord.len()], state)
            };
            rows.push(exact_scene::Removal::new(key, table));
        }
        let (mut t, mut k): (Vec<_>,Vec<_>) = rows.iter().map(|r| (r.table, r.key)).unzip();
        let (mut paged_t, mut paged_k) = (t.clone(), k.clone());
        let start = Instant::now();
        helpers::sort_removals(&mut rows);
        let rust = start.elapsed();
        let start = Instant::now();
        assert_eq!(k::ce_sort_removals(&ord, &mut t, &mut k).unwrap(), 0);
        let laser = start.elapsed();
        super::fields_sort(&ord, &mut paged_t, &mut paged_k, if n<32 {1} else {137});
        for (i,r) in rows.iter().enumerate() {
            assert_eq!((t[i], k[i]), (r.table, r.key));
            assert_eq!((paged_t[i], paged_k[i]), (r.table, r.key));
        }
        println!("random_sort\t{n}\t{}\t{}", rust.as_nanos(), laser.as_nanos());
    }
}
