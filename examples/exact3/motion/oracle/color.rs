use stock::color::{
    css as motion_css,
    css::{self, Parsed, Rgba},
    parse,
};
include!("paint_cases.rs");
fn emit(s: &str) {
    print!("{:08x}", (s.len() as u32).swap_bytes());
    for b in s.bytes() {
        print!("{b:02x}");
    }
}
fn value(v: f64) {
    let x = if v.is_nan() { f64::NAN } else { v };
    print!("{:016x}", x.to_bits().swap_bytes());
}
fn canvas(p: Option<Parsed>) {
    let (tag, c, text) = match p {
        None => (0, Rgba::BLACK, String::new()),
        Some(Parsed::Color(c)) => (1, c, String::new()),
        Some(Parsed::Wide(c, s)) => (2, c, s),
        Some(Parsed::Current) => (3, Rgba::BLACK, String::new()),
    };
    print!("{tag:02x}");
    for v in c.operands() {
        value(v);
    }
    emit(&text);
    emit(&c.serialize());
}
fn record(s: &str, linked: bool) {
    print!("00{:02x}", linked as u8);
    emit(s);
    canvas(css::parse_exact(s));
    canvas(css::parse(s));
    if let Some(v) = parse(s) {
        print!("{:02x}", if v.oklab { 2 } else { 1 });
        for x in v.components() {
            value(x);
        }
        emit(&motion_css(v));
    } else {
        print!("00");
    }
    println!();
}
fn main() {
    for input in INPUTS {
        record(input, false);
    }
    css::link_wide();
    css::link_wide();
    for input in INPUTS {
        record(input, true);
    }
    for s in [
        "color(display-p3-linear 1 0 0)",
        "color(rec2100-pq 1 1 1)",
        "oklab(0.5 0.2 0.1 / 0)",
        "oklab(0.75 -0.03 0.2 / 0.5123)",
        "oklab(0.5 0.25 -0.125 / -0)",
        "color(srgb-linear 1 0 0 / 0.3333333333333333)",
        "Color(display-P3 0 .5 1 / 75%)",
        "ȓed",
        "rgb(0 0 0 / 0.000001)",
    ] {
        record(s, true);
    }
    let mut state = 42731u32;
    for _ in 0..64 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        record(&format!("#{state:08x}"), true);
        let [r, g, b, a] = state.to_be_bytes();
        record(&format!("rgb({r} {g} {b} / {}%)", a % 101), true);
    }
    for a in (0..=255).map(|i| i as f64 / 255.).chain([
        -0.5,
        -0.,
        0.001,
        0.73,
        0.99999,
        1.1,
        10.,
        1e26,
        f64::NAN,
        f64::INFINITY,
    ]) {
        print!("01");
        value(a);
        emit(&css::alpha_text(a));
        let c = Rgba {
            r: 17,
            g: 99,
            b: 130,
            a,
        };
        emit(&c.serialize());
        println!();
    }
}
