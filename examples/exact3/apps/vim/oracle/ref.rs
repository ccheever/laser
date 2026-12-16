fn main() {
    use exact_terminal::CallHandler;
    let mut buffer = exact_vim::buffer::Buffer::from_text("ab ab", None);
    assert_eq!(buffer.line(0), "ab ab");
    buffer.set_search("ab");
    assert_eq!(buffer.next_search_hit(0, 0, true), Some((0, 3, 2, 2)));
    let mut host = exact_vim::VimHost::new(buffer, 80, 24).unwrap();
    host.on_resize(12, 5);
    assert_eq!((host.view_cols, host.view_rows), (12, 5));
    assert_eq!(host.cursor_override(), Some((4, 0)));
    host.call("frame", &[]).unwrap();
    assert_eq!(
        host.call("unknown", &[]).unwrap_err(),
        "unknown vim source `unknown`"
    );
    assert!(!host.should_quit());
    for cmd in ["1", "5", "0", "+1"] {
        let mut v = exact_vim::VimHost::new(exact_vim::buffer::Buffer::default(),80,20).unwrap();
        v.process_key(":");
        for ch in cmd.chars() { v.process_key(&ch.to_string()); }
        v.buffer.lines.clear();
        v.process_key("Enter");
        assert_eq!((v.modal.row,v.modal.col,v.message.as_str()), (0,0,"line 1"), "{cmd}");
    }
    public_boundaries();
    file_edges();
    walks();
    scripted();
    cursors();
    extremes();
    ex_ops();
    examples();
    commands();
    history();
    edit_scripts();
    let mut seed = 42u32;
    let mut inputs = vec![
        "",
        "X",
        "αβγ needle 日本語 needle 😀needle",
        "original",
        "a",
    ]
    .into_iter()
    .map(String::from)
    .collect::<Vec<_>>();
    for n in 1..10 {
        inputs.push(
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (97 + ((seed >> 16) % 4) as u8) as char
                })
                .collect(),
        );
    }
    for s in &inputs {
        let result = exact_vim::buffer::Buffer::from_text(s, None).line_char_len(0);
        let bytes = s
            .as_bytes()
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>();
        println!("vim_chars(s: b\"{}\")=={}", bytes, result);
    }
}
use exact_plan::Value;
include!("adapter/wire.rs");
fn esc(s: &str) -> String {
    s.bytes().map(|b| format!("\\x{b:02x}")).collect()
}
fn examples() {
    use exact_vim::{buffer::Buffer, VimHost};
    for s in [
        "one\ntwo\nthree\n",
        "original\r\n",
        "日本語\nαβγ",
        "\n",
        "alpha beta gamma\nsecond line here\nthird line\nfourth line\n",
    ] {
        for op in 1..=12 {
            let mut b = Buffer::from_text(s, None);
            match op {
                1 => b.insert_text(0, 1, "Z"),
                2 => b.insert_newline(0, 1),
                3 => {
                    b.backspace(0, 1);
                }
                4 => b.delete_char(0, 1),
                5 => b.replace_char(0, 1, "Z"),
                6 => b.open_line_below(0),
                7 => b.open_line_above(0),
                8 => {
                    b.yank_range(0, 1, 1, 2, false);
                }
                9 => {
                    b.delete_range(0, 1, 1, 2, false, false);
                }
                10 => {
                    b.register.text = "Z".into();
                    b.paste(0, 1, false);
                }
                _ => {
                    b.insert_text(0, 1, "Z");
                    b.undo(0, 1);
                    if op == 12 {
                        b.redo(0, 1);
                    }
                }
            }
            println!(
                "vim_case(s: b\"{}\", op: {op}, expected: b\"{}\", reg: b\"{}\", dirty: {})",
                esc(s),
                esc(&b.text()),
                esc(&b.register.text),
                b.dirty
            );
        }
        for (cols, rows) in [(80, 20), (64, 14), (10, 4), (9, 3), (1, 2), (0, 0)] {
            let mut v = VimHost::new(Buffer::from_text(s, None), cols, rows).unwrap();
            // Public fields may hold sizes below the constructor's minimum.
            (v.view_cols, v.view_rows) = (cols, rows);
            let mut bytes = vec![];
            encode(&v.build_frame(), &mut bytes);
            let hash = bytes
                .iter()
                .fold(0u32, |h, x| h.wrapping_mul(31).wrapping_add(*x as u32));
            println!(
                "vim_view(s: b\"{}\", cols: {cols}, rows: {rows}, expected: {hash})",
                esc(s)
            );
        }
    }
    for q in ["needle", "日", "", "a", "β"] {
        let s = "αβγ needle 日本語 needle 😀needle";
        let mut b = Buffer::from_text(s, None);
        b.set_search(q);
        let sig = b
            .search_hits
            .iter()
            .fold(0, |v, h| v + h.start * 31 + h.end);
        println!(
            "vim_matches(s: b\"{}\", q: b\"{}\", count: {}, sig: {sig})",
            esc(s),
            esc(q),
            b.search_hits.len()
        );
    }
}
fn commands() {
    use exact_vim::{buffer::Buffer, VimHost};
    let show = |code: u32, s: &str, i: usize, n: usize, expected: &str| {
        println!(
            "vim_msgcase(code: {code},s: b\"{}\",i: {i},n: {n},expected: b\"{}\")",
            esc(s),
            esc(expected)
        );
    };
    let buf = || Buffer::from_text("alpha\nhello\nlast", None);
    let mut b = buf();
    show(6, "", 0, 0, &b.save(None).unwrap_err());
    let p = std::path::Path::new("example.txt");
    show(17, "example.txt", 3, 17, &b.save(Some(p)).unwrap());
    let opened = VimHost::open_file(p, 80, 20).unwrap();
    show(16, "example.txt", 3, 0, &opened.message);
    for (linewise, end) in [(false, 0), (true, 0), (true, 2)] {
        show(
            15,
            "",
            linewise as usize,
            end + 1,
            &b.yank_range(0, 0, end, 1, linewise),
        );
    }
    for cmd in [
        "3",
        "0",
        "100",
        "bogus",
        "q",
        "q!",
        "quit",
        "e",
        "w",
        "nohlsearch",
        "e other.txt",
    ] {
        // Opening a file from a clean buffer reads the disk; only the refusal is K's.
        for dirty in [true, false] {
            if !dirty && cmd.starts_with("e ") {
                continue;
            }
            let mut v = VimHost::new(buf(), 80, 20).unwrap();
            if dirty {
                v.buffer.insert_text(0, 0, "z");
            }
            v.process_key(":");
            for c in cmd.chars() {
                v.process_key(&c.to_string())
            }
            v.process_key("Enter");
            println!(
                "vim_excase(cmd: b\"{cmd}\",dirty: {dirty},row: {},quit: {},expected: b\"{}\")",
                v.modal.row,
                v.quit_requested,
                esc(&v.message)
            );
        }
    }
    for (keys, code, s, i, n) in [
        (vec!["u"], 11, "", 0, 0),
        (vec!["Control+r"], 12, "", 0, 0),
        (vec!["x", "u"], 11, "", 1, 0),
        (vec!["x", "u", "Control+r"], 12, "", 1, 0),
        (vec!["n"], 14, "", 0, 0),
        (vec!["/", "a", "Enter"], 13, "a", 2, 3),
        (vec!["/", "z", "Enter"], 13, "z", 0, 0),
    ] {
        let mut v = VimHost::new(buf(), 80, 20).unwrap();
        for key in keys {
            v.process_key(key)
        }
        show(code, s, i, n, &v.message);
    }
}
fn history() {
    use exact_vim::buffer::Buffer;
    let mut b = Buffer::from_text("x", None);
    for i in 0..257 {
        b.replace_char(0, 0, ["a", "b", "c"][i % 3])
    }
    let mut count = 0;
    while b.undo(0, 0).is_some() {
        count += 1;
    }
    println!(
        "vim_historycase(undo: {count},remaining: b\"{}\",dirty: {})",
        esc(&b.text()),
        b.dirty
    );
}

