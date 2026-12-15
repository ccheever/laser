use crate::{geometry, stock_geometry, Scope};
use contract_syntax::{Expr, Span};
use exact_plan::Stdlib;
pub fn run() {
    let mut seed = 0x71ce0ab4u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let mut scope = Scope::default();
    scope.enter_action();
    let span = Span::point(1, 1);
    let mut n = 0;
    for i in 0..1_000_000usize {
        let scalar = char::from(i as u8).to_string();
        macro_rules! pick {($($s:expr),+)=>{{let a=[$($s),+];a[next()%a.len()]}};}
        let prefix = pick!("[data-", "[data-", "[data-", "[data-", "[", "data-", "");
        let mut word = String::new();
        for _ in 0..next() % 7 {
            word.push_str(pick!(
                "a", "z", "9", "-", "w0", "Y", "--", "_", "a-", "ü", &scalar
            ));
        }
        let mut value = String::new();
        for _ in 0..next() % 5 {
            value.push_str(pick!(
                "a", "x", " ", "~=", "\n", "\r", "[data-a]", "\"", "\\", "語", &scalar
            ));
        }
        if i % 65536 == 0 {
            value.push_str(&"a".repeat(65536));
        }
        let selector = format!(
            "{prefix}{word}{}{value}{}",
            pick!("~=\"", "~=\"", "~=\"", "=\"", "~=", ""),
            pick!("\"]", "\"]", "\"]", "\"", "", "]")
        );
        let args = [Expr::Str(selector.clone(), Span::point(2, 1))];
        let f = Stdlib::QuerySelectorAll;
        assert_eq!(
            stock_geometry::check_call(f, &args, &scope, span),
            geometry::check_call(f, &args, &scope, span),
            "case {i} {selector:?}"
        );
        let raw = [i as u8, 0xff];
        assert_eq!(
            events_ffi::ffi::ct_ev_geometry(&[1, 1], f.name().as_bytes(), &raw, b"", b"", &mut [])
                .unwrap()
                >> 32,
            0xfffffffe
        );
        n += 1;
    }
    println!("{n}");
}
