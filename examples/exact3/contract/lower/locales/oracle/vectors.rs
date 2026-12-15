// Private helpers use the original source staged by check.py.
#![allow(dead_code)]
mod error;
use error::{err, LowerError};
mod intersect;
use contract_syntax::{Expr, Span};

fn lit(b: impl AsRef<[u8]>) -> String {
    let mut s = String::from("b\"");
    for &c in b.as_ref() {
        if (32..127).contains(&c) && ![34,92].contains(&c) {
            s.push(c as char);
        } else {
            s.push_str(&format!("\\x{c:02x}"));
        }
    }
    s + "\""
}
fn main() {
    assert!(!contract_lower::formats::FIELDS.is_empty());
    let mut seed = 0x4598_23a1u32;
    let mut css: Vec<String> = ["", " ", "0", "09", "1a", "1A", "1E2", "+", "-", "-0", "+.0", "0.", ".", "..0", ".5", "1.25", "e1", "1e", "1e+", "1e-", "e+3", "+2e3", "1e-2", "1e+1", "1ee2", "1e2e3", "3e.0", "+-0", "0e+0", "1e9.", "1e9x", "/", ":", "1/2", "1:2", "0.0.0", "1e309", "１", "1\0"].map(str::to_string).to_vec();
    for n in 0..50 {
        css.push((0..1+n%9).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            b"123.0+e-09"[(seed as usize>>16)%10] as char
        }).collect());
    }
    for s in css {
        println!("css\tcl_intersect_css_number({})=={}",lit(&s),intersect::css_number(&s));
    }
    let at = Span::point(2, 1);
    let span = Span::point(3, 5);
    for s in ["!", "", " ", "px", "%", "0", "0p", "2PX", "  20px\t-0.8%  ", "1px 2px 3px", "1PX 2% 3px 4px", "1px 2px 3px 4px 5px", "-.5E+3Px", "1px\r\n\x0c2%", "1px\x0b2%", "1px\u{a0}2%", "1pt", "1px%", "1.0E308px", "-1e309%", "1e-9999px", "1.7976931348623157e308px", "1.7976931348623159e308px", "1em", "1.2.3%", "0%\0", "1px x"] {
        let literal=s!="!";
        let expr=if literal {Expr::Str(s.into(),at)} else {Expr::None(at)};
        let (status, data, id, msg) = match intersect::margin(&expr,span) {
            Ok(Expr::Str(t,site)) => {assert_eq!(site,at); (0,t,"",String::new())},
            Err(e) => {assert_eq!(e.span,span); (1,String::new(),e.id,e.message)},
            _ => unreachable!(),
        };
        println!("margin\tcl_locales_test_margin(literal: {literal}, s: {}, status: {status}, expected: {}, id: {}, msg: {})",lit(s),lit(data),lit(id),lit(msg));
    }
}