fn file_edges() {
    use exact_vim::buffer::Buffer;
    use std::path::Path;
    let dir = Path::new("not-a-file");
    std::fs::create_dir_all(dir).unwrap();
    let mut b = Buffer::default();
    b.lines = vec!["a\nb".into(), "λ".into()];
    b.insert_text(1, 1, "!");
    let expected = b.text();
    println!("vim_importcase(expected: b\"{}\")", esc(&expected));
    for (write, error) in [
        (false, Buffer::open_file(dir).unwrap_err()),
        (true, b.save(Some(dir)).unwrap_err()),
    ] {
        let reason = error.split_once(": ").unwrap().1;
        println!(
            "vim_errorcase(write: {write},reason: b\"{}\",expected: b\"{}\")",
            esc(reason),
            esc(&error)
        );
    }
    assert!(b.dirty && b.path.is_none());
    for linewise in [false, true] {
        for after in [false, true] {
            for text in ["", "λ", "A\nB", "\nZ"] {
                let mut b = Buffer::from_text("old\nnext", None);
                b.register.text = text.to_owned();
                b.register.linewise = linewise;
                let (r, c) = b.paste(0, 1, after);
                println!(
                    "vim_pastecase(flags: {},s: b\"{}\",expected: b\"{}\",r: {r},c: {c},dirty: {})",
                    linewise as u32 + 2 * after as u32,
                    esc(text),
                    esc(&b.text()),
                    b.dirty
                );
            }
        }
    }
    for (r, c) in [(0, 2), (1, 0), (0, 0)] {
        let mut b = Buffer::from_text("aλ\nb", None);
        let (row, col) = b.backspace(r, c);
        println!(
            "vim_backcase(r: {r},c: {c},expected: b\"{}\",row: {row},col: {col})",
            esc(&b.text())
        );
    }
}

