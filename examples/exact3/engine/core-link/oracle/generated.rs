// Compare calls directly. The seed is fixed and every assertion reports its input.
#![allow(dead_code)]
include!(concat!(env!("CL_ABI"), "/cl.rs"));
mod projection;
mod values;
use exact_core_link as link;
use exact_plan::{asm::Asm, BindingsRow, Code, Plan, StrId};
const N: usize = 1_000_000;
struct Random(u64);
impl Random {
    fn num(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % n
    }
    fn word<'a>(&mut self, list: &[&'a str]) -> &'a str {
        list[self.num(list.len())]
    }
}
fn copy() -> Plan {
    contract::compile("component App:\n  action copy:\n    copyText(\"hi\")\n  view:\n    button \"Copy\" press=copy\n").unwrap()
}
fn manifests(mut r: Random) {
    let p = copy();
    let mut dst = [0u8; 512];
    let mut valid = 0;
    let mut count = 0;
    for i in 0..N {
        let key = r.word(&["grants", r"gr\u0061nts", "grantsx", "", "g", "🦀"]);
        let sep = r.word(&["", " ", "\r\n", "\t", "\n\n "]);
        let item = r.word(&[
            r#""clipboard.write""#,
            r#""clipboard.\u0077rite""#,
            r#""clipboard.read""#,
            "true",
            "null",
            "-1.2e-2",
            "1e999",
            "01",
            r#""\ud800\udfff""#,
            r#""\uD800""#,
            r#""\x""#,
            "[]",
            "{}",
            "false",
            "",
        ]);
        let depth = if i % 521 == 0 { r.num(140) } else { r.num(6) };
        let mut raw = format!(
            "{{\"id\":{i},\"grants\":[\"clipboard.write\"],{sep}\"{key}\":{sep}[{}{}{}]}}",
            "[".repeat(depth),
            item,
            "]".repeat(depth)
        )
        .into_bytes();
        let j = r.num(raw.len());
        match i % 8 {
            0 => raw.truncate(j),
            1 => raw[j] = (i / 8) as u8,
            2 => raw.insert(j, (i / 8) as u8),
            3 => {
                raw.remove(j);
            }
            4 => raw.extend([b'\n', i as u8]),
            _ => {}
        }
        let expected = match serde_json::from_slice(&raw) {
            Err(e) => Err(format!("app: {e}")),
            Ok(v) => {
                valid += 1;
                link::clipboard_writer(&p, &v)
            }
        };
        let out = ffi::cl_app_manifest(4096, 1, b"app", &raw, &mut dst)
            .unwrap_or_else(|e| panic!("{e:?} {raw:?}"));
        let got = match out as u32 {
            0 => Ok(false),
            1 => Ok(true),
            3 => Err(String::from_utf8(dst[..(out >> 32) as usize].to_vec()).unwrap()),
            _ => panic!("{out} {raw:?}"),
        };
        assert_eq!(
            got,
            expected,
            "case {i} {raw:?} {}",
            String::from_utf8_lossy(&raw)
        );
        count += 1;
    }
    println!("manifests={count} decoded={valid}");
}
fn tracks(mut r: Random) {
    let mut dst = vec![0; 4096 * 5];
    let mut stored = vec![0; 4096 * 5];
    let mut count = 0;
    let mut refused = 0;
    for i in 0..N {
        let num = r.num(100000);
        let a = format!(
            "{}.{}{}",
            num,
            r.num(1000),
            r.word(&["fr", "rem", "px", "%", "em", "x", "px"])
        );
        let b = r.word(&[
            "auto",
            "0",
            "1fr",
            "-1px",
            "-0px",
            "-0%",
            "minmax(-0px, 1fr)",
            "fit-content(-0px)",
            "0.1%",
            "max-content",
            "min-content",
            "2rem",
            "calc(0px)",
            "fit-content(0px)",
            "",
        ]);
        let s = match i % 9 {
            0 => format!("repeat({}, {a} {b})", r.num(6)),
            1 => format!("minmax({b}, {a})"),
            2 => format!("fit-content({a}) {b}"),
            3 => format!("repeat(auto-fit, minmax({a},{b}))"),
            4 => format!("repeat(auto-fill, {b}) {a}"),
            5 => format!("calc({a}) {b}"),
            6 => format!("{a} {b} ("),
            7 => format!("minmax({a}, {b}) {a}"),
            _ => format!("{a} {b}"),
        };
        let want = probes::canonical(&s);
        let got = ffi::cl_tracks(s.as_bytes(), &mut dst).unwrap_or_else(|e| panic!("{e:?} {s}"));
        assert_eq!(
            got,
            want.as_ref().map_or(u32::MAX, |v| v.len() as u32),
            "{s}"
        );
        let mut state = [0, 0, 1, 0];
        let mut ends = [0; 2];
        let status = ffi::cl_grid_step(
            &[7],
            false,
            true,
            s.as_bytes(),
            &mut state,
            &mut [0],
            &mut ends,
            &mut stored,
        )
        .unwrap();
        assert_eq!(status, if want.is_some() { 2 } else { 4 }, "{s}");
        if got != u32::MAX {
            assert_eq!(ends[1], got * 5);
            assert_eq!(&stored[..ends[1] as usize], &dst[..ends[1] as usize], "{s}");
        }
        if let Some(records) = want {
            for (v, expected) in dst.chunks_exact(5).zip(records) {
                assert_eq!(v, values::record(expected), "{s}");
            }
        } else {
            refused += 1;
        }
        count += 1;
    }
    println!("tracks={count} grid_polls={count} refused={refused}");
}
fn bodies(mut r: Random) {
    let mut p = contract::compile("component App:\n  view:\n    text \"Hello\"\n").unwrap();
    let b = p.bindings.iter().next().unwrap();
    let mut dst = vec![0; 32768];
    let mut count = 0;
    let mut errors = 0;
    for i in 0..N {
        let mut bytes = vec![i as u8];
        for _ in 0..r.num(15) {
            bytes.push(r.num(256) as u8)
        }
        if i % 3 != 0 {
            bytes.push(40)
        }
        p.code.to_mut().clear();
        p.code.to_mut().extend_from_slice(&bytes);
        let expr = Code {
            offset: 0,
            len: bytes.len() as u32,
        };
        p.bindings.to_mut().clear();
        p.bindings.to_mut().push(BindingsRow { expr, ..b });
        let dev = r.num(2) != 0;
        let reference = probes::bodies(&p, true, dev);
        let result = ffi::cl_body_links(
            &[0, expr.len],
            &bytes,
            true,
            dev,
            &mut [0],
            &mut [0; 64],
            &mut dst,
        )
        .unwrap_or_else(|e| panic!("{e:?} {bytes:?}"));
        assert_eq!(
            result >> 32,
            reference.is_err() as u64,
            "{bytes:?} dev={dev} {reference:?}"
        );
        errors += reference.is_err() as usize;
        let text = reference.unwrap_or_else(|s| s);
        assert_eq!(
            std::str::from_utf8(&dst[..result as u32 as usize]).unwrap(),
            text,
            "{bytes:?} dev={dev}"
        );
        count += 1;
    }
    println!("bodies={count} errors={errors}");
}
fn commands(mut r: Random) {
    let mut p = copy();
    let mut text = String::new();
    let mut ends = vec![0];
    let base = p.strings.len();
    p.actions[0].body.offset = p.code.len() as u32;
    for word in [
        "focus",
        "blur",
        "setScheme",
        "exitFullscreen",
        "setWindowOpacity",
        "hideWindow",
        "openWindow",
        "scrollBy",
        "scrollIntoView",
        "scrollBy ",
        "",
        "🦀",
        "copyText",
    ] {
        p.strings.push(word);
    }
    for s in p.strings.iter() {
        text.push_str(s);
        ends.push(text.len() as u32);
    }
    let mut count = 0;
    for i in 0..N {
        let id = base + r.num(p.strings.len() - base);
        let argc = if i % 2 == 0 { r.num(9) } else { r.num(65536) };
        let mut asm = Asm::new();
        asm.command(StrId(id as u32), argc as _);
        let code = asm.finish();
        p.code.to_mut().truncate(p.actions[0].body.offset as usize);
        p.code.to_mut().extend_from_slice(&code);
        p.actions[0].body.len = code.len() as u32;
        let flags = [
            link::plan_uses_element_scroll(&p),
            link::plan_uses_field_commands(&p),
            link::plan_uses_window_commands(&p),
            link::plan_uses_host_commands(&p),
            link::plan_uses_set_scheme(&p),
            link::plan_uses_open_window(&p),
        ];
        let mask = flags.into_iter().rev().fold(0u32, |n, b| 2 * n + b as u32);
        let got = ffi::cl_scan_commands(&ends, text.as_bytes(), &code).unwrap();
        assert_eq!(got, mask, "{code:?} {id} {argc}");
        count += 1;
    }
    println!("commands={count}");
}
fn returns(mut r: Random) {
    let mut n = 0;
    let mut positive = 0;
    for i in 0..N {
        let start = r.num(8);
        let mut code = vec![255; start];
        for _ in 0..r.num(12) {
            match r.num(5) {
                0 => {
                    code.push(29);
                    code.extend_from_slice(&(r.num(36) as u32).to_le_bytes())
                }
                1 => {
                    code.push(29);
                    code.extend_from_slice(&((code.len() + 4) as u32).to_le_bytes())
                }
                2 => code.push(i as u8),
                _ => code.push(39),
            }
        }
        if i % 2 == 0 {
            code.push(40)
        }
        let got = ffi::cl_returns(&code, start as u32).unwrap();
        assert_eq!(got, probes::returns(&code, start), "{code:?} {start}");
        n += 1;
        positive += usize::from(got);
    }
    println!("returns={n} positive={positive}");
}
fn edges(mut r: Random) {
    use exact_kernel_style::generated::{SafeAreaEdges, ScrollEdgeEffect};
    let mut n = 0;
    let mut active = 0;
    for i in 0..N {
        let mut text = String::new();
        for j in 0..=r.num(3) {
            if j > 0 {
                text.push_str(r.word(&[",", ", ", ",\n", " ", ",\t"]));
            }
            for _ in 0..r.num(4) {
                text.push_str(r.word(&[
                    "left", "right", "top", "bottom", "start", "end", "none", "unknown", "",
                ]));
                text.push_str(r.word(&[" ", "\t", "\r\n", " \n ", "\u{2003}"]));
            }
            text.push_str(r.word(&[
                "soft",
                "hard",
                "automatic",
                "none",
                "",
                "start",
                "bottom",
                "x",
            ]));
        }
        if i % 32 == 0 {
            text.push(char::from((i / 32) as u8))
        }
        for (id, result) in [
            (
                168,
                ScrollEdgeEffect::parse_style(&text).is_some_and(|n| n != 0),
            ),
            (255, SafeAreaEdges::bits(&text).is_some_and(|n| n != 0)),
        ] {
            let got = ffi::cl_surface_word(id, text.as_bytes()).unwrap();
            assert_eq!(got, result, "{id} {text:?}");
            active += usize::from(got);
        }
        n += 1;
    }
    println!("edge_styles={n} edge_sets={n} active={active}");
}
fn main() {
    let only = std::env::args().nth(1);
    for (name, f) in [
        ("manifests", manifests as fn(Random)),
        ("bodies", bodies),
        ("tracks", tracks),
        ("commands", commands),
        ("returns", returns),
        ("edges", edges),
    ] {
        if only.as_ref().is_none_or(|s| s == name) {
            f(Random(0x34d01bdacba52));
        }
    }
}
