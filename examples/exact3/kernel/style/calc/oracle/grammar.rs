use exact_kernel_style::style::calc::{ks_observe as q, ContainerUnit};
use laser_style as k;
struct Gen(u64);
impl Gen {
    fn roll(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % n
    }
    fn one(&mut self, s: &[&'static str]) -> &'static str {
        s[self.roll(s.len())]
    }
    fn node(&mut self, d: usize, b: &mut Vec<u8>) {
        let tag = if d == 0 { self.roll(2) } else { self.roll(9) };
        b.push(tag as u8);
        match tag {
            0 => {
                b.extend(self.0.to_le_bytes());
                let u = self.roll(21);
                b.push(if u == 19 { 128 } else { u as u8 });
            }
            1 => {
                let v = self.roll(41) as u8;
                b.push(v);
                if (8..=13).contains(&v) {
                    b.extend([self.roll(256) as u8, self.roll(256) as u8])
                }
            }
            4 | 5 => self.node(d - 1, b),
            8 => {
                for _ in 0..3 {
                    let flag = self.roll(2) as u8;
                    b.push(flag);
                    if flag == 1 {
                        self.node(d - 1, b)
                    }
                }
            }
            _ => {
                let n = self.roll(4);
                b.push(n as u8);
                for _ in 0..n {
                    self.node(d - 1, b)
                }
            }
        }
    }
}
fn main() {
    let mut g = Gen(497053);
    let mut yes = [0; 21];
    let n = 1_000_000;
    let mut b = vec![];
    let mut dst = vec![0; 128];
    for i in 0..n {
        let mut text = format!(
            "{}{}{}{}{}",
            g.one(&["", "+", "-", "--"]),
            g.roll(100000000),
            g.one(&[".00", ".", "e", "E-", "e+", "e++", ""]),
            g.roll(800),
            g.one(&["em", "px", "%", "", ",", "\r\n"])
        )
        .into_bytes();
        if i % 5 == 0 {
            text.insert(g.roll(text.len() + 1), i as u8)
        }
        if i % 7 == 0 {
            text.truncate(g.roll(text.len() + 1))
        }
        if i % 8192 == 0 {
            text = vec![b'9'; 4096]
        }
        let expected = std::str::from_utf8(&text)
            .ok()
            .and_then(q::number)
            .map(|(v, p)| (v.to_bits(), p));
        let mut result = [0];
        let end = k::ks_calc_number(&text, &mut result).unwrap();
        assert_eq!(
            expected,
            (end > 0).then_some((result[0], end as usize)),
            "number {i} {text:?}"
        );
        yes[0] += usize::from(expected.is_some());
        let mut unit = g
            .one(&["cqw", "Cqh", "cQi", "CQB", "cqmin", "CQmax", "cq", "px", ""])
            .as_bytes()
            .to_vec();
        if i % 3 == 0 {
            unit.insert(g.roll(unit.len() + 1), i as u8)
        }
        let tag = std::str::from_utf8(&unit)
            .ok()
            .and_then(ContainerUnit::parse)
            .map_or(0, |u| u as u32 + 13);
        assert_eq!(
            tag,
            k::ks_calc_unit(&unit).unwrap(),
            "container {i} {unit:?}"
        );
        yes[1] += usize::from(tag != 0);
        let name = g.one(&[
            "--exact-safe-area-inset-left",
            "--exact-keyboard-inset-bottom",
            "--exact-readable-content-inset-top",
            "--exact-layout-margins-corners-inset-bottom",
            "--other",
            "",
        ]);
        let open = g.one(&["calc(", "min(", "", "ENV(", "bad(", "\n/**/VAR("]);
        let mut css = format!(
            "{open}var({name}{}){}",
            g.one(&["", ",", ", 1px", ", calc(1px)"]),
            g.one(&[")", "", " + 2px)"])
        )
        .into_bytes();
        if i % 3 == 0 {
            css.insert(g.roll(css.len() + 1), i as u8)
        }
        if i % 32768 == 0 {
            css = format!("{}var({name}){}", "calc(".repeat(34), ")".repeat(34)).into_bytes()
        }
        let (math, want, _) = std::str::from_utf8(&css).map_or((false, false, false), q::owner);
        assert_eq!(
            want,
            k::ks_calc_owner(&css, math).unwrap_or_else(|e| panic!("owner {i} {css:?} {e:?}")),
            "owner {i} {css:?}"
        );
        yes[2] += usize::from(want);
        b.clear();
        let d = g.roll(6);
        g.node(d, &mut b);
        match i % 8 {
            0 => b[0] = (i / 8) as u8,
            1 => b.truncate(g.roll(b.len() + 1)),
            2 => {
                let j = g.roll(b.len());
                b[j] = g.roll(256) as u8
            }
            3 => b.extend(g.0.to_le_bytes()),
            4 if i % 256 == 4 => b
                .splice(..0, std::iter::repeat_n(4, g.roll(70)))
                .for_each(drop),
            _ => {}
        }
        let (p, t) = q::scan(&b);
        dst.resize(2 * b.len(), 0);
        let code = k::ks_calc_read(&b, &mut dst).unwrap();
        let count = (code >> 32) as usize;
        assert_eq!(
            (p, t.is_some()),
            (code as u32 as usize, count != 0),
            "read {i} {b:?}"
        );
        if let Some(node) = t {
            yes[3] += 1;
            let tree = &dst[..2 * count];
            assert_eq!(
                q::authored(&node),
                k::ks_calc_limits(tree, &mut vec![0; count]).unwrap(),
                "limits {i} {b:?}"
            );
            let mut bytes = vec![0; p];
            let size = k::ks_calc_write(tree, &mut vec![0; count + 1], &mut bytes).unwrap();
            assert_eq!(size, p as u64, "length {i} {b:?}");
            assert_eq!(bytes, q::wire(&node), "write {i} {b:?}");
        }
    }
    expressions(n, &mut yes[4..]);
    declarations(n, &mut yes[9..]);
    admissions(n, &mut yes[15..]);
    text_registrations(n, &mut yes[19..]);
    println!("{n} {yes:?}");
}

// Compare public parse refusals and the complete unrounded canonical
// tree. Use an independent generator so the existing jobs retain their
// exact sequence. Keep the segment link explicit for both parsers.
fn expressions(n: usize, totals: &mut [usize]) {
    exact_kernel_style::link_segments();
    let mut g = Gen(0x51379);
    let mut raw = [0; 256];
    let mut work = [0; 1024];
    let mut tree = [0; 256];
    let mut bytes = [0; 1280];

    let mut built = [0; 256];
    for i in 0..n {
        let a = g.roll(10001);
        let x = g.one(&[
            "px", "px", "%", "rem", "vmin", "cqh", "em", "mm", "", "Q", "pt", "CH", "dvw", "fr",
        ]);
        let b = g.roll(500);
        let y = g.one(&["px", "%", "rem", "vw", "cqmax", "cm", "", "", "em", "lh"]);
        let op = g.one(&[" + ", " - ", " +", " +/**/ ", " * ", "/", " / ", "*", " + "]);
        let limit = g.one(&["none", "-0px", "-1rem", "0%", "100px", "1", "pi", "1cqw"]);
        let inner = format!("{a}.{b}{x}{op}{b}{y}");
        let s = match i % 10 {
            0 => format!("min({inner}, {limit})"),
            1 => format!("clamp({limit}, {inner}, 10%)"),
            2 => format!("calc(max({inner}, {b}{y}) - {limit})"),
            3 => format!("calc(2 * ({inner}))"),
            4 => format!(
                "calc(env(viewport-segment-right {} {}) + {a}{x})",
                a % 20,
                b % 17
            ),
            5 => format!("calc({a}{x} / (1 + {b}))"),
            6 => format!("max({a}{x}, -{b}{y}, {limit})"),
            7 => format!("calc({a}{x} + var(--exact-safe-area-inset-left))"),
            8 => format!("calc((2 - 1) * ({inner}))"),
            _ => format!("calc({inner})"),
        };
        let rc = k::ks_calc_parse(s.as_bytes(), 5, true, true, &mut raw).unwrap();
        assert_eq!(rc as u32 as u64, q::decision(&s), "decision {i}: {s}");
        let decision = k::ks_calc_build(
            s.as_bytes(),
            5,
            true,
            &mut raw,
            &mut work,
            &mut built,
            &mut [0; 128],
        )
        .unwrap();
        assert_eq!(
            decision as u32 as u64,
            q::decision(&s),
            "built decision {i}: {s}"
        );
        let mut d = k::KsDimension::default();
        let mut authored = [0; 512];
        let parsed = k::ks_calc_author(
            s.as_bytes(),
            true,
            &mut raw,
            &mut work,
            &mut authored,
            &mut d,
        )
        .unwrap();
        assert_eq!(parsed, decision, "linked decision {i}: {s}");
        if parsed >> 32 != 0 {
            let count = 2 * (parsed >> 32) as usize;
            assert_eq!(authored[..count], built[..count], "author tree {i}: {s}");
            let part = match d.tag {
                4 => d.bBits,
                5 => d.edge,
                6 => 16 + 4 * d.kind + d.edge,
                7 => 8 + d.kind + (d.x << 8) + (d.y << 16),
                8 => d.kind,
                _ => 0,
            };
            assert_eq!(
                [u64::from(d.tag), u64::from(d.aBits), u64::from(part)],
                q::compact(q::parsed(&s).unwrap()),
                "carrier {i}: {s}"
            );
        }
        let comparison = k::ks_calc_build(
            s.as_bytes(),
            8,
            true,
            &mut raw,
            &mut work,
            &mut built,
            &mut [0; 128],
        )
        .unwrap();
        assert_ne!(comparison, u32::MAX as u64);
        let held = exact_kernel_style::style::calc::Comparison::from_css(&s);
        assert_eq!(comparison >> 32 != 0, held.is_some(), "from_css {i}: {s}");
        if let Some(c) = held {
            let size = k::ks_calc_write(
                &built[..2 * (comparison >> 32) as usize],
                &mut work,
                &mut bytes,
            )
            .unwrap();
            assert_eq!(
                q::wire(c.node().unwrap()),
                &bytes[..size as usize],
                "from_css bytes {i}: {s}"
            );
            totals[14] += 1;
        }
        for (index, mode) in [0, 1, 2, 6, 7].into_iter().enumerate() {
            // The canonical grid entry uses wire limits before reduction
            // and then checks author limits on the reduced tree.
            let canonical = mode == 7;
            let parser = if canonical { 1 } else { mode };
            let rc = k::ks_calc_parse(
                s.as_bytes(),
                parser,
                mode != 0 && !canonical,
                true,
                &mut raw,
            )
            .unwrap();
            assert_ne!(rc, u32::MAX as u64, "capacity {mode}, case {i}: {s}");
            let expected = if mode == 0 {
                q::parsed(&s).map(|n| q::wire(&n))
            } else {
                q::mode(&s, mode)
            };
            let mut count = 0;
            if rc >> 32 != 0 {
                count = k::ks_calc_simplify(&raw[..2 * (rc >> 32) as usize], &mut work, &mut tree)
                    .unwrap();
                assert!(
                    count > 0 && count != u32::MAX,
                    "reduce {mode}, case {i}: {s}"
                );
                if canonical
                    && !k::ks_calc_limits(&tree[..2 * count as usize], &mut [0; 128]).unwrap()
                {
                    count = 0;
                }
            }
            assert_eq!(count != 0, expected.is_some(), "mode {mode}, case {i}: {s}");
            let reduced = k::ks_calc_build(
                s.as_bytes(),
                mode,
                true,
                &mut raw,
                &mut work,
                &mut built,
                &mut [0; 128],
            )
            .unwrap();
            assert_ne!(reduced, u32::MAX as u64, "build capacity {i}: {s}");
            assert_eq!(reduced >> 32, count as u64, "build {mode} {i}: {s}");
            assert_eq!(
                &built[..count as usize * 2],
                &tree[..count as usize * 2],
                "built pairs {mode} {i}: {s}"
            );
            if let Some(expected) = expected {
                let size =
                    k::ks_calc_write(&tree[..2 * count as usize], &mut work, &mut bytes).unwrap();
                assert_eq!(
                    expected,
                    &bytes[..size as usize],
                    "canonical {mode}, case {i}: {s}"
                );
                totals[index] += 1;
            }
        }
    }
}

// Compare both bindings of an owner expression, including its canonical
// CSS. The wire excludes temporary keyboard and local-region terms.
fn owner(s: &str, bind: bool) -> Option<String> {
    let b = s.as_bytes();
    let mut output = [0; 512];
    let built =
        k::ks_calc_bound_owner(b, bind, true, &mut [0; 512], &mut [0; 2048], &mut output).unwrap();
    assert_ne!(built, u32::MAX as u64, "owner scratch {s}");
    if !k::ks_calc_owner(b, k::ks_calc_top(b).unwrap() != 0).unwrap() {
        assert_eq!(built >> 32, 0, "owner candidate {s}");
        return None;
    }
    let mode = k::ks_calc_owner_mode(bind).unwrap();
    let mut raw = [0; 512];
    let rc = k::ks_calc_parse(b, mode, true, true, &mut raw).unwrap();
    assert_ne!(rc, u32::MAX as u64, "owner capacity {s}");
    if rc >> 32 == 0 {
        assert_eq!(built >> 32, 0, "owner refusal {s}");
        return None;
    }
    let mut tree = [0; 512];
    let mut work = [0; 2048];
    let n = k::ks_calc_simplify(&raw[..2 * (rc >> 32) as usize], &mut work, &mut tree).unwrap();
    assert_eq!(built >> 32, n as u64);
    assert_eq!(
        &output[..n as usize * 2],
        &tree[..n as usize * 2],
        "owner tree {s}"
    );
    let mut dst = [0; 2048];
    let size = k::ks_comparison_css(&tree[..2 * n as usize], &mut work, &mut dst).unwrap();
    Some(String::from_utf8(dst[..size as usize].to_vec()).unwrap())
}

fn declarations(n: usize, totals: &mut [usize]) {
    let mut g = Gen(0xadc91);
    let mut dst = vec![0; 8192];
    let mut frames = vec![0; 512];
    for i in 0..n {
        let v = g.roll(10001);
        let edge = g.one(&["top", "right", "bottom", "left"]);
        let name = match i % 5 {
            0 => "--exact-keyboard-inset-bottom".to_owned(),
            1 => format!("--exact-readable-content-inset-{edge}"),
            2 => format!("--exact-safe-area-inset-{edge}"),
            3 => format!("--exact-layout-margins-corners-inset-{edge}"),
            _ => format!("--bad-{v}"),
        };
        let fallback = g.one(&["", ",", ", 0", ", 1px", ", 2%", ",auto", ", -3px"]);
        let s = format!("calc({v}px + var({name}{fallback}))");
        for (index, bind) in [true, false].into_iter().enumerate() {
            let actual = owner(&s, bind);
            assert_eq!(actual, q::owner_css(&s, bind), "owner {i} {bind} {s:?}");
            totals[index] += usize::from(actual.is_some());
        }
        let name = g.one(&[
            "safe-area-inset-left",
            "titlebar-area-y",
            "viewport-segment-width 1 0",
            "viewport-segment-left +0 1",
            "not-defined",
            "viewport-segment-top 18 2",
        ]);
        let part = g.one(&[
            "a",
            "",
            "auto",
            "env(safe-area-inset-top, 1px)",
            "3rem",
            "10%",
            "1",
            "/*a*/ b",
            "var(--x)",
            "url(2em)",
            "url(bad name)",
            "!",
            ";",
            "2px",
            "'a b'",
            "{x;y}",
            "[a b]",
            "\r\n\x0c",
        ]);
        let arg = match i % 8 {
            0 => format!("env({name})"),
            1 => format!("env({name}, {part})0px"),
            2 => format!("calc({v}px +env({name},{part}))"),
            3 => format!("env({name}, env(titlebar-area-x,{part}))"),
            4 => format!("env({name}, {part}) !"),
            5 => format!("env({name},{part})/**/x"),
            6 => format!("calc({v}px + {part})"),
            _ => format!("env({name}, {part})"),
        };
        let b = arg.as_bytes();
        let fallback = k::ks_calc_fallback(b, true).unwrap();
        assert_eq!(
            fallback as u64,
            q::owner_decision(&arg, false),
            "fallback {i}: {arg:?}"
        );
        totals[2] += usize::from(fallback == 64);
        // Mix typed bindings and plain declarations, preserving the
        // original public refusal category on the early return path.
        let text = if i % 2 == 0 { &s } else { &arg };
        let rc = k::ks_calc_fallback(text.as_bytes(), true).unwrap();
        let decision = match rc {
            0 | 64 => {
                let mut action = k::ks_calc_substitutes(rc == 64, false, false).unwrap();
                if action == 2 {
                    action =
                        k::ks_calc_substitutes(false, true, owner(text, true).is_some()).unwrap();
                }
                assert!(action <= 1, "owner action {i}: {text:?}");
                action * 64
            }
            error => error,
        };
        assert_eq!(
            decision as u64,
            q::owner_decision(text, true),
            "owner decision {i}: {text:?}"
        );
        let combined = k::ks_calc_owner_decision(text.as_bytes(), true, &mut [0; 512]).unwrap();
        assert_eq!(combined, decision, "combined owner decision {i}: {text:?}");
        totals[5] += usize::from(decision == 64);
        let rc = k::ks_calc_substitute(b, true, &[1, 1, 0, 0], &mut frames, &mut dst).unwrap();
        assert!(rc >> 32 <= 1, "substitute capacity {i}: {arg:?}");
        let actual =
            (rc >> 32 == 1).then(|| std::str::from_utf8(&dst[..rc as u32 as usize]).unwrap());
        assert_eq!(
            actual,
            q::substituted(&arg).as_deref(),
            "substitution {i}: {arg:?}"
        );
        totals[3] += usize::from(actual.is_some());
        let key = g.one(&[
            "auto", "aUtO", "aut\\6f", "a\\75 to", "auto;", "auto x", "auto()", "\0", "",
        ]);
        let pad = g.one(&["/**/", " ", "\r\n", "", "\x0c", "\x01"]);
        let kw = format!("{pad}{key}{pad}");
        let yes = k::ks_calc_keyword(kw.as_bytes(), b"auto").unwrap();
        assert_eq!(yes, q::auto(&kw), "keyword {i}: {kw:?}");
        totals[4] += usize::from(yes);
    }
}

fn admissions(n: usize, totals: &mut [usize]) {
    let mut g = Gen(0x4841);
    let mut tree = [0; 512];
    let mut levels = [0; 256];
    let mut work = [0; 2048];
    let mut css = [0; 8192];
    let mut raw = [0; 512];
    let mut dst = [0; 512];
    for i in 0..n {
        let x = g.roll(8192);
        let mut b = match i % 8 {
            0 => vec![(i / 8) as u8],
            1 => vec![9, 1, 0, 0, 0, 128 + (i % 128) as u8],
            2 => {
                let mut b = vec![9];
                b.extend((g.0 as u32).to_le_bytes());
                b
            }
            3 => q::fallback(&format!("env(titlebar-area-x, {x}px)")),
            4 => q::fallback(g.one(&[
                "",
                "auto",
                "12px",
                "calc(2rem)",
                "\0",
                "\r\n",
                "bad",
                "calc(var(--exact-keyboard-inset-bottom))",
                "var(--exact-keyboard-inset-bottom)",
                "min(2px,3%)",
                " env(titlebar-area-x, 1px) ",
                "env(titlebar-area-x, 1px)/**/",
            ])),
            _ => q::wire(&q::parsed(&format!("min({x}px, {}%)", g.roll(101))).unwrap()),
        };
        if i % 7 == 0 {
            b.truncate(g.roll(b.len() + 1));
        }
        let mut details = [0; 2];
        let h = k::ks_calc_entry(&b, &mut details).unwrap();
        let mut r = [h >> 32, h as u32 as u64, 0, 0];
        match h >> 32 {
            0 => {
                let t = k::ks_calc_read(&b, &mut tree).unwrap();
                r[1] = t as u32 as u64;
                if t >> 32 != 0 {
                    let words = &tree[..2 * (t >> 32) as usize];
                    let rc = k::ks_calc_checked(
                        words,
                        true,
                        &mut levels,
                        &mut work,
                        &mut css,
                        &mut raw,
                        &mut dst,
                    )
                    .unwrap();
                    assert_ne!(rc, 2, "entry capacity {i} {b:?}");
                    r[0] = u64::from(
                        rc == 1 && k::ks_calc_dimension(words, &mut details).unwrap() == 9,
                    );
                }
            }
            1 => {
                let text = &b[5..r[1] as usize];
                let mut key = b.clone();
                key.extend([0, 0]);
                r[0] = u64::from(
                    k::ks_calc_wire_text(
                        text,
                        0,
                        false,
                        true,
                        &mut raw,
                        &mut work,
                        &mut dst,
                        &mut [0; 3],
                    )
                    .unwrap()
                        == 1
                        && k::ks_calc_text_accept(text, &key, 0).unwrap(),
                );
            }
            2 => {
                r[2] = details[0] as u64;
                r[3] = details[1] as u64;
            }
            3 => r[2] = details[0] as u64,
            _ => {}
        }
        assert_eq!(r, q::entry(&b), "entry {i} {b:?}");
        if h >> 32 == 0 {
            let code = k::ks_calc_wire_tree(
                &b,
                0,
                true,
                &mut tree,
                &mut levels,
                &mut work,
                &mut css,
                &mut raw,
                &mut dst,
            )
            .unwrap();
            assert_ne!(code >> 32, 0xffffffff, "capacity {i}: {b:?}");
            assert_eq!(
                (code >> 32 != 0, code as u32 as u64),
                (r[0] == 1, r[1]),
                "wire admission {i}: {b:?}"
            );
        }
        let font_bytes = if i % 8 == 5 {
            q::wire(&q::parsed(&format!("min({x}px, {}rem)", x % 101)).unwrap())
        } else {
            b.clone()
        };
        for mode in [1, 2] {
            let code = k::ks_calc_wire_tree(
                &font_bytes,
                mode,
                true,
                &mut tree,
                &mut levels,
                &mut work,
                &mut css,
                &mut raw,
                &mut dst,
            )
            .unwrap();
            let status = match code >> 32 {
                0xffffffff => panic!("wire capacity {i}: {b:?}"),
                0xfffffffe => 2,
                0 => 0,
                _ => 1,
            };
            assert_eq!(
                (status, code as u32 as usize),
                q::font_entry(&font_bytes, mode == 2),
                "wire font {mode} {i}: {font_bytes:?}"
            );
            totals[mode as usize] += usize::from(status == 1);
        }
        totals[0] += usize::from(r[0] == 1);
    }
}

// A rejected key can still advance the registry. Observe the actual
// decoding between two fresh registrations, including row-specific
// refusals that occur before the original-text comparison.
fn text_registrations(n: usize, totals: &mut [usize]) {
    use exact_kernel_style::generated::StyleId;
    let mut g = Gen(0x7169);
    let no_percent = StyleId::ALL
        .into_iter()
        .find(|r| r.refuses_percent())
        .unwrap();
    let mut raw = [0; 512];
    let mut work = [0; 2048];
    let mut tree = [0; 512];
    for i in 0..n {
        let v = g.roll(8192);
        let x = match i % 10 {
            0 => format!("env(titlebar-area-x, {v}px)"),
            1 => format!("min({v}px, {}%)", g.roll(100)),
            2 => format!("calc({v}px + var(--exact-keyboard-inset-bottom))"),
            3 => format!("-{v}cqw"),
            4 => format!("env(viewport-segment-right {} 0, {v}rem)", v % 257),
            5 => format!("max({v}rem, min(5px, {v}vh))"),
            6 => format!("calc({v}px + var(--exact-safe-area-inset-left, 0px))"),
            7 => format!(
                "{}env(titlebar-area-x, {v}px){}",
                "calc(".repeat(v % 35),
                ")".repeat(v % 35)
            ),
            8 => format!("env(unknown, calc({v}px + 2rem))"),
            _ => g
                .one(&["", "none", "auto", "env(", "calc(1px)", "min(,)"])
                .to_owned(),
        };
        let text = format!(
            "{}{}{}",
            g.one(&["", "", "\r\n", "/**/", "\u{c}"]),
            x,
            g.one(&["", "", " ", "\t", "/**/", "\0"])
        );
        let stock = q::wire_ids(&text);
        for (j, row) in [StyleId::Width, no_percent].into_iter().enumerate() {
            let mut span = [0; 3];
            let action = k::ks_calc_wire_text(
                text.as_bytes(),
                row as u32,
                row.refuses_percent(),
                true,
                &mut raw,
                &mut work,
                &mut tree,
                &mut span,
            )
            .unwrap();
            let delta = match action {
                0 => 1,
                1 | 4 => 2,
                2 | 3 => 3,
                _ => panic!("capacity {i} {text:?}"),
            };
            assert_eq!(
                stock[j],
                (action == 1, delta),
                "wire key {i} {row:?} {text:?} {action}"
            );
            totals[j] += usize::from(action == 1);
        }
    }
}