fn public_boundaries() {
    use exact_vim::buffer::Buffer;
    let mut b = Buffer::from_text("abc\nλx", None);
    for n in [u32::MAX as usize, u32::MAX as usize + 1, usize::MAX] {
        assert_eq!(b.clamp_pos(n, n, false), (1, 1));
        assert_eq!(b.clamp_pos(n, n, true), (1, 2));
    }
    b.lines.clear();
    assert_eq!(b.clamp_pos(7, 7, true), (0, 0));
    // Compare the public Rust panic with a false return at the K boundary.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for op in 1..=12 {
        let mut b = b.clone();
        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
            1 => b.insert_text(0, 0, ""),
            2 => b.insert_newline(0, 0),
            3 => {
                b.backspace(0, 0);
            }
            4 => b.delete_char(0, 0),
            5 => b.replace_char(0, 0, ""),
            6 => b.open_line_below(0),
            7 => b.open_line_above(0),
            8 => {
                b.yank_range(0, 0, 0, 0, false);
            }
            9 => {
                b.delete_range(0, 0, 0, 0, false, false);
            }
            10 => {
                b.paste(0, 0, false);
            }
            11 => {
                b.undo(0, 0);
            }
            _ => {
                b.redo(0, 0);
            }
        }))
        .is_err();
        println!(
            "vim_empty_case(op: {op},panicked: {panicked},rows: {})",
            b.lines.len()
        );
    }
    std::panic::set_hook(hook);
}

// Drive the public host with seeded key walks and record, from Rust, each
// frame with its full camera, the cursor and every scroll decision. The K
// replay rebuilds the same document and calls vim_frame, vim_cursor and vim_top.
fn walks() {
    use exact_terminal::CallHandler;
    use exact_vim::{buffer::Buffer, VimHost};
    let le = |xs: &[usize]| -> String {
        xs.iter()
            .flat_map(|x| (*x as u32).to_le_bytes())
            .map(|b| format!("\\x{b:02x}"))
            .collect()
    };
    let numbered = |n: usize| (1..=n).map(|i| format!("l{i} ab")).collect::<Vec<_>>().join("\n");
    let texts = [
        "alpha beta gamma\nsecond line here\nthird line\nfourth line\n".to_string(),
        "日本語 needle αβγ\nneedle 😀needle\n\nend".to_string(),
        "x".to_string(),
        numbered(12),
        numbered(105),
    ];
    // Chord names as app.ts reads them.
    let keys = [
        "h", "j", "k", "l", "w", "b", "e", "0", "$", "^", "Shift+G", "g", "x", "i", "a", "Shift+A",
        "Shift+I", "o", "Shift+O", "Escape", "Escape", "v", "Shift+V", "d", "c", "y", "p", "Shift+P",
        "u", "Control+r", "r", "Z", "2", "/", "Enter", "n", "Shift+N", "Backspace", "Delete", "Tab",
        "Space", "?", ":", "3", "j", "l", "Control+d", "Control+u", "PageDown", "PageUp",
    ];
    let mut seed = 7u32;
    let mut tops = std::collections::BTreeSet::new();
    for (t, text) in texts.iter().enumerate() {
        // The last three set the public view fields below the minimum the
        // constructor and on_resize allow.
        for (cols, rows) in [(80, 20), (24, 7), (10, 4), (9, 3), (12, 2), (5, 0)] {
            let mut v = VimHost::new(Buffer::from_text(text, None), cols, rows).unwrap();
            (v.view_cols, v.view_rows) = (cols, rows);
            // A fixed scroll down and back up, then a seeded walk.
            let fixed = ["Shift+G", "g", "g", "Shift+G", "k", "PageUp", "k", "g", "g", "Control+d", "j", "v", "j", "Escape", "Shift+V", "k", "Escape"];
            for step in 0..48 + fixed.len() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let key = if step < fixed.len() { fixed[step] } else { keys[(seed >> 16) as usize % keys.len()] };
                let before = v.top_row;
                v.process_key(key);
                tops.insert((before, v.modal.row, v.view_rows, v.top_row));
                let every = if t >= 3 { 16 } else { 8 };
                if step % every != every - 1 {
                    continue;
                }
                state(&v);
            }
        }
    }
    for (before, row, rows, after) in tops {
        println!("vim_top(top: {before},row: {row},rows: {rows})=={after}");
    }
}

