// Run once against the observed adapter and once with every call bypassed.
fn main() {
    let mut cases = 0;
    let mut missed = 0;
    macro_rules! probe {
        ($name:literal, $e:expr) => {{
            let expected = {
                use pin::*;
                $e
            };
            num_k::take();
            let actual = {
                use subject::*;
                $e
            };
            assert_eq!(actual, expected, "{}", stringify!($e));
            cases += 1;
            if !num_k::take().contains(&$name) {
                missed += 1;
                eprintln!("missing {} for {}", $name, stringify!($e));
            }
        }};
    }
    probe!("num_civil", date::civil(-719469));
    probe!("num_parse_f64", parse_f64("-0").unwrap().to_bits());
    probe!("num_parse_f32", parse_f32("-0").unwrap().to_bits());
    probe!("num_parse_f32", parse_f32("!").is_err());
    probe!("num_parse_f64", parse_f64("").is_err());
    probe!("num_is_css_number", is_css_number("3e+2"));
    probe!("num_css_f32", css_f32("-.7").map(f32::to_bits));
    probe!("num_css_f64", css_f64("1e-5").map(f64::to_bits));
    probe!("num_css_percent", css_percent("3%").map(f64::to_bits));
    probe!("num_roundtrip_basis_points", roundtrip_basis_points(-1.5));
    probe!("num_error", format!("{:>30}", parse_f64("").unwrap_err()));
    probe!("num_error", format!("{:#?}", parse_f32("!").unwrap_err()));
    probe!("num_js", js(-0.1));
    probe!("num_push_js", {
        let mut s = String::from("a");
        push_js(-0.1, &mut s);
        s
    });
    for (d, f) in [
        (-0.0, -0.0),
        (f64::INFINITY, f32::INFINITY),
        (f64::NEG_INFINITY, f32::NEG_INFINITY),
        (f64::NAN, f32::NAN),
        (f64::from_bits(1), f32::from_bits(1)),
        (3.14, -0.5),
    ] {
        probe!("num_roundtrip_basis_points", roundtrip_basis_points(f));
        probe!("num_js", js(d));
        probe!("num_push_js", {
            let mut s = "x".to_owned();
            push_js(d, &mut s);
            s
        });
        probe!("num_format", Shortest(d).to_string());
        probe!("num_format", Shortest32(f).to_string());
        probe!("num_format", Fixed(d, 4).to_string());
        probe!("num_format", Exponent(d).to_string());
        probe!("num_debug", format!("{:?}", Shortest(d)));
        probe!("num_debug", format!("{:?}", Shortest32(f)));
        probe!("num_debug", format!("{:?}", Fixed(d, 3)));
        probe!("num_debug", format!("{:?}", Exponent(d)));
        probe!("num_debug", format!("{:?}", ShortestDebug(d)));
        probe!("num_piece", {
            let mut s = String::new();
            Shortest(d).push_to(&mut s);
            s
        });
        probe!("num_piece", {
            let mut s = String::new();
            Shortest32(f).push_to(&mut s);
            s
        });
    }
    macro_rules! pieces {
        ($($piece:expr),*) => {$(
            probe!("num_piece", {let mut s="a".to_owned(); Piece::push_to(&$piece,&mut s);s});
        )*}
    }
    pieces!(
        "α",
        "é".to_owned(),
        std::rc::Rc::<str>::from("Ω"),
        true,
        '🚀',
        1u8,
        2u16,
        3u32,
        4u64,
        5usize,
        -1i32,
        -2i64,
        -3isize
    );
    probe!("num_piece", {
        let mut s = String::new();
        Piece::push_to("λ", &mut s);
        s
    });
    probe!("num_plan", fill("a{}{}", &[&true]));
    probe!("num_plan", {
        let mut s = String::new();
        fill_into(&mut s, "{{{}}}", &[&3u8]);
        s
    });
    probe!("num_plan", text!("λ{}", 1u8));
    probe!("num_plan", {
        let mut s = "λ".to_owned();
        push_text!(&mut s, "{}", true);
        s
    });
    println!("probes={cases} missed={missed}");
    if missed != 0 {
        std::process::exit(3);
    }
}
