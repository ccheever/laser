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
    examples();
    commands();
    history();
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
        for (cols, rows) in [(80, 20), (64, 14), (10, 4)] {
            let v = VimHost::new(Buffer::from_text(s, None), cols, rows).unwrap();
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
    ] {
        for dirty in [true, false] {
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
        b.replace_char(0, 0, if i % 2 == 0 { "a" } else { "b" })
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