fn state(v: &exact_vim::VimHost) {
    use exact_terminal::CallHandler;
    let le = |xs: &[usize]| -> String {
        xs.iter()
            .flat_map(|x| (*x as u32).to_le_bytes())
            .map(|b| format!("\\x{b:02x}"))
            .collect()
    };
        let b = &v.buffer;
        let m = &v.modal;
        let mut bytes = String::new();
        let mut ends = vec![];
        let mut n = 0;
        for line in &b.lines {
            bytes.push_str(&esc(line));
            n += line.len();
            ends.push(n);
        }
        let camera = [
            m.row, m.col, m.anchor_row, m.anchor_col, m.help as usize, v.top_row,
            v.view_cols, v.view_rows, b.lines.len(), b.dirty as usize,
        ];
        let hits: Vec<usize> = b.search_hits.iter().flat_map(|h| [h.row, h.start, h.end]).collect();
        let name = b.path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "[No Name]".into());
        let cursor = v
            .cursor_override()
            .map_or(u64::MAX, |(x, y)| ((x as u64) << 32) | y as u64);
        let mut frame = vec![];
        encode(&v.build_frame(), &mut frame);
        let hash = frame.iter().fold(0u32, |h, x| h.wrapping_mul(31).wrapping_add(*x as u32));
        println!(
            "vim_state(s: b\"{bytes}\",ends: b\"{}\",cam: b\"{}\",hits: b\"{}\",mode: b\"{}\",file: b\"{}\",count: b\"{}\",pending: b\"{}\",cmd: b\"{}\",message: b\"{}\",cursor: 0x{cursor:x},expected: {hash})",
            le(&ends), le(&camera), le(&hits), esc(&m.mode), esc(&name), esc(&m.count),
            esc(&m.pending), esc(&m.cmd), esc(&v.message)
        );
}

// Scripted states the seeded walks rarely reach: search hits, character
// and line selections over an empty line, insert at line end.
fn scripted() {
    use exact_vim::{buffer::Buffer, VimHost};
    let texts = [
        "alpha beta gamma\nsecond line here\nthird line\nfourth line\n",
        "日本語 needle αβγ\nneedle 😀needle\n\nend",
    ];
    let scripts: [(usize, &[&str]); 8] = [
        (0, &["/", "a", "Enter", "|", "n", "|", "j", "|"]),
        (0, &["/", "l", "i", "Enter", "|", "Shift+N", "|"]),
        (1, &["/", "n", "e", "Enter", "|", "j", "|"]),
        (1, &["j", "v", "j", "j", "|", "k", "|", "Escape"]),
        (1, &["l", "l", "v", "j", "h", "|", "o", "|"]),
        (0, &["w", "v", "j", "l", "|", "Escape", "j", "l", "l", "v", "k", "|"]),
        (1, &["Shift+V", "j", "|", "j", "|", "Escape", "Shift+A", "|"]),
        (0, &["$", "a", "|", "Escape", "?", "|"]),
    ];
    for (t, keys) in scripts {
        for (cols, rows) in [(80, 20), (12, 5)] {
            let mut v = VimHost::new(Buffer::from_text(texts[t], None), cols, rows).unwrap();
            for key in keys {
                if *key == "|" {
                    state(&v)
                } else {
                    v.process_key(key)
                }
            }
        }
    }
}

