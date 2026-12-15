// Native entry points versus stock exact-plan, including byte-level refusals.
include!("semabi/sem.rs");
use exact_plan::{builder::PlanBuilder, *};
use std::fmt::Write;

struct Generator(u64);
impl Generator {
    fn pick(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % n
    }
    fn part<'a>(&mut self, parts: &[&'a str]) -> &'a str {
        parts[self.pick(parts.len())]
    }
}

fn main() {
    const SEED: u64 = 0x51a7_1ce5_0fff_0123;
    let mut gen = Generator(SEED);
    let mut b = PlanBuilder::new(0, 0);
    let name = b.str("changeable");
    let route = b.route("home", "/", None, false, false);
    let static_id = b.str(STATIC_PAGES);
    let mut p = b.plan().clone();
    let guard = RouteGuardsRow {
        route,
        predicate: Code::default(),
        redirect_to: route,
        slot_name: name,
        resources: name,
        pending_component: name,
        hold_slot: None,
    };
    p.routes[0].pages = static_id;
    let mut text = String::new();
    let mut out = Vec::new();
    let mut result = Vec::new();
    let mut counts = [0usize; 4];
    let mut accepted = [0usize; 4];
    let mut malformed = 0;
    for i in 0..1_000_000 {
        text.clear();
        for j in 0..gen.pick(8) {
            if j > 0 {
                text.push('/');
            }
            text.push_str(gen.part(&[
                "", "a", ".", "..", "...", ".hidden", "font.ttf", "字", "🌲", "-", "http:", "%2e",
                "?", "#", "\\", "foo bar", "é",
            ]));
            if gen.pick(4) == 0 {
                write!(text, "{}", gen.pick(1000000)).unwrap();
            }
        }
        if i % 7 == 0 {
            text.push(char::from((i % 128) as u8));
        }
        if i % 8191 == 0 {
            text.push_str(&"a".repeat(10000));
        }
        let expected = is_portable_asset_path(&text);
        let got = ffi::plan_is_portable_asset_path(text.as_bytes());
        assert_eq!(got.ok(), Some(expected), "path {SEED} {i} {text:?}");
        counts[0] += 1;
        accepted[0] += usize::from(expected);
        text.clear();
        for _ in 0..gen.pick(6) {
            text.push_str(gen.part(&["", " ", "\n", "\t", "\x0c", "\r\n", "  ", "-", "_"]));
            text.push_str(gen.part(&[
                "a",
                "0",
                "--",
                "_",
                "字",
                "é",
                "𝒜",
                "-5",
                "InHERit",
                "default",
                "unset",
                "SERIF",
                "system-ui",
                "revert-layer",
                "math",
                ",",
                "\\",
                "\\\n",
                "\\\r",
                "\\\x0c",
                "\\é",
                "\\ ",
                "\\0",
                "",
            ]));
            if gen.pick(3) == 0 {
                let digits = gen.pick(9);
                write!(text, "\\{:0digits$x}", gen.pick(16)).unwrap();
                text.push_str(gen.part(&[" ", "\r\n", "\x0c", "\t", "", "  "]));
                text.push_str(gen.part(&["0", "1a", "A", "g", "-", ",", ""]));
            }
        }
        if i % 11 == 0 {
            text.push(char::from((i % 128) as u8));
        }
        let expected = is_css_family_name(&text);
        assert_eq!(
            ffi::plan_is_css_family_name(text.as_bytes()).ok(),
            Some(expected),
            "CSS {SEED} {i} {text:?}"
        );
        counts[1] += 1;
        accepted[1] += usize::from(expected);
        if i % 16 == 0 {
            let mut raw = text.as_bytes().to_vec();
            raw.push(128 + gen.pick(128) as u8);
            assert!(std::str::from_utf8(&raw).is_err());
            assert_eq!(
                ffi::plan_is_portable_asset_path(&raw).ok(),
                Some(false),
                "path {raw:?}"
            );
            assert_eq!(
                ffi::plan_is_css_family_name(&raw).ok(),
                Some(false),
                "CSS {raw:?}"
            );
            malformed += 1;
        }
        text.clear();
        for j in 0..gen.pick(10) {
            if j > 0 {
                text.push(',');
            }
            text.push_str(gen.part(&["", "+", "-", "0", "00", " ", "\n", "++", ""]));
            match gen.pick(4) {
                0 => write!(text, "{}", gen.pick(1 << 32)).unwrap(),
                1 => write!(text, "{}", 4_294_967_290usize + gen.pick(12)).unwrap(),
                _ => text.push_str(gen.part(&[
                    "",
                    "0",
                    "1",
                    "9",
                    "2147483648",
                    "4294967295",
                    "4294967296",
                    ",",
                    "é",
                    "1 ",
                    ".0",
                    "999999999999999999999999",
                ])),
            }
        }
        p.strings.set(name.0 as usize, &text);
        let expected = p.route_guard_resources(&guard);
        result.resize(text.len(), 0);
        let n = ffi::plan_semantics_lookup(
            &[],
            &[],
            text.as_bytes(),
            &[],
            8,
            0,
            0,
            0,
            &mut result,
            &mut [],
        )
        .unwrap_or_else(|e| panic!("route {i} {text:?} {e:?}")) as usize;
        assert!(
            n <= result.len()
                && result[..n]
                    .iter()
                    .copied()
                    .eq(expected.iter().copied().map(u64::from)),
            "route {SEED} {i} {text:?} {expected:?} {n}"
        );
        counts[2] += 1;
        accepted[2] += usize::from(!expected.is_empty());
        // Include non-string items, malformed tags, extra bytes, short
        // bodies, empty lists, nested values and broken UTF-8.
        let mut data = vec![6, 0, 0, 0, 0];
        let items = gen.pick(6);
        data[1] = u8::try_from(items).unwrap();
        for _ in 0..items {
            let s = gen.part(&[
                "",
                "a",
                "é",
                "𐀀",
                "\n",
                "\0",
                "/",
                "a/b",
                "../",
                "a very long page name",
            ]);
            data.push(2);
            data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
            data.extend(s.as_bytes());
        }
        match i % 8 {
            0 => data[0] = (i / 8 % 256) as u8,
            1 => {
                data.truncate(gen.pick(data.len()));
            }
            2 => data.push(3),
            3 if items > 0 => data[5] = (i / 8 % 256) as u8,
            4 if items > 0 => {
                data[5] = 6;
                data[6..10].fill(0);
            }
            5 if data.len() > 10 => data[10] = 255,
            _ => {}
        }
        p.routes[0].pages_args = Bytes {
            offset: 0,
            len: u32::try_from(data.len()).unwrap(),
        };
        p.data = data.into();
        let expected = p.route_static_pages(&p.routes[0]);
        result.resize(p.data.len(), 0);
        out.resize(p.data.len(), 0);
        let n = ffi::plan_semantics_lookup(
            &[],
            &[],
            STATIC_PAGES.as_bytes(),
            &p.data,
            9,
            0,
            0,
            0,
            &mut result,
            &mut out,
        )
        .unwrap_or_else(|e| panic!("pages {i} {:?} {e:?}", p.data));
        let agree = match &expected {
            None => n == u32::MAX,
            Some(pages) => {
                pages.len() == n as usize
                    && pages.iter().zip(&result).all(|(s, &v)| {
                        let at = (v & 0xffffffff) as usize;
                        out.get(at..at + (v >> 32) as usize) == Some(s.as_bytes())
                    })
            }
        };
        assert!(agree, "pages {SEED} {i} {:?} {expected:?} {n}", p.data);
        counts[3] += 1;
        accepted[3] += usize::from(expected.is_some());
    }
    println!("{{\"seed\":{SEED},\"cases\":{counts:?},\"positive\":{accepted:?},\"additional_invalid_utf8_each\":{malformed}}}");
}
