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
mod pinned_keys {
    pub fn from_file(s: &str) -> String {
        parse(s).remove("X").unwrap_or_default()
    }
    include!(env!("PARSE_ORACLE"));
}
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
include!(env!("REWRITE_ORACLE"));
fn main() {
    let scalars = unicode();
    let mut rng = Rng(42);
    let mut count = 0;
    let mut b = [0; 512];
    for i in 0..1_000_000 {
        let mut s = rng.text(&[
            "X=", "Y=a", "\n", "# X=", "export ", "\r\n", "X = ", "   ", "'", "\"", "\t", "\0",
            "܀", "λ", "\u{3000}", "=", "",
        ]);
        if i % 2 == 0 {
            s.insert_str(0, "export X='value'\n");
        }
        let expected = pinned_keys::from_file(&s);
        let n = k::ha_keys(s.as_bytes(), b"X", b"", &mut b).unwrap();
        assert_eq!(
            expected.as_bytes(),
            &b[..n as usize],
            "seed 42 case {i} {s:?}"
        );
        let secrets = ["", "X", "a", "\n", "export", "λ", "\0"];
        let key = secrets[rng.next() % secrets.len()];
        let expected = harness_terminal::keys::scrub(&s, &[key.into()]);
        let n = k::ha_scrub(s.as_bytes(), key.as_bytes(), &mut b).unwrap();
        assert_eq!(
            expected.as_bytes(),
            &b[..n as usize],
            "seed 42 case {i} {s:?} {key:?}"
        );
        let name = ["X", "Y", "# X", "", "λ"][rng.next() % 5];
        let value = rng.text(&["", "v", " λ ", "=", "\r", "\n", "\0", "a", "'", "\""]);
        let expected = rewrite(&s, name, &value);
        let n = k::ha_write(s.as_bytes(), name.as_bytes(), value.as_bytes(), &mut b).unwrap();
        assert_eq!(
            n as usize,
            expected.len(),
            "seed 42 case {i}: write {s:?} {name:?} {value:?}"
        );
        assert_eq!(
            &b[..n as usize],
            expected.as_bytes(),
            "seed 42 case {i}: write {s:?} {name:?} {value:?}"
        );
        let other = secrets[rng.next() % secrets.len()];
        let list = [key.to_string(), other.to_string()];
        let mut wire = Vec::new();
        for item in &list {
            wire.push(1);
            wire.extend(u32::try_from(item.len()).unwrap().to_le_bytes());
            wire.extend(item.as_bytes());
        }
        let expected = harness_terminal::keys::scrub(&s, &list);
        let mut dst = [0; 4096];
        let mut tmp = [0; 4096];
        let n = k::ha_redactions(s.as_bytes(), &wire, &mut tmp, &mut dst).unwrap();
        assert_eq!(
            n as usize,
            expected.len(),
            "seed 42 case {i}: {s:?} {list:?}"
        );
        assert_eq!(
            &dst[..n as usize],
            expected.as_bytes(),
            "seed 42 case {i}: {s:?} {list:?}"
        );
        count += 1;
    }
    println!("matched {count} generated key files, rewrites, single and sequential redactions and {scalars} Unicode scalars");
}