// Cursor placement read from Rust's public host: large gutters, a scroll
// row placed below the cursor through the public fields, and long commands.
fn cursors() {
    use exact_terminal::CallHandler;
    use exact_vim::{buffer::Buffer, VimHost};
    let doc = |n: usize| (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join("\n");
    let le = |xs: [usize; 10]| -> String {
        xs.iter()
            .flat_map(|x| (*x as u32).to_le_bytes())
            .map(|b| format!("\\x{b:02x}"))
            .collect()
    };
    for (lines, cols, rows, keys) in [
        (1000, 80, 20, vec!["Shift+G"]),
        (1000, 10, 4, vec!["Shift+G", "$"]),
        (10000, 12, 6, vec!["l", "l"]),
        (99, 80, 20, vec!["Shift+G"]),
        (100, 80, 20, vec!["Shift+G"]),
        (9, 10, 4, vec![":", "a", "b", "c", "d", "e", "f", "g", "h", "i", "j"]),
        (9, 80, 20, vec!["/", "x", "y"]),
        (9, 80, 20, vec!["?"]),
    ] {
        let mut v = VimHost::new(Buffer::from_text(&doc(lines), None), cols, rows).unwrap();
        for key in keys {
            v.process_key(key)
        }
        let (top, rows) = (v.top_row, v.view_rows);
        for shift in 0..6 {
            // Public fields allow a first visible row past the cursor or
            // far above it, and fewer rows than the constructor allows.
            v.top_row = [top, v.modal.row + 3, 0, 0, 0, 0][shift];
            v.view_rows = [rows, rows, rows, 3, 2, 0][shift];
            let m = &v.modal;
            let camera = [
                m.row, m.col, m.anchor_row, m.anchor_col, m.help as usize, v.top_row,
                v.view_cols, v.view_rows, v.buffer.lines.len(), v.buffer.dirty as usize,
            ];
            let cursor = v
                .cursor_override()
                .map_or(u64::MAX, |(x, y)| ((x as u64) << 32) | y as u64);
            println!(
                "vim_cursorcase(cam: b\"{}\",mode: b\"{}\",cmd: b\"{}\",expected: 0x{cursor:x})",
                le(camera), esc(&m.mode), esc(&m.cmd)
            );
        }
    }
}

// Public fields at the top of the u32 range the adapter accepts (audit F3).
// Rust answers in usize; K must give the same cursor, frame and scroll, and a
// key from such a state must reach the same next state, or panic in both.
fn extremes() {
    use exact_terminal::CallHandler;
    use exact_vim::{buffer::Buffer, VimHost};
    const M: usize = u32::MAX as usize;
    let le = |xs: [usize; 10]| -> String {
        xs.iter()
            .flat_map(|x| (*x as u32).to_le_bytes())
            .map(|b| format!("\\x{b:02x}"))
            .collect()
    };
    let fields = [
        (M, 0, 0, 0, 0),
        (0, M, 0, 0, 0),
        (M, M, M, M, 0),
        (M - 1, M - 1, 0, 0, M - 5),
        (M, 3, 0, 0, M),
        (2, M, 2, 0, 0),
        (M, 0, 0, 0, M - 1),
        (1, M - 2, 1, 0, 0),
        (M, M, 0, 0, M),
        (0, 0, M, M, M),
        (M - 30, 1, 0, 0, M - 40),
    ];
    for (i, &(row, col, arow, acol, top)) in fields.iter().enumerate() {
        for mode in ["normal", "visual", "visual_line", "command"] {
            for (cols, rows) in [(80, 24), (10, 4), (9, 3)] {
                let fresh = || {
                    let mut v = VimHost::new(Buffer::from_text("alpha\nbeta\ngamma", None), cols, rows).unwrap();
                    (v.view_cols, v.view_rows) = (cols, rows);
                    (v.modal.row, v.modal.col, v.modal.anchor_row, v.modal.anchor_col) = (row, col, arow, acol);
                    v.top_row = top;
                    v.modal.mode = mode.into();
                    if mode == "command" {
                        v.modal.cmd = "w".into();
                    }
                    v
                };
                let v = fresh();
                let m = &v.modal;
                let camera = [
                    m.row, m.col, m.anchor_row, m.anchor_col, m.help as usize, v.top_row,
                    v.view_cols, v.view_rows, v.buffer.lines.len(), v.buffer.dirty as usize,
                ];
                let cursor = v.cursor_override().map_or(u64::MAX, |(x, y)| ((x as u64) << 32) | y as u64);
                println!(
                    "vim_cursorcase(cam: b\"{}\",mode: b\"{}\",cmd: b\"{}\",expected: 0x{cursor:x})",
                    le(camera), esc(&m.mode), esc(&m.cmd)
                );
                state(&v);
                let mut r = fresh();
                let before = r.top_row;
                r.on_resize(cols, rows);
                println!("vim_top(top: {before},row: {},rows: {})=={}", r.modal.row, r.view_rows, r.top_row);
                if (cols, rows) != (80, 24) {
                    continue;
                }
                let keys: &[&str] = match i % 3 {
                    0 => &["l", "j", "Escape"],
                    1 => &["k", "h", "x"],
                    _ => &["Shift+G", "$", "i"],
                };
                for key in keys {
                    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let mut k = fresh();
                        k.process_key(key);
                        k
                    }));
                    match outcome {
                        Ok(k) => state(&k),
                        Err(_) => println!("true"),
                    }
                }
            }
        }
    }
}

