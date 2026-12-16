// Observe each result twice. Negative controls return the stock answer
// after the adapter call so the native symbol still appears in the trace.
fn main() {
    let mut cases = 0;
    let mut missed = 0;
    let mut unchanged = 0;
    let mut entries = std::collections::BTreeSet::new();
    macro_rules! probe {
        ($entry:literal, $name:literal, $e:expr) => {{
            let expected = {
                use pin::*;
                $e
            };
            let invoke = || {
                let answer = {
                    use subject::*;
                    $e
                };
                if option_env!("NUM_BYPASS") == Some($entry) {
                    use pin::*;
                    $e
                } else {
                    answer
                }
            };
            num_k::begin($name, false);
            let actual = invoke();
            assert_eq!(actual, expected, "{}", stringify!($e));
            entries.insert($entry);
            cases += 1;
            if !num_k::hit() {
                missed += 1;
                eprintln!("missing {}", $entry);
            }
            num_k::begin($name, true);
            if invoke() == expected || !num_k::hit() {
                unchanged += 1;
                eprintln!("discard {}", $entry);
            }
        }};
    }
    probe!("civil", "num_civil", date::civil(-719469));
    probe!(
        "parse_f64",
        "num_parse_f64",
        parse_f64("-0").unwrap().to_bits()
    );
    probe!(
        "parse_f32",
        "num_parse_f32",
        parse_f32("-0").unwrap().to_bits()
    );
    probe!("parse_f32", "num_parse_f32", parse_f32("!").is_err());
    probe!("parse_f64", "num_parse_f64", parse_f64("").is_err());
    probe!("is_css_number", "num_is_css_number", is_css_number("3e+2"));
    probe!("css_f32", "num_css_f32", css_f32("-.7").map(f32::to_bits));
    probe!("css_f64", "num_css_f64", css_f64("1e-5").map(f64::to_bits));
    probe!(
        "css_percent",
        "num_css_percent",
        css_percent("3%").map(f64::to_bits)
    );
    probe!(
        "roundtrip_basis_points",
        "num_roundtrip_basis_points",
        roundtrip_basis_points(-1.5)
    );
    probe!(
        "Display.ParseFloatError",
        "num_error",
        format!("{:>30}", parse_f64("").unwrap_err())
    );
    probe!(
        "Debug.ParseFloatError",
        "num_error",
        format!("{:#?}", parse_f32("!").unwrap_err())
    );
    probe!("js", "num_js", js(-0.1));
    probe!("push_js", "num_push_js", {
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
        probe!(
            "roundtrip_basis_points",
            "num_roundtrip_basis_points",
            roundtrip_basis_points(f)
        );
        probe!("js", "num_js", js(d));
        probe!("push_js", "num_push_js", {
            let mut s = "x".to_owned();
            push_js(d, &mut s);
            s
        });
        probe!("Display.Shortest", "num_format", Shortest(d).to_string());
        probe!(
            "Display.Shortest32",
            "num_format",
            Shortest32(f).to_string()
        );
        probe!("Display.Fixed", "num_format", Fixed(d, 4).to_string());
        probe!("Display.Exponent", "num_format", Exponent(d).to_string());
        probe!("Debug.Shortest", "num_debug", format!("{:?}", Shortest(d)));
        probe!(
            "Debug.Shortest32",
            "num_debug",
            format!("{:?}", Shortest32(f))
        );
        probe!("Debug.Fixed", "num_debug", format!("{:?}", Fixed(d, 3)));
        probe!("Debug.Exponent", "num_debug", format!("{:?}", Exponent(d)));
        probe!(
            "Debug.ShortestDebug",
            "num_debug",
            format!("{:?}", ShortestDebug(d))
        );
        probe!("Piece.Shortest", "num_piece", {
            let mut s = String::new();
            Shortest(d).push_to(&mut s);
            s
        });
        probe!("Piece.Shortest32", "num_piece", {
            let mut s = String::new();
            Shortest32(f).push_to(&mut s);
            s
        });
    }

    macro_rules! pieces {
        ($($id:literal => $piece:expr),*) => {$(
            probe!($id,"num_piece", {let mut s="a".to_owned(); Piece::push_to(&$piece,&mut s);s});
        )*}
    }
    pieces!(
        "Piece.ref" => "α", "Piece.String" => "é".to_owned(),
        "Piece.Rc" => std::rc::Rc::<str>::from("Ω"), "Piece.bool" => true,
        "Piece.char" => '🚀', "Piece.u8" => 1u8, "Piece.u16" => 2u16,
        "Piece.u32" => 3u32, "Piece.u64" => 4u64, "Piece.usize" => 5usize,
        "Piece.i32" => -1i32, "Piece.i64" => -2i64, "Piece.isize" => -3isize
    );
    probe!("Piece.str", "num_piece", {
        let mut s = String::new();
        Piece::push_to("λ", &mut s);
        s
    });
    probe!("fill", "num_plan", fill("a{}{}", &[&true]));
    probe!("fill_into", "num_plan", {
        let mut s = String::new();
        fill_into(&mut s, "{{{}}}", &[&3u8]);
        s
    });
    probe!("text", "num_plan", text!("λ{}", 1u8));
    probe!("push_text", "num_plan", {
        let mut s = "λ".to_owned();
        push_text!(&mut s, "{}", true);
        s
    });

    for id in entries {
        println!("entry {id}");
    }
    println!("probes={cases} missed={missed} unchanged={unchanged}");
    if missed != 0 {
        std::process::exit(3);
    }
    if unchanged != 0 {
        std::process::exit(4);
    }
}
