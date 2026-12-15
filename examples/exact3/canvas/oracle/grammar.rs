// The original crate supplies the answers. This adapter only unpacks
// bytes and status tags from K into Rust values for comparison.
extern crate self as port_canvas;
use exact_canvas::{color, font, seam, Context2d, Path2d};
mod decoded {
    use exact_canvas::seam::SeamReply;
    include!("adapter/seam.rs");
}

fn seam_cases(i: u32, r: u32) {
    const DIGITS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";
    let mut s = String::new();
    let mut x = r;
    for _ in 0..(r % 37) {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        s.push(DIGITS[(x % 65) as usize] as char);
    }
    match i % 11 {
        0 => s.push(char::from((i % 256) as u8)),
        1 => s.push_str("=="),
        2 => s.push_str("=\n"),
        _ => {}
    }
    assert_eq!(
        decoded::base64_decode(&s),
        seam::base64_decode(&s),
        "base64 {i} {s:?}"
    );
    let note = [
        "",
        "a",
        "\\u0041",
        "\\ud83d\\ude00",
        "\\uD800",
        "é",
        "\\q",
        "\t",
        "\\n",
        "\\\\",
        "☃",
    ][(r % 11) as usize];
    let mut json = format!(
        r#"{{"lists":["{}","YQ=="],"notes":["{note}{i}"],"frame":{},"error":null}}"#,
        s,
        i % 2 == 0
    );
    match i % 13 {
        0 => json = format!(r#"{{"notes":[["{i}"]]}}"#),
        1 => json = format!(r#"{{"error":"{note}{i}","frame":false,"frame":true}}"#),
        2 => json = format!(r#"{{"unknown{i}":{{}}}}"#),
        3 => json = json.chars().take((r % 64) as usize).collect(),
        4 => json.push_str(" junk"),
        5 => json = format!("\x0c{{\"frame\"\x0c:\x0ctrue,\"notes\":[\"{i}\"]}}"),
        6 => json = format!("{{\"frame\":\x0btrue,\"notes\":[\"{i}\"]}}"),
        _ => {}
    }
    assert_eq!(
        decoded::reply(&json),
        seam::reply(&json),
        "reply {i} {json:?}"
    );
}

fn font_cases(i: u32, r: u32, dst: &mut [u8], tmp: &mut [u8]) {
    let unit = [
        "px", "PX", "em", "ex", "ch", "pt", "q", "in", "cm", "pc", "mm", "%", "", "rem",
    ][(r as usize >> 16) % 14];
    let number = match i % 10 {
        0 => format!("1e{}{}", "0".repeat((r % 210) as usize), r % 90),
        1 => format!("-{}.{}", r % 500, i),
        2 => format!("+{}e-{}", i, r % 400),
        3 => format!("{}.e+{}", i, r % 300),
        4 => format!(".{r}"),
        5 => format!("{i}\0"),
        6 => format!("{}{i}", "0".repeat((r % 180) as usize)),
        _ => format!("{}", r % 10000),
    };
    let length = format!("{number}{unit}");
    let percent = i % 2 == 0;
    let k = ffi::canvas_length_px(length.as_bytes(), percent).unwrap();
    assert_eq!(
        (!k.is_nan()).then(|| k.to_bits()),
        font::length_px(&length, percent).map(f64::to_bits),
        "length {i} {length:?}"
    );
    let spacing = if i % 3 == 0 {
        format!("\u{2003}{length}\t")
    } else {
        length.clone()
    };
    let ctx = Context2d::new();
    ctx.set_letter_spacing("3px");
    ctx.set_letter_spacing(&spacing);
    let mut terms = [0.; 2];
    let n = ffi::canvas_spacing(
        spacing.as_bytes(),
        &mut terms,
        &mut dst[..spacing.len() + 32],
    )
    .unwrap() as usize;
    let actual = if n == 0 { b"3px" as &[u8] } else { &dst[..n] };
    assert_eq!(
        actual,
        ctx.letter_spacing().as_bytes(),
        "spacing {i} {spacing:?}"
    );
    let prefix = [
        "",
        "italic ",
        "bold small-caps ",
        "oblique 10deg ",
        "500 ",
        "normal ",
        "700 italic ",
        "invalid ",
    ][(r % 8) as usize];
    let family = [
        "serif",
        "'Times New Roman', sans-serif",
        "a,b",
        "\"a\\\"b\"",
        "é",
        "'",
        "A ,",
        "a\nb",
        "",
    ][((r >> 8) % 9) as usize];
    let line = if i % 7 == 0 { "/1.5" } else { "" };
    let css = format!("{prefix}{length}{line} {family}");
    let n = ffi::canvas_parse_font(css.as_bytes(), dst).unwrap() as usize;
    if let Some(f) = font::parse(&css) {
        let mut words = vec![f.style, f.caps];
        words.extend(f.weight.to_le_bytes());
        words.extend(f.stretch.to_le_bytes());
        words.extend(f.size.to_le_bytes());
        words.extend(u32::try_from(f.families.len()).unwrap().to_le_bytes());
        for family in &f.families {
            words.extend(u32::try_from(family.len()).unwrap().to_le_bytes());
            words.extend(family.as_bytes());
        }
        assert_eq!(&dst[..n], words, "font {i} {css:?}");
        let written = ffi::canvas_serialize_font(&dst[..n], false, tmp).unwrap() as usize;
        assert_eq!(
            &tmp[..written],
            f.serialize().as_bytes(),
            "serialize {i} {css:?}"
        );
    } else {
        assert_eq!(n, 0, "font {i} {css:?}")
    }
}

fn color_cases(i: u32, r: u32, dst: &mut [u8]) {
    let a = r % 300;
    let b = (r >> 8) % 256;
    let c = (r >> 16) % 256;
    let css = match i % 12 {
        0 => format!("#{r:08x}"),
        1 => format!("rgb({a}, {b}, {c})"),
        2 => format!("hsl({r}deg {b}% {c}%)"),
        3 => format!("hwb({a} {b}% {c}% / .{i})"),
        4 => format!("color(display-p3 .{a} .{b} .{c})"),
        5 => format!("oklch({a}% .{b} {c})"),
        6 => format!("lab({a}% {b} -{c})"),
        7 => format!("rgba({a},{b},{c},0.{r})"),
        8 => format!("color(srgb .{a} .{b} .{c} / .{i})"),
        9 => format!("rgb({a}\n{b}% {c}% / {i}%)"),
        10 => format!("rgb({r}"),
        _ => format!("#{:06x}", r & 0xffffff),
    };
    for exact in [false, true] {
        let mut rgba = [0.; 4];
        let result = ffi::canvas_parse_color(css.as_bytes(), true, exact, &mut rgba, dst).unwrap();
        let reference = if exact {
            color::parse_exact(&css)
        } else {
            color::parse(&css)
        };
        let (tag, operands) = match reference {
            None => (0, None),
            Some(color::Parsed::Current) => (3, None),
            Some(color::Parsed::Color(v)) => (1, Some(v.operands())),
            Some(color::Parsed::Wide(v, text)) => {
                assert_eq!(
                    &dst[..(result >> 32) as usize],
                    text.as_bytes(),
                    "color text {i} {css:?}"
                );
                (2, Some(v.operands()))
            }
        };
        assert_eq!(result as u32, tag, "color {i} {css:?}");
        if let Some(ref v) = operands {
            for j in 0..4 {
                assert_eq!(
                    rgba[j].to_bits(),
                    v[j].to_bits(),
                    "color {i} {css:?} channel {j}"
                )
            }
        }
    }
}

fn path_cases(i: u32, r: u32, dst: &mut [u8], tmp: &mut [u8]) {
    let x = r % 400;
    let y = (r >> 16) % 300;
    let tail = match i % 9 {
        0 => format!("a{x} 5 0 0 1 3 {y}"),
        1 => format!("h{x} v-{y}z"),
        2 => format!("C1 2 3 4 {x} {y}S3 2 1 0"),
        3 => format!("Q{x} 1 {y} 4 T2 3"),
        4 => format!("L{x},{y}e"),
        5 => format!("l.{x} -.{y} z"),
        6 => format!("A2 3 15 2 1 {x} {y}"),
        _ => format!("L{x} {y}"),
    };
    let s = format!("M{} {} {tail}", r % 71, i % 90);
    let ctx = Context2d::new();
    ctx.stroke_with_path(&Path2d::new_with_path_string(&s));
    let mut outline = [0; 12];
    let n =
        ffi::canvas_path_string(s.as_bytes(), tmp, &mut outline, &mut [0.; 4]).unwrap() as usize;
    let m = ffi::canvas_detached_paint(
        &tmp[..n],
        &outline,
        &[1., 0., 0., 1., 0., 0.],
        86,
        &[],
        false,
        true,
        dst,
    )
    .unwrap() as usize;
    assert_eq!(&dst[..m], ctx.take_lists().concat(), "path {i} {s:?}");
}

fn list_cases(i: u32, r: u32, dst: &mut [u8]) {
    let mut w = Writer::new();
    w.op(Op::MoveTo, &[r as f64, i as f64]);
    w.op(Op::FillText, &[0., 10., 1., 0., 65.]);
    let mut s = w.finish();
    match i % 6 {
        0 => s[8] = (i / 6) as u8,
        1 => s.truncate((r as usize) % s.len()),
        2 => s[12..16].copy_from_slice(&r.to_le_bytes()),
        3 => s.push(0xff),
        4 => {
            let j = r as usize % s.len();
            s[j] ^= (r >> 11) as u8;
        }
        _ => {}
    }
    assert_eq!(
        ffi::canvas_draws_text(&s).unwrap(),
        draws_text(&s),
        "text {i} {s:?}"
    );
    let mut ids = vec![];
    let mut meta = [0; 2];
    let mut seen = [0; 32];
    let answer = ffi::canvas_index(&s, true, &mut seen, 0, &mut [], dst, &mut meta).unwrap();
    let expected = check(&s, &mut ids).map_err(|e| e.0);
    let actual = if (answer as u32) >= 0x80000000 {
        Err(String::from_utf8(dst[..meta[1] as usize].to_vec()).unwrap())
    } else {
        Ok(answer as u32 as usize)
    };
    assert_eq!(actual, expected, "list {i} {s:?}");
    assert_eq!(ids, &seen[..(answer >> 32) as usize], "ids {i} {s:?}");
    let result = ffi::canvas_index(&s, false, &mut [], 0, &mut seen, dst, &mut meta).unwrap();
    let k = if (result as u32) >= 0x80000000 {
        Err(String::from_utf8(dst[..meta[1] as usize].to_vec()).unwrap())
    } else {
        Ok(result as u32 as usize)
    };
    assert_eq!(
        k,
        records(&s).map(|v| v.len()).map_err(|e| e.0),
        "records {i} {s:?}"
    );
}

fn grammar() {
    let mut x = 0xb107c0deu32;
    let mut dst = vec![0; 8192];
    let mut tmp = vec![0; 8192];
    color::link_wide();
    let mut count = 0;
    for i in 0..1_000_000 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        seam_cases(i, x);
        font_cases(i, x, &mut dst, &mut tmp);
        color_cases(i, x, &mut dst);
        path_cases(i, x, &mut dst, &mut tmp);
        list_cases(i, x, &mut dst);
        count += 1;
    }
    println!("{count} generated inputs each: base64 reply length_px spacing font color color_exact svg records check draws_text");
}
