use stock::*;
include!("parse_cases.rs");

fn err(e: &ParseError) -> u8 {
    match e {
        ParseError::UnknownProperty(_) => 2,
        ParseError::BadTime(_) => 3,
        ParseError::BadEasing(_) => 4,
        ParseError::BadShape(_) => 5,
        ParseError::BadArguments { function, .. } => {
            10 + stock::parse::EASING_FUNCTIONS
                .iter()
                .position(|&(f, _)| f == *function)
                .unwrap() as u8
        }
        ParseError::Invalid(_) => 100,
        other => panic!("uncaptured parse error {other:?}"),
    }
}
fn write(s: &str) {
    print!("{:08x}", (s.len() as u32).swap_bytes());
    for b in s.bytes() {
        print!("{b:02x}");
    }
}
fn observe(s: &str) -> Result<Transitions, ParseError> {
    let r = Transitions::parse(s);
    write(s);
    match &r {
        Err(e) => {
            print!("{:02x}", err(e));
            write(&e.to_string());
        }
        Ok(ts) => {
            print!("00{:02x}", ts.0.len());
            for t in &ts.0 {
                let mut row = [0.; 11];
                row[0] = match t.property {
                    TransitionProperty::All => 29.,
                    TransitionProperty::BorderColor => 30.,
                    TransitionProperty::Property(p) => p as u8 as f64,
                };
                row[1] = t.duration;
                row[2] = t.delay;
                let mut stops = &[][..];
                use Easing::*;
                row[3] = match &t.timing {
                    TimingFunction::Easing(e) => match e {
                        Linear => 0.,
                        Ease => 1.,
                        EaseIn => 2.,
                        EaseOut => 3.,
                        EaseInOut => 4.,
                        CubicBezier { x1, y1, x2, y2 } => {
                            row[6..10].copy_from_slice(&[*x1, *y1, *x2, *y2]);
                            5.
                        }
                        Steps { count, position } => {
                            row[4] = *count as f64;
                            row[5] = *position as u8 as f64;
                            6.
                        }
                        PiecewiseLinear(s) => {
                            stops = s;
                            row[10] = s.len() as f64;
                            7.
                        }
                    },
                    TimingFunction::Spring(c) => {
                        row[6..9].copy_from_slice(&[c.stiffness, c.damping, c.mass]);
                        8.
                    }
                };
                let n = 11 + 2 * stops.len();
                print!("{:08x}", (n as u32).swap_bytes());
                for x in row
                    .into_iter()
                    .chain(stops.iter().flat_map(|p| [p.input, p.output]))
                {
                    print!("{:016x}", x.to_bits().swap_bytes());
                }
            }
        }
    }
    println!();
    r
}
fn main() {
    tests::run();
    let _ = observe("opacity 1s linear(0, .2, .4, .6, 1)");
    for s in [
        "",
        "none 1s ease",
        "none opacity",
        "none,none",
        "ease ease",
        "a b c d e",
        "opacity 1s 2s 3s",
        "1.3e-2s all steps(+04,START)",
        "opacity 1s steps(65536)",
        "steps(0)",
        "steps(1, jump-none)",
        "color steps(1, jump-both)",
        "d 1s linear(0 80%,0.3,1 50%)",
        "opacity -exact-spring()",
        "0s -exact-spring(100, 20, 0)",
        "1e309s",
        "  \u{3000}OpAcItY\t1s\u{a0} ",
        "easé 1s",
        "d linear(0,1\u{2007}80% 99%)",
        ",",
        "o)(,d",
        "fill .2s ease 0s,",
        "all 0.1s, d 0.2s",
        "linear(1,2",
        "color steps(1,)",
        "color -exact-spring(1,2,3,4)",
        "d 1s linear(0, .5 30%, 1)",
    ] {
        let _ = observe(s);
    }
    for count in [8, 9, 10] {
        let mut v = vec!["scale 1s"; count];
        let _ = observe(&v.join(","));
        v[count - 1] = "bad 0.5s";
        let _ = observe(&v.join(","));
    }
    for count in [1, 2, 63, 64, 65, 66] {
        let _ = observe(&format!("d linear({})", vec![".5"; count].join(",")));
    }
    let mut seed = 98713u32;
    for _ in 0..100 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let p = [
            "color",
            "opacity",
            "border-color",
            "box-shadow",
            "scale",
            "d",
            "--exact-tint",
            "none",
        ][seed as usize % 8];
        let timing = [
            "steps(5,start)",
            "linear(.1, .5 20%, .6, .9)",
            "ease-in-out",
            "cubic-bezier(.42,0,.58,1)",
            "-exact-spring(1,2,4)",
        ][(seed as usize >> 8) % 5];
        let _ = observe(&format!(
            "{p} {}ms {timing} {}ms",
            seed % 500,
            (seed as i32) % 100
        ));
    }
}
