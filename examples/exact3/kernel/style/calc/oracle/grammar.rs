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
    let mut yes = [0; 8];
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
        for (index, mode) in [0, 1, 2, 6].into_iter().enumerate() {
            let rc = k::ks_calc_parse(s.as_bytes(), mode, mode != 0, true, &mut raw).unwrap();
            let expected = if mode == 0 { q::parsed(&s).map(|n| q::wire(&n)) }
                           else { q::mode(&s, mode) };
            assert_eq!(rc >> 32 != 0, expected.is_some(), "mode {mode}, case {i}: {s}");
            if let Some(expected) = expected {
                let count = k::ks_calc_simplify(&raw[..2 * (rc >> 32) as usize], &mut work, &mut tree).unwrap();
                let size = k::ks_calc_write(&tree[..2 * count as usize], &mut work, &mut bytes).unwrap();
                assert_eq!(expected, &bytes[..size as usize], "canonical {mode}, case {i}: {s}");
                totals[index] += 1;
            }
        }
    }
}
