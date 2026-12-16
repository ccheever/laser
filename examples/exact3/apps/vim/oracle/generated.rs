#![allow(dead_code)]
mod k {
    include!(env!("APP_BINDINGS"));
}
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> usize {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as usize
    }
    fn text(&mut self, parts: &[&str]) -> String {
        let mut s = String::new();
        for _ in 0..self.next() % 9 {
            s.push_str(parts[self.next() % parts.len()]);
        }
        s
    }
}
use exact_vim::buffer::Buffer;
fn unicode() -> usize {
    let mut count = 0;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        let cp = u32::from(ch);
        assert_eq!(
            k::base_whitespace(cp).unwrap(),
            ch.is_whitespace(),
            "U+{cp:04X}"
        );
        let mut src = [0; 4];
        let mut dst = [0; 16];
        let input = ch.encode_utf8(&mut src).as_bytes();
        for (upper, expected) in [
            (false, ch.to_lowercase().collect::<String>()),
            (true, ch.to_uppercase().collect::<String>()),
        ] {
            let n = k::base_case(input, upper, &mut dst).unwrap();
            assert_eq!(
                &dst[..usize::try_from(n).unwrap()],
                expected.as_bytes(),
                "U+{cp:04X} upper={upper}"
            );
        }
        count += 1;
    }
    count
}
// Compare the numeric parse, verb and argument split used by execute_ex_command.
// The caller trims the command before dispatch. Invalid numeric input falls
// through to the verb match, including a bare sign or usize overflow.
fn ex(cmd: &str, lines: u32, dirty: bool, i: usize) {
    let cmd = cmd.trim();
    let mut result = [0];
    let actual = k::vim_ex(cmd.as_bytes(), lines, dirty, &mut result)
        .unwrap_or_else(|e| panic!("seed 42 case {i} {cmd:?} lines={lines}: {e:?}"));
    let expected = if cmd.is_empty() {
        (0, 0)
    } else if let Ok(n) = cmd.parse::<usize>() {
        (
            1,
            n.saturating_sub(1).min((lines as usize).saturating_sub(1)),
        )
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
    assert_eq!(
        (actual, result[0] as usize),
        expected,
        "seed 42 case {i} {cmd:?} lines={lines} dirty={dirty}"
    );
}
fn main() {
    let scalars = unicode();
    let mut rng = Rng(42);
    let mut count = 0;
    let mut m = [0; 2576];
    let mut d = [0; 256];
    for i in 0..1_000_000 {
        let s = rng.text(&[
            "a", "\r", "\n", "\r\n", "\x01", "\0", "\t", "é", "界", "λ", "😀", "a\n\nb", "",
        ]);
        let expected = Buffer::from_text(&s, None);
        assert!(
            k::vim_load(s.as_bytes(), &mut m, &mut d).unwrap(),
            "seed 42 case {i} {s:?}"
        );
        let mut p = 0;
        for line in &expected.lines {
            let end = p + line.len();
            assert_eq!(line.as_bytes(), &d[p..end], "seed 42 case {i} {s:?}");
            assert_eq!(d[end], 255, "seed 42 case {i} {s:?}");
            p = end + 1;
        }
        assert_eq!(
            (p, expected.lines.len()),
            (m[0] as usize, m[1] as usize),
            "seed 42 case {i} {s:?}"
        );
        let q = ["", "a", "λ", "\r", "\n", "\0", "😀", "界", "a\n"][rng.next() % 9];
        let mut doc = expected;
        doc.set_search(q);
        let mut hits = [0; 768];
        let v = k::vim_search(&d, m[0], q.as_bytes(), &mut hits).unwrap();
        assert_eq!(
            u32::try_from(v & 0xffffffff).unwrap() as usize,
            doc.search_hits.len(),
            "seed 42 case {i} {s:?} {q:?}"
        );
        for (h, words) in doc.search_hits.iter().zip(hits.chunks_exact(3)) {
            assert_eq!(
                [h.row, h.start, h.end],
                [words[0] as usize, words[1] as usize, words[2] as usize],
                "seed 42 case {i} {s:?} {q:?}"
            );
        }
        let mut cmd = rng.text(&[
            "0",
            "1",
            "42",
            "9999999999",
            "+",
            "-",
            "++",
            "18446744073709551615",
            "18446744073709551616",
            "0000000000000000000000",
            "٣",
            "/",
            ":",
            "\0",
            "\u{a0}",
            "\t",
            " ",
            "e",
            "edit",
            "quit",
            "!",
            "w",
            "q",
            "x",
            "noh",
            "nohlsearch",
            "a.md",
        ]);
        if i % 4 == 0 {
            cmd = format!("+{}{}", rng.next(), rng.next());
        }
        let lines = [0, 1, 2, 10, u32::MAX, u32::try_from(rng.next()).unwrap()][rng.next() % 6];
        ex(&cmd, lines, rng.next() % 2 == 0, i);
        count += 1;
    }
    for byte in 0..=255u8 {
        assert_eq!(k::vim_load(&[byte], &mut m, &mut d).unwrap(), byte < 128);
    }
    println!("matched {count} generated Vim documents, searches and ex commands and {scalars} Unicode scalars");
}
