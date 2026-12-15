fn main() {
    examples();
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
