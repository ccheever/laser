use contract_syntax::TemplatePart as GeometryPart;

fn geometry_form(value: Expr) -> Attr {
    Attr {
        name: "clip-path".into(),
        value,
        span: Span::at(1, 1, 1, 1),
        written: true,
    }
}
fn geometry_shape(a: &Attr) -> Vec<u8> {
    let Some((inset, radius)) = crate::attrs::attribute_geometry(a) else {
        return vec![];
    };
    let mut result = Vec::with_capacity(32);
    for value in [inset, radius] {
        let at = value.span().line;
        let (bits, splice) = if at >= 100 {
            ((at - 100) as u64, 1u64)
        } else {
            let Expr::Number(n, s) = value else {
                panic!("unexpected literal")
            };
            assert_eq!(s, a.span);
            (if n.is_nan() { f64::NAN.to_bits() } else { n.to_bits() }, 0)
        };
        result.extend(bits.to_le_bytes());
        result.extend(splice.to_le_bytes());
    }
    result
}
fn geometry_vector(a: &Attr) {
    let input = crate::attribute_projection::geometry_input(a);
    answer(
        "geometry",
        format!(
            "cl_attributes_geometry_case(input:{},expected:{})",
            lit(input.data),
            lit(geometry_shape(a))
        ),
    );
}
fn geometry_template(n: f64, radius: bool) -> Attr {
    let v = GeometryPart::Expr(Expr::Number(n, Span::at(101, 1, 1, 1)));
    let dynamic = GeometryPart::Expr(Expr::Ident("edge".into(), Span::at(103, 1, 1, 1)));
    let mut parts = vec![
        GeometryPart::Text(if radius {
            "inset(0 round ".into()
        } else {
            "inset(".into()
        }),
        v,
    ];
    if !radius {
        parts.extend([GeometryPart::Text("px round ".into()), dynamic]);
    }
    parts.push(GeometryPart::Text("px)".into()));
    geometry_form(Expr::Template(parts, Span::default()))
}
#[test]
fn geometry_edges() {
    let span = Span::default();
    for s in [
        "",
        "inset()",
        "inset(0)",
        "inset(1)",
        "inset(@px)",
        "inset(+0)",
        "inset(-0px round -0px)",
        "inset(-1.25px round 2px)",
        "inset(NaNpx)",
        "inset(infpx)",
        "inset(-infpx)",
        "inset(1px round)",
        "inset(0 round 0 round 0)",
        "inset(0 ROUND 1px)",
        "inset(1e-45px)",
        "inset(1.0000000596046448px)",
        "inset(0 round -1px)",
        "inset(0 round 1px extra)",
        "inset(0\u{b}round 1px)",
        "\u{2003}inset(\n0\t round \x0c2px )\u{85}",
        "inset(0\0)",
        "inset(1e39px)",
        "inset(1px)z",
        "INSET(1px)",
        "inset(0px",
        "inset(0\u{a0}round 1px)",
    ] {
        geometry_vector(&geometry_form(Expr::Str(s.into(), span)));
    }
    for n in [
        0.,
        -0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -f64::from_bits(1),
        -0.1,
        1.,
    ] {
        for radius in [false, true] {
            geometry_vector(&geometry_template(n, radius))
        }
    }
    geometry_vector(&geometry_form(Expr::Ident("x".into(), span)));
    geometry_vector(&geometry_form(Expr::Template(
        vec![GeometryPart::Text("inset(0@)".into())],
        span,
    )));
}

#[test]
fn generated_geometry() {
    use std::{
        fs::File,
        io::{BufReader, BufWriter, Read, Write},
    };
    let mode = std::env::var("CL_ATTR_SKIP").unwrap_or_default();
    if !mode.is_empty() && mode != "control" {
        return;
    }
    let path = std::env::var_os("CL_ATTR_CASES").unwrap();
    let mut reference = mode
        .is_empty()
        .then(|| BufWriter::new(File::create(&path).unwrap()));
    let mut compare = (mode == "control").then(|| BufReader::new(File::open(&path).unwrap()));
    let span = Span::default();
    let mut seed = 0x9e3779b9_u32;
    let mut count = 0;
    for i in 0..1_000_000u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = seed as usize;
        let a = if i % 17 == 0 {
            geometry_template(f64::from_bits(((seed as u64) << 32) | i as u64), i % 2 == 0)
        } else {
            let between = [" ", "\n", "\t", "\x0c", "  ", "\r\n", "\u{a0}", "\x0b"][(x >> 8) & 7];
            let head = [
                "inset(", "inset(", "inset(", "inset(", "inset(", "inset(", "inset((", "inset(@",
            ][(x >> 11) & 7];
            let end = [")", ")", ")", ")", ")\n", ")\u{2003}", ")\0", ""][(x >> 14) & 7];
            let unit = ["px", "px", "px", "px", "px", "px", "PX", ""][(x >> 17) & 7];
            let sign = ["", "+", "", "-"][(x >> 20) & 3];
            let value = match x % 16 {
                0 => "0".into(),
                1 => "NaN".into(),
                2 => "Inf".into(),
                3 => String::new(),
                4 => format!("{}{}{}", i, char::from((i & 31) as u8), x),
                5 => format!("{}.{}e{}", x, i, (x % 100) as i32 - 60),
                _ => format!("{sign}{}.{:05}", x % 10000, i % 100000),
            };
            let tail = match (x >> 24) & 7 {
                0..=2 => String::new(),
                3 => format!("{between}round{between}0"),
                4 => format!(" round {sign}{}px", x % 321),
                5 => format!(" round {i}e-42px"),
                6 => " round (1px)".into(),
                _ => " round 0 1px".into(),
            };
            let s = if i == 1 {
                format!("inset(0.{}1px)", "0".repeat(65535))
            } else {
                format!("{head}{value}{unit}{tail}{end}")
            };
            geometry_form(Expr::Str(s, span))
        };
        let row = geometry_shape(&a);
        if let Some(writer) = &mut reference {
            writer.write_all(&[u8::try_from(row.len()).unwrap()]).unwrap();
            writer.write_all(&row).unwrap();
        }
        if let Some(reader) = &mut compare {
            let mut size = [0; 1];
            reader.read_exact(&mut size).unwrap();
            let mut expected = [0; 32];
            let want = &mut expected[..size[0] as usize];
            reader.read_exact(want).unwrap();
            assert_eq!(
                row.as_slice(),
                want,
                "seed 0x9e3779b9 input {i} {:?}",
                a.value
            );
        }
        count += 1;
    }
    if let Some(mut writer) = reference {
        writer.flush().unwrap()
    }
    if let Some(mut reader) = compare {
        assert_eq!(reader.read(&mut [0]).unwrap(), 0)
    }
    println!("\nATTR_GEOMETRY {count}");
}