// vim_ex against execute_ex_command's own parse, verb and argument split:
// the same oracle as generated.rs, on boundary commands, in the K replay.
fn ex_ops() {
    for cmd in [
        "", "1", "3", "4", "5", "0", "+", "+2", "-1", "18446744073709551615", "18446744073709551616",
        "w", "write", "w a", "q", "quit", "q!", "quit!", "wq", "x", "wq a", "e", "edit", "e a",
        "edit  b ", "noh", "nohlsearch", "bogus", "w\u{3000}a", "e\u{a0}a", "q\tz",
        // The bytes on each side of the digits, '/' and ':', are not digits.
        ":", "1:", "12:3", "/", "1/", "9/9",
    ] {
        for (lines, dirty) in [(3u32, false), (3, true), (0, false), (1, true)] {
            let expected = if cmd.is_empty() {
                (0, 0)
            } else if let Ok(n) = cmd.parse::<usize>() {
                (1, n.saturating_sub(1).min((lines as usize).saturating_sub(1)))
            } else {
                let mut parts = cmd.splitn(2, char::is_whitespace);
                let verb = parts.next().unwrap();
                let arg = parts.next().map(str::trim).filter(|s| !s.is_empty());
                let op = match verb {
                    "w" | "write" => 2,
                    "q" | "quit" if dirty => 3,
                    "q" | "quit" | "q!" | "quit!" => 4,
                    "wq" | "x" => 5,
                    "e" | "edit" if arg.is_none() => 6,
                    "e" | "edit" if dirty => 7,
                    "e" | "edit" => 8,
                    "noh" | "nohlsearch" => 9,
                    _ => 10,
                };
                (op, verb.len())
            };
            println!(
                "vim_exop(s: b\"{}\",lines: {lines},dirty: {dirty},op: {},arg: {})",
                esc(cmd), expected.0, expected.1
            );
        }
    }
}

