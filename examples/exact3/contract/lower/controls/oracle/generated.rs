use crate::*;
use cl_ffi::ffi;
use contract_syntax::{Attr, Expr, Node, Span};
use exact_kernel_style::NodeType;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
mod windows {
    use crate::controls_wire::text;
    include!("controls_windows.rs");
}
static LOANS: AtomicUsize = AtomicUsize::new(0);
pub fn private_loan(op: u32, s: &str) -> Option<Vec<u8>> {
    let v = windows::private_loan(op, s);
    if v.is_some() {
        LOANS.fetch_add(1, Relaxed);
    }
    v
}
static WINDOW_CASES: AtomicUsize = AtomicUsize::new(0);
const SEED: u64 = 0x541dec15;
const SAMPLES: usize = 1_000_000;
static COUNTS: [AtomicUsize; 41] = [const { AtomicUsize::new(0) }; 41];
pub fn verify(op: u32, q: &[u8], expected: &[u8]) {
    let n = COUNTS[op as usize].fetch_add(1, Relaxed);
    let mut dst = vec![0; expected.len() + 32];
    let size = ffi::cl_controls_run(op, q, &mut dst)
        .unwrap_or_else(|e| panic!("{SEED} {op}/{n} {q:?} {e:?}"));
    dst.truncate(size as usize);
    assert!(
        size as usize == expected.len() && dst == expected,
        "seed={SEED} op={op} input={n} packet={q:?} text={:?} expected={expected:?} actual={dst:?} length={size}",
        String::from_utf8_lossy(q)
    );
}
fn attr(name: &str, value: &str, n: u32) -> Attr {
    let span = Span::at(n, n + 1, n + 3, 4);
    Attr {
        name: name.into(),
        value: Expr::Str(value.into(), span),
        written: true,
        span,
    }
}
struct Rng(u64);
impl Rng {
    fn pick<'a>(&mut self, choices: &[&'a str]) -> &'a str {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        choices[self.0 as usize % choices.len()]
    }
}
fn public(bytes: &[u8]) {
    let n = COUNTS[39].fetch_add(1, Relaxed);
    let mut dst = vec![0; bytes.len()];
    let size = ffi::cl_controls_accept_tokens(bytes, &mut dst).unwrap();
    let media = ffi::cl_controls_media_accept(bytes).unwrap();
    COUNTS[40].fetch_add(1, Relaxed);
    match std::str::from_utf8(bytes) {
        Ok(s) => {
            let expected = controls::accept_tokens(s).join(",");
            dst.truncate(size as usize);
            assert!(
                size as usize == expected.len() && dst == expected.as_bytes(),
                "seed={SEED} input={n} {s:?} {expected:?} {dst:?} {size}"
            );
            assert_eq!(
                media,
                controls::media_accept(s),
                "seed={SEED} input={n} {s:?}"
            );
        }
        Err(_) => assert!(
            size == u32::MAX && !media,
            "seed={SEED} input={n} {bytes:?}"
        ),
    }
}
fn batch(r: &mut Rng, range: std::ops::Range<usize>) {
    use contract_types::Scope;
    use exact_plan::builder::PlanBuilder;
    use std::collections::BTreeMap;
    let file = contract_syntax::parse("component App\n  view\n    text \"A\"\n").unwrap();
    let checked = contract_types::check(&file, crate::tags::style).unwrap();
    // CONSTRUCT
    let scope = Scope::default();
    let span = Span::at(1, 2, 4, 4);
    let label = Node::Element {
        tag: "text".into(),
        attrs: vec![],
        children: vec![],
        span,
        positional: vec![Expr::Str("title".into(), span)],
        instance: 0,
    };
    l.keyframes
        .insert("fade".into(), vec![exact_motion::Property::Opacity]);
    for i in range {
        let ws = r.pick(&[
            "", " ", "\n", "\t", "\u{85}", "\u{a0}", "\u{3000}", "\r\n", "\0",
        ]);
        let x = r.pick(&[
            "", "*", "/", "\0", "Ａ", "z", "é", "🎶", "\x7f", "\u{80}", "\u{9f}", "`", "a+b.c_-",
            "A", "9", "\u{200b}", ws,
        ]);
        if i % 100 == 0 {
            let pad = "\u{3000}".repeat(50);
            let zeros = "0".repeat(150);
            let keys = format!(
                "{pad}close-window={}{}{pad}",
                "Meta+Alt+".repeat(24),
                r.pick(&["Space", "F123", "F12", "+", "Shift+Q", "Meta+"])
            );
            let _ = menus::check_menu_keys(&[attr("-exact-menu-keys", &keys, 2)], true);
            let remove = format!("{}{pad}{x}", "zoom ".repeat(32));
            let _ = menus::check_menu_remove(&[attr("-exact-menu-remove", &remove, 2)], true);
            let _ = l.field_appearance("input", &[attr("type", &zeros, 2)], span, &mut vec![]);
            let number = r.pick(&[
                "3",
                "3.5",
                "3e-1",
                "NaN",
                "-inf",
                "InFiNiTy",
                " ",
                "3.0000000000000004",
                "4",
                "1.0",
                x,
            ]);
            let level = match (i / 100) % 7 {
                5 => format!("0.99999999999999999{pad}"),
                6 => format!(
                    "{}{}{pad}",
                    r.pick(&[
                        "1.00000000000000011102230246251565404236316680908203125",
                        "0.999999999999999944488848768742172978818416595458984375",
                        "3.0000000000000002220446049250313080847263336181640625",
                        "3.9999999999999997779553950749686919152736663818359375",
                    ]),
                    r.pick(&["", "1", "0", "01", "e-1"])
                ),
                0 => format!("{pad}{number}{pad}"),
                1 => format!("3{zeros}e-150"),
                2 => format!("0.{zeros}3e151"),
                3 => format!("{number}.{zeros}1"),
                _ => format!("{pad}{number}{pad}3"),
            };
            let _ = l.heading_style(
                "text",
                &[attr("role", "heading", 2), attr("aria-level", &level, 3)],
                &scope,
                0,
                &mut vec![],
            );
        }
        let word = format!(
            "{}{}{}",
            r.pick(&["image/", "video/", "IMAGE/", "audio/", "X-", "/", ""]),
            x,
            r.pick(&["", "*", "foo", ws, x])
        );
        let list = format!(
            "{word}{}{}",
            r.pick(&["", "", ",", ",,", " , "]),
            r.pick(&["", "", ws, "video/*", x])
        );
        public(list.as_bytes());
        // Exercise the production adapter with eight-byte loans, including
        // UTF-8 boundaries and empty items on either side of delimiters.
        let long = format!("{list}{ws},  VIDEO/{x}{ws}A, , B{ws}");
        assert_eq!(
            windows::tokens(&long),
            controls::accept_tokens(&long),
            "seed={SEED} input={i} list={long:?}"
        );
        let media = format!("video/{word}{x}az");
        assert_eq!(
            windows::media(&media),
            controls::media_accept(&media),
            "seed={SEED} input={i} token={media:?}"
        );
        WINDOW_CASES.fetch_add(1, Relaxed);
        let mut attrs = vec![attr("type", "file", 2), attr("accept", &list, 3)];
        if i % 7 == 0 {
            attrs.push(attr("capture", x, 4));
        }
        let _ = controls::control("input", &attrs, false);
        let ty = format!(
            "{}{}{}",
            r.pick(&["", "x-exact/", "x-exact/", "X-EXACT/"]),
            x,
            r.pick(&["", "-", ws, x, "0"])
        );
        let _ = controls::check_link_interactions(
            "link",
            NodeType::View,
            &[attr("drop", "a", 2), attr("dropAccept", &ty, 3)],
        );
        let item = r.pick(&[
            "file",
            "status",
            "dock",
            "edit",
            "separator",
            "view",
            "help",
            "menu(A B)",
            x,
            "",
        ]);
        let menu = format!(
            "{}{}{}{}",
            r.pick(&["", "menu(", "menu((", "menu(開く", "file "]),
            item,
            r.pick(&[")", "", ") ", ws]),
            r.pick(&["", item, x, " separator"])
        );
        let _ = menus::check_menu_placement("button", &attr("-exact-menu", &menu, 2));
        let id = r.pick(&[
            "zoom",
            "close-window",
            "status-quit",
            "find",
            "close-all",
            "merge-all-windows",
            item,
            x,
        ]);
        let remove = format!("{id}{ws}{}", r.pick(&["", id, "zoom", "find", x]));
        let _ = menus::check_menu_remove(&[attr("-exact-menu-remove", &remove, 2)], i % 17 != 0);
        let keys = format!(
            "{id}={}{}{}{}",
            r.pick(&["Meta+", "Meta+", "Control+", "Alt+", ""]),
            r.pick(&["", "Shift+", "Meta+", "Control+", "Alt+"]),
            r.pick(&[
                "W", "B", ";", "/", "F01", "F35", "F36", "F100", "F123", "F350", "F399", "Space",
                "Escape", "Tab", "none", "+", "3", "`", "]", x
            ]),
            r.pick(&["", "", "", " close-window=none", ws])
        );
        let _ = menus::check_menu_keys(&[attr("-exact-menu-keys", &keys, 2)], i % 17 != 0);
        let ty = r.pick(&[
            "text", "email", "password", "search", "tel", "url", "number", "range", "date",
            "EMAIL", "NUMBER", x,
        ]);
        let mut field = vec![attr(
            "type",
            &format!("{ty}{}", r.pick(&["", "", "x", ws])),
            2,
        )];
        if i % 2 == 0 {
            field.push(attr(
                "appearance",
                r.pick(&["none", "auto", "textfield", x]),
                3,
            ));
        }
        let _ = l.field_appearance("input", &field, span, &mut vec![]);
        let level = format!(
            "{}{}{}{}",
            r.pick(&["", "+", ws, "-"]),
            r.pick(&[
                "1",
                "2",
                "3",
                "4",
                "5",
                "0",
                "30",
                "0.1",
                "NaN",
                "Inf",
                "3.5",
                "3.0000000000000004",
                "3.9999999999999996",
                "3.9999999999999999",
                x
            ]),
            r.pick(&["", ".0", "e-1", "E+1", "e400", ".", "e", x]),
            ws
        );
        let mut a = attr("aria-level", &level, 3);
        if i % 13 == 0 {
            for _ in 0..(1 + i % 6) {
                a.value = Expr::Ternary(
                    Box::new(Expr::Bool(true, span)),
                    Box::new(a.value),
                    Box::new(Expr::Str("3".into(), span)),
                    span,
                );
            }
        }
        let _ = l.heading_style(
            "text",
            &[attr("role", "heading", 2), a],
            &scope,
            0,
            &mut vec![],
        );
        let motion = format!(
            "{} {}{}{}",
            r.pick(&["fade", "opacity", "transform", "height", "width", "none", x]),
            r.pick(&["1s", "0.3s", "1ms", "", x]),
            ws,
            r.pick(&[
                "linear",
                "ease-in",
                "cubic-bezier(0,0,1,1)",
                "",
                " , opacity 2s",
                x
            ])
        );
        for name in ["animation", "transition"] {
            let _ = l.check_native_button(
                &[attr(name, &motion, 2)],
                std::slice::from_ref(&label),
                span,
            );
        }
    }
}
pub fn run() {
    // Loan the same initialized window repeatedly to exercise a real
    // field stream past 2^32 bytes without a 4 GiB resident allocation.
    let chunk = vec![b'0'; 1 << 20];
    let mut state = [0_u64; 13];
    let mut buf = [0_u8; 128];
    for _ in 0..4096 {
        assert_eq!(
            ffi::cl_controls_loan(27, &chunk, false, &mut buf, &mut state).unwrap(),
            0
        );
    }
    let n = ffi::cl_controls_loan(27, b"3.5", true, &mut buf, &mut state).unwrap();
    assert_eq!(&buf[..n as usize], b"3.50");
    assert_eq!(state[10], (1u64 << 32) + 1);
    println!("private_stream_bytes={}", (1u64 << 32) + 3);
    println!("seed={SEED}");
    for b in 0..=255 {
        public(&[b]);
        public(&[b'i', b'm', b'a', b'g', b'e', b'/', b]);
    }
    for n in [255, 256, 65535, 65536, 1 << 20] {
        public("A".repeat(n).as_bytes());
    }
    let mut scalars = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        assert_eq!(
            ffi::base_whitespace(u32::from(c)).unwrap(),
            c.is_whitespace(),
            "{c:?}"
        );
        scalars += 1;
    }
    println!("scalars={scalars}");
    let mut r = Rng(SEED);
    for start in (0..SAMPLES).step_by(2000) {
        batch(&mut r, start..SAMPLES.min(start + 2000));
    }
    let loans = LOANS.load(Relaxed);
    assert!(loans >= 40000);
    println!("private_loans={loans}");
    let windows = WINDOW_CASES.load(Relaxed);
    assert!(windows >= SAMPLES);
    println!("segmented_lists={windows}");
    println!("segmented_media={windows}");
    for op in [1, 2, 3, 11, 17, 26, 27, 35, 39, 40] {
        let count = COUNTS[op].load(Relaxed);
        println!("op{op}={count}");
        assert!(count >= SAMPLES);
    }
}
