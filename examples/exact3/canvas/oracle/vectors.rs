include!("layout.rs");
include!("colors.rs");
include!("pixels.rs");
include!("curves.rs");
include!("fonts.rs");
include!("images.rs");
include!("context.rs");
include!("outline.rs");
use std::io::Write;
fn literal(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for c in bytes {
        s.push_str(&format!("\\x{c:02x}"))
    }
    s.push('"');
    s
}
fn emit(kind: &str, data: &[u8], answer: &[u8]) {
    let mut file = std::io::stdout().lock();
    writeln!(file, "{kind}\t{}\t{}", literal(data), literal(answer)).unwrap();
}
use exact_canvas::list::*;
include!(env!("CASES"));
fn scan(b: &[u8]) {
    structural(b, &[]);
    emit("scan", b, &[draws_text(b) as u8]);
}
fn main() {
    layouts();
    list_api();
    colors();
    curves();
    svg_inputs();
    fonts();
    text_settings();
    image_traces();
    record_cases();
    pen_queries();
    detached_paths();
    objects();
    outlines();
    values();
    pixels();
    measured();
    lists();
    seam();
    exact_canvas::color::link_wide();
    for (_, lists) in rust_lists(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/cases.txt"
    ))) {
        for list in lists {
            layout(&list,8,512);
            scan(&list)
        }
    }
    let mut seed = 12345u32;
    scan(b"nope");
    for i in 0..64 {
        let mut w = Writer::new();
        w.op(Op::MoveTo, &[1., 2.]);
        if i % 3 == 0 {
            w.op(Op::Font, &[10., 400., 0., 100., 0., 0., 0., 0., 0., 115.]);
        } else {
            w.op(
                if i % 3 == 1 {
                    Op::StrokeText
                } else {
                    Op::FillText
                },
                &[0., 10., 1., 0., 65.],
            );
        }
        let mut bytes = w.finish();
        if i == 1 {
            scan(&bytes[..bytes.len() - 48])
        }
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let at = seed as usize % bytes.len();
        if i > 3 && i % 2 == 1 {
            bytes[at] ^= (seed >> 16) as u8;
        }
        if i > 3 && i % 5 == 0 {
            bytes.truncate(at);
        }
        scan(&bytes);
    }
}
fn structural(b: &[u8], initial: &[u32]) {
    let mut ids = initial.to_vec();
    let result = check(b, &mut ids);
    let mut answer = vec![u8::try_from(initial.len()).expect("length exceeds u8")];
    for id in initial {
        answer.extend(id.to_le_bytes());
    }
    let message = result
        .as_ref()
        .err()
        .map(|e| e.0.as_bytes().to_vec())
        .unwrap_or_default();
    let count = match result {
        Ok(n) => n as u32,
        Err(e) => {
            let s = e.0;
            let category = if s.starts_with("shorter") {
                1
            } else if s.starts_with("not a canvas") {
                2
            } else if s.starts_with("version") {
                3
            } else if s.starts_with("record at") {
                4
            } else if s.starts_with("unknown opcode") {
                5
            } else if s.contains("operands at byte") {
                6
            } else if s.contains("is truncated") {
                7
            } else if s.contains("no id") {
                8
            } else if s.contains("before it was created") {
                9
            } else if s.contains("non-finite operand") {
                10
            } else if s.contains(" operands") {
                11
            } else {
                12
            };
            0x80000000 | category
        }
    };
    answer.extend(count.to_le_bytes());
    for id in ids {
        answer.extend(id.to_le_bytes());
    }
    blob(&mut answer, &message);
    match records(b) {
        Ok(records) => {
            answer.push(0);
            for r in records {
                answer.extend((r.op as u32).to_le_bytes());
                answer.extend((u32::try_from(r.len()).expect("length exceeds u32")).to_le_bytes());
            }
        }
        Err(e) => {
            answer.push(1);
            answer.extend(e.0.as_bytes());
        }
    }
    emit("list", b, &answer);
    lend(b);
}
// The shared rows (shared/list.lsrk): list::records with each record's
// opcode, operand count and operand offset, text_at(record, 0) as scalars
// and whether every operand is finite; or Malformed's Display.
fn lend(b: &[u8]) {
    let mut answer = Vec::new();
    match records(b) {
        Ok(records) => {
            answer.push(0);
            let mut at = HEADER;
            for r in records {
                let n = r.len();
                answer.extend((r.op as u32).to_le_bytes());
                answer.extend((n as u32).to_le_bytes());
                answer.extend(((at + 8) as u32).to_le_bytes());
                let text: Vec<u32> = text_at(&r, 0).chars().map(|c| c as u32).collect();
                answer.extend((text.len() as u32).to_le_bytes());
                for c in text {
                    answer.extend(c.to_le_bytes());
                }
                answer.push(r.operands().all(f64::is_finite) as u8);
                at += 8 + 8 * n;
            }
        }
        Err(e) => {
            answer.push(1);
            answer.extend(e.to_string().as_bytes());
        }
    }
    emit("lend", b, &answer);
}
fn lists() {
    for (code, n) in [
        (99, 0),
        (1, 1),
        (41, 2),
        (70, 0),
        (71, 9),
        (90, u32::MAX),
        (61, u32::MAX),
    ] {
        let mut b = Writer::new().finish();
        b.extend(u32::to_le_bytes(code));
        b.extend(u32::to_le_bytes(n));
        structural(&b, &[]);
    }
    for v in [0u32, 2, u32::MAX] {
        let mut b = Writer::new().finish();
        b[4..].copy_from_slice(&v.to_le_bytes());
        structural(&b, &[]);
    }
    for (op, values) in [
        (Op::LineCap, vec![-0.25]),
        (Op::Composite, vec![26.]),
        (Op::ImageSmoothing, vec![0., 3.]),
        (Op::Image, vec![]),
        (Op::LineJoin, vec![f64::NAN]),
        (Op::ShadowBlur, vec![f64::NEG_INFINITY]),
        (Op::ShadowBlur, vec![-f64::from_bits(1)]),
        (Op::ShadowBlur, vec![-0.]),
        (Op::ShadowBlur, vec![0.]),
        (Op::ShadowBlur, vec![f64::from_bits(1)]),
        (Op::Pattern, vec![0., 5., 4.]),
        (Op::FillGradient, vec![1.25]),
        (Op::StrokePattern, vec![-1.]),
        (Op::Pattern, vec![1., 3., 0.]),
        (Op::LineTo, vec![12., f64::INFINITY]),
    ] {
        let mut w = Writer::new();
        w.op(Op::Image, &[5.]);
        w.op(op, &values);
        structural(&w.finish(), &[]);
    }
    // Records longer than the replay's 80 and 96 byte windows: the
    // windowed check reads the prefix in one window and the rest in parts.
    let dash: Vec<f64> = (0..20).map(|i| i as f64 + 0.5).collect();
    let mut late_nan = dash.clone();
    late_nan[15] = f64::NAN;
    let mut early_nan = dash.clone();
    early_nan[3] = f64::INFINITY;
    let mut last_nan = dash.clone();
    last_nan[19] = f64::NEG_INFINITY;
    let pixels: Vec<f64> = [0., 0., 3., 4.].into_iter().chain((0..12).map(|i| i as f64)).collect();
    let mut nan_pixel = pixels.clone();
    nan_pixel[14] = f64::NAN;
    let long_font = [10., 400., 0., 100., 0., 0., 0., 0., 0., 115., 116., 117.];
    let long_cases: Vec<Vec<(Op, Vec<f64>)>> = vec![
        vec![(Op::LineDash, dash.clone()), (Op::StrokeText, vec![0., 1., 2., 3.])],
        vec![(Op::LineDash, late_nan), (Op::MoveTo, vec![1., 2.])],
        vec![(Op::LineDash, early_nan)],
        vec![(Op::LineDash, last_nan)],
        vec![(Op::PutImageData, pixels.clone())],
        vec![(Op::PutImageData, pixels[..15].to_vec())],
        vec![(Op::PutImageData, [pixels.clone(), vec![1.]].concat())],
        vec![(Op::PutImageData, nan_pixel)],
        vec![(Op::Font, long_font[..9].to_vec()), (Op::Font, long_font.to_vec())],
        vec![(Op::Image, vec![5.]), (Op::LineDash, dash.clone()), (Op::DrawImage, vec![5., 0., 0.]), (Op::DrawImage, vec![6., 0., 0.])],
        vec![(Op::LineDash, dash.clone()), (Op::Pattern, vec![1., 9., 0.])],
        vec![(Op::FillText, (0..30).map(|i| i as f64).collect()), (Op::ShadowBlur, vec![-1.])],
        vec![(Op::PutImageData, [vec![0., 0., -3., -4.], pixels[4..].to_vec()].concat())],
        vec![(Op::Image, (0..12).map(|i| if i == 0 { 5. } else { i as f64 }).collect()), (Op::DrawImage, vec![5., 0., 0., 0., 0., 0., 0., 0., 0.])],
        vec![(Op::Image, (0..12).map(|i| if i == 0 { 5. } else { i as f64 }).collect()), (Op::DrawImage, vec![4., 0., 0., 0., 0., 0., 0., 0., 0.])],
    ];
    for ops in &long_cases {
        let mut w = Writer::new();
        for (op, args) in ops {
            w.op(*op, args);
        }
        let b = w.finish();
        scan(&b);
        let mut unknown = b.clone();
        unknown.extend(99u32.to_le_bytes());
        unknown.extend(0u32.to_le_bytes());
        structural(&unknown, &[]);
        // The same list under a wrong magic number, version intact.
        let mut magic = b.clone();
        magic[0] ^= 1;
        scan(&magic);
        for cut in [b.len() - 8, b.len() - 1, 89, 97] {
            if cut < b.len() {
                scan(&b[..cut]);
            }
        }
    }
    // An unknown object for each operation that names one, IDs that are
    // equal only after Rust's saturating conversion, zero-pixel images.
    for op in [Op::FillGradient, Op::StrokeGradient, Op::ColorStop, Op::PatternTransform,
        Op::FillPattern, Op::StrokePattern, Op::DrawImage] {
        let mut args = vec![0.; op.arity().unwrap()];
        args[0] = 7.;
        let mut w = Writer::new();
        w.op(Op::Image, &[5.]);
        w.op(op, &args);
        structural(&w.finish(), &[]);
    }
    for (made, named) in [(0., -5.), (0., -0.5), (4294967295., 1e10), (4294967295., 4294967296.), (3., 3.75)] {
        let mut w = Writer::new();
        w.op(Op::Image, &[made]);
        w.op(Op::DrawImage, &[named, 0., 0., 0., 0., 0., 0., 0., 0.]);
        structural(&w.finish(), &[]);
    }
    for args in [vec![0., 0., 0., 0.], vec![0., 0., 0., 5.], vec![0., 0., -1., -1.], vec![0., 0., 2., 0.5, 9.], vec![0., 0., 1.]] {
        let mut w = Writer::new();
        w.op(Op::PutImageData, &args);
        structural(&w.finish(), &[]);
    }
    // Header failures keep the IDs of earlier lists.
    let mut version = Writer::new().finish();
    version[4] = 2;
    for bytes in [vec![], b"nope".to_vec(), b"nope!!!!".to_vec(), version] {
        structural(&bytes, &[3, 4]);
    }
    // A text record with no operands as the last eight bytes.
    for code in [61u32, 62] {
        let mut bytes = Writer::new().finish();
        bytes.extend(code.to_le_bytes());
        bytes.extend(0u32.to_le_bytes());
        scan(&bytes);
    }
    let bad_cases = include!(env!("BAD_CASES"));
    for (ops, seed_ids) in bad_cases {
        let mut w = Writer::new();
        for (op, args) in *ops {
            w.op(*op, args);
        }
        structural(&w.finish(), seed_ids);
    }
    let mut w = Writer::new();
    w.op(Op::FillGradient, &[7.]);
    structural(&w.finish(), &[]);
    let mut w = Writer::new();
    w.op(Op::LinearGradient, &[7., 0., 0., 1., 1.]);
    w.op(Op::FillGradient, &[7.]);
    let bytes = w.finish();
    for i in 0..=bytes.len() {
        structural(&bytes[..i], &[]);
    }
    let mut bytes = Writer::new().finish();
    bytes.extend(41u32.to_le_bytes());
    bytes.extend(3u32.to_le_bytes());
    structural(&bytes, &[]);
    for code in 0..90 {
        if let Some(op) = Op::from_code(code) {
            let mut w = Writer::new();
            let values: Vec<_> = (0..op.arity().unwrap_or(0)).map(|i| (i+1) as f64).collect();
            w.op(op, &values);
            let data = w.finish();
            structural(&data, &[1]);
            emit("write", &data[8..], &data);
        }
    }
}
fn blob(a: &mut Vec<u8>, b: &[u8]) {
    a.extend((u32::try_from(b.len()).expect("length exceeds u32")).to_le_bytes());
    a.extend(b);
}
fn seam() {
    use exact_canvas::seam::*;
    let mut inputs = vec![
        r#"{"lists":["RUMyRAEAAAA="],"frame":true,"error":"TypeError: \"x\" é é","notes":[]}"#
            .to_owned(),
        r#"{"lists":[],"frame":false,"error":null,"notes":["n"]}"#.to_owned(),
    ];
    for error in [
        "😀", "界",
        r"\ud83d\ud83d",
        r"\ud83d\u0001 tail",
        r"\u+041", r"\u1+23", r"\u12+3", r"\u123+", r"\u1234",
        r"\ud83dA",
        r"\ud83d\ude00",
        r"\t\n\r\f\b\\",
    ] {
        inputs.push(format!(
            r#"{{"lists":[],"frame":false,"error":"{error}","notes":[]}}"#
        ));
    }
    for s in [
        "\x0c{}",
        "{\"frame\"\x0c:true}",
        "{\"frame\":\x0ctrue}",
        "{\"frame\":\x0btrue}",
        "{}junk",
        r#"{"error":"\éabc"}"#,
        r#"{"error":"\é"}"#,
        "",
        "[]",
        "{",
        "{ \"frame\":}",
        "{\"f\":1}",
        r#"{"error":"\u0"}"#,
        r#"{"error":"\u0099"#,
        r#"{"error":"\uXXXX"}"#,
        r#"{"notes":["a" "b"]}"#,
        r#"{"notes":["a"],"notes":["b","😀"]}"#,
        r#"{"lists":["!"]}"#,
        r#"{"error":"oops"#,
        r#"{"error":"a\"#,
        r#"{"frame":false!"#,
        r#"{"lists":["TQ==","YWI","AAECAw=="],"error":"OK"}"#,
        r#"{"notes":["a",]}"#,
        r#"{"lists":["TQ==",]}"#,
        r#"{"notes":[,"a"]}"#,
        r#"{"frame":true,}"#,
        r#"{"error":null,}"#,
        r#"{"frame":true,"notes":["߿ࠀ","߿ࠀ","ￜ�"],"error":"߿ࠀ"}"#,
        r#"{"notes":["αβγδεζηθικλμνξοπρστυφχψω߿߿ࠀࠀ"]}"#,
        r#"{"lists":["YWJjZ","Lw","Wg"],"frame":false}"#,
        r#"{"frame":false,"notes":["a","b","c"],"error":null,"lists":[] x"#,
        r#"{"frame":false,"notes":["a","b","c"],"error":null,"lists":[],"frame":tru}"#,
        r#"{"frame":false,"notes":["a","b","c"],"error":null,"lists":[],"frame":nul}"#,
        r#"{"frame":false,"notes":["a","b","c"],"error":nul}"#,
        r#"{"error":null"#,
        r#"{"error":nul"#,
        r#"{"frame":true"#,
        r#"{"frame":tru"#,
        r#"{"frame":false"#,
        r#"{"frame":fals"#,
    ] {
        inputs.push(s.to_owned());
    }
    let mut seed = 75431u32;
    for _ in 0..40 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        inputs.push(format!(
            r#"{{"error":"\u{:04x}","notes":["{}"]}}"#,
            seed & 65535,
            seed
        ));
    }
    // Late syntax errors, so a part that starts past byte 0 reports one.
    for pad in [11, 20, 31] {
        inputs.push(" ".repeat(pad) + "{123");
        inputs.push(format!("{}{{\"frame\":true x", " ".repeat(pad)));
    }
    for s in inputs {
        let mut a = vec![];
        match reply(&s) {
            Err(e) => {
                a.push(1);
                a.extend(e.as_bytes());
            }
            Ok(r) => {
                a.push(0);
                a.push(r.frame as u8);
                if let Some(e) = r.error {
                    blob(&mut a, e.as_bytes())
                } else {
                    a.extend(u32::MAX.to_le_bytes());
                }
                a.extend((u32::try_from(r.lists.len()).expect("length exceeds u32")).to_le_bytes());
                for list in r.lists {
                    blob(&mut a, &list);
                }
                a.extend((u32::try_from(r.notes.len()).expect("length exceeds u32")).to_le_bytes());
                for note in r.notes {
                    blob(&mut a, note.as_bytes());
                }
            }
        }
        emit("reply", s.as_bytes(), &a);
    }
    for s in [
        "", "9999", "09", "YWI", "A", "AA", "==", "A=B=C=D", "AAECAw==", "/+/+", "!", "é",
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/",
        "Z", "z", "9", "/", "+", "YWJjZ", "YWJj/", "YWJjz", "YWJj9",
        "YWJj@", "YWJj[", "YWJj`", "YWJj{", "YWJj:", "YWJj,", "YWJj*", "YWJj.", "YWJj-",
        "@", "[", "`", "{", ":",
    ] {
        let a = base64_decode(s)
            .map(|b| [vec![0], b].concat())
            .unwrap_or_else(|e| [vec![1], e.into_bytes()].concat());
        emit("base64", s.as_bytes(), &a);
    }
}
include!("values.rs");