/// Seeded edit, register, undo and redo sequences through the public Buffer.
/// Each op is seven bytes (op, row, col, end row, end col, flag, text
/// length) and the text. After each op the hash takes the returned
/// position where the method returns one, the dirty flag, the register and
/// every line followed by 0xff. Op 13 assigns the public register, op 14
/// assigns or appends a public line, op 15 removes one, op 16 saves and
/// op 17 clears the public lines.
fn edit_scripts() {
    use exact_vim::buffer::{Buffer, Register};
    let texts = ["", "a", "é", "日本", "x\ny", "\n", "ab", "q\n\nr"];
    let starts = [
        "",
        "abc",
        "ab\ncd\nef",
        "é日\n\nxyz",
        "\n\n",
        "a b c\nd",
        "a\r\nb\r\n",
        "x\r",
        "\r\n\r",
    ];
    let mut seed = 0x9e3779b9u32;
    let mut next = |n: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % n
    };
    let saved = std::path::Path::new("script-save.txt");
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    // Directed scripts after the seeded ones: (op, row, col, er, ec, flag,
    // text). Joins, splits and pastes of a lone LF undone and redone, also
    // after a public line edit; history offsets after undoing records of
    // different sizes; multi-line yanks.
    type Step = (u32, u32, u32, u32, u32, u32, &'static str);
    let directed: Vec<(&str, Vec<Step>)> = vec![
        ("ab\ncd", vec![(3, 1, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, "")]),
        ("ab\ncd", vec![(3, 1, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (14, 0, 0, 0, 0, 0, "xyz"), (12, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, "")]),
        ("ab\ncd", vec![(3, 1, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (14, 0, 0, 0, 0, 0, "x"), (12, 0, 0, 0, 0, 0, "")]),
        ("abcd", vec![(2, 0, 2, 0, 0, 0, ""), (14, 0, 0, 0, 0, 0, "日本"), (11, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, "")]),
        ("abcd", vec![(2, 0, 2, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (14, 0, 0, 0, 0, 0, "é"), (12, 0, 0, 0, 0, 0, "")]),
        ("abcd\nefgh", vec![(1, 0, 3, 0, 0, 0, "XY"), (14, 0, 0, 0, 0, 0, "a"), (11, 0, 0, 0, 0, 0, "")]),
        ("x\nabcd\nefgh", vec![(1, 1, 3, 0, 0, 0, "XY"), (14, 1, 0, 0, 0, 0, "a"), (11, 0, 0, 0, 0, 0, "")]),
        ("日本", vec![(1, 0, 1, 0, 0, 0, "X"), (14, 0, 0, 0, 0, 0, "abé"), (11, 0, 0, 0, 0, 0, "")]),
        ("日本", vec![(1, 0, 1, 0, 0, 0, "X"), (14, 0, 0, 0, 0, 0, "abcé"), (11, 0, 0, 0, 0, 0, "")]),
        ("abc", vec![(4, 0, 0, 0, 0, 0, ""), (5, 0, 0, 0, 0, 0, "X"), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, "")]),
        ("abc", vec![(1, 0, 0, 0, 0, 0, "PQ"), (4, 0, 3, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, "")]),
        ("ab", vec![(13, 0, 0, 0, 0, 0, "\n"), (10, 0, 1, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, "")]),
        ("ab", vec![(13, 0, 0, 0, 0, 0, "\nc"), (10, 0, 1, 0, 0, 1, ""), (14, 0, 0, 0, 0, 0, "z"), (11, 0, 0, 0, 0, 0, "")]),
        // Audit F4: undo and redo after a public edit splits a character,
        // then the line is restored and the call repeated.
        ("ab", vec![(1, 0, 1, 0, 0, 0, "Z"), (14, 0, 0, 0, 0, 0, "é"), (11, 0, 0, 0, 0, 0, ""), (14, 0, 0, 0, 0, 0, "aZb"), (11, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, "")]),
        ("a", vec![(1, 0, 1, 0, 0, 0, "b"), (11, 0, 0, 0, 0, 0, ""), (14, 0, 0, 0, 0, 0, "é"), (12, 0, 0, 0, 0, 0, ""), (14, 0, 0, 0, 0, 0, "a"), (12, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, "")]),
        ("ab\ncd", vec![(1, 0, 0, 0, 0, 0, "X"), (1, 1, 0, 0, 0, 0, "Y"), (2, 0, 1, 0, 0, 0, ""), (17, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (14, 0, 0, 0, 0, 0, "Xab"), (14, 1, 0, 0, 0, 0, "Ycd"), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, "")]),
        ("ab\ncd\nef", vec![(3, 1, 0, 0, 0, 0, ""), (3, 1, 0, 0, 0, 0, ""), (15, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, "")]),
        ("ab\ncd\nef", vec![(8, 0, 1, 2, 1, 0, ""), (8, 0, 1, 2, 1, 1, ""), (8, 1, 0, 1, 1, 0, ""), (8, 2, 0, 0, 1, 1, ""), (8, 5, 0, 9, 0, 0, "")]),
        // After Rust's panic the popped entry and its saved text are gone
        // and the entries above it are kept. Every entry is a replacement,
        // so each keeps text of its own size: an undo panics under two redo
        // entries, a redo panics under three and under two, and each kept
        // entry is then applied and undone.
        ("ébcd\n日fgh", vec![(5, 0, 0, 0, 0, 0, "x"), (5, 1, 0, 0, 0, 0, "y"), (5, 1, 2, 0, 0, 0, "z"), (5, 0, 1, 0, 0, 0, "w"), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (14, 1, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (14, 1, 0, 0, 0, 0, "yfgh"), (12, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, "")]),
        ("ébcd\n日fgh", vec![(5, 0, 0, 0, 0, 0, "x"), (5, 1, 0, 0, 0, 0, "y"), (5, 1, 2, 0, 0, 0, "z"), (5, 0, 1, 0, 0, 0, "w"), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (14, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, ""), (14, 0, 0, 0, 0, 0, "ébcd"), (12, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, "")]),
        ("ébcd\n日fgh", vec![(5, 0, 0, 0, 0, 0, "x"), (5, 1, 0, 0, 0, 0, "y"), (5, 1, 2, 0, 0, 0, "z"), (5, 0, 1, 0, 0, 0, "w"), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, ""), (14, 1, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, ""), (14, 1, 0, 0, 0, 0, "日fgh"), (12, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, ""), (12, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, ""), (11, 0, 0, 0, 0, 0, "")]),
    ];
    let mut skipped = 0;
    for script in 0..52 + directed.len() {
        let (start, fixed) = if script < 52 {
            (starts[script % starts.len()], None)
        } else {
            (directed[script - 52].0, Some(&directed[script - 52].1))
        };
        let mut b = Buffer::from_text(start, None);
        let mut ops = vec![];
        let mut hash = 0u32;
        let count = match fixed {
            Some(steps) => steps.len(),
            None if script >= 48 => 700,
            None if script % 8 == 7 => 120,
            None => 40,
        };
        for step in 0..count {
            let (op, row, col, er, ec, flag, text) = match fixed {
                Some(steps) => steps[step],
                None => {
                    let op = 1 + next(17);
                    let rows = b.lines.len() as u32;
                    let row = next(rows + 2);
                    let col = next(6);
                    let er = next(rows + 2);
                    let ec = next(6);
                    let flag = next(4);
                    (op, row, col, er, ec, flag, texts[next(texts.len() as u32) as usize])
                }
            };
            let (r, c, e, f) = (row as usize, col as usize, er as usize, ec as usize);
            // Rust indexes rows recorded before a public line change and can
            // panic on undo. Such an op is left out of the script.
            let mut trial = b.clone();
            let step = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let b = &mut trial;
                let mut out = vec![];
                let pos = |x: (usize, usize), out: &mut Vec<u8>| {
                    out.extend((x.0 as u32).to_le_bytes());
                    out.extend((x.1 as u32).to_le_bytes());
                };
                match op {
                    1 => b.insert_text(r, c, text),
                    2 => b.insert_newline(r, c),
                    3 => pos(b.backspace(r, c), &mut out),
                    4 => b.delete_char(r, c),
                    5 => b.replace_char(r, c, text),
                    6 => b.open_line_below(r),
                    7 => b.open_line_above(r),
                    8 => out.extend(b.yank_range(r, c, e, f, flag & 1 != 0).as_bytes()),
                    9 => pos(b.delete_range(r, c, e, f, flag & 1 != 0, flag & 2 != 0), &mut out),
                    10 => pos(b.paste(r, c, flag & 1 != 0), &mut out),
                    11 | 12 => {
                        let x = if op == 11 { b.undo(r, c) } else { b.redo(r, c) };
                        out.push(x.is_some() as u8);
                        if let Some(x) = x {
                            pos(x, &mut out)
                        }
                    }
                    13 => {
                        b.register = Register {
                            text: text.into(),
                            linewise: flag & 1 != 0,
                        }
                    }
                    14 => {
                        if r < b.lines.len() {
                            b.lines[r] = text.into()
                        } else {
                            b.lines.push(text.into())
                        }
                    }
                    15 => {
                        if r < b.lines.len() && b.lines.len() > 1 {
                            b.lines.remove(r);
                        }
                    }
                    16 => {
                        b.save(Some(saved)).unwrap();
                    }
                    _ => b.lines.clear(),
                }
                out
            }));
            // Op | 0x80 marks a call on which Rust panics. K must refuse it,
            // and the script continues from the state the panic left: undo
            // and redo have popped their entry before apply_delta panics.
            let (mut out, panicked) = match step {
                Ok(out) => (out, 0),
                Err(_) => {
                    skipped += 1;
                    (vec![], 0x80)
                }
            };
            b = trial;
            ops.extend([op as u8 | panicked, row as u8, col as u8, er as u8, ec as u8, flag as u8, text.len() as u8]);
            ops.extend(text.as_bytes());
            out.push(b.dirty as u8);
            out.push(b.register.linewise as u8);
            out.extend((b.register.text.len() as u32).to_le_bytes());
            out.extend(b.register.text.as_bytes());
            for line in &b.lines {
                out.extend(line.as_bytes());
                out.push(255);
            }
            hash = out
                .iter()
                .fold(hash, |h, x| h.wrapping_mul(31).wrapping_add(*x as u32));
        }
        println!(
            "vim_script(text: b\"{}\",ops: b\"{}\",expected: {hash})",
            esc(start),
            ops.iter().map(|x| format!("\\x{x:02x}")).collect::<String>()
        );
    }
    std::fs::remove_file(saved).unwrap();
    std::panic::set_hook(hook);
    eprintln!("edit scripts include {skipped} calls on which Rust panics");
}
