// Inputs added after automatic fault injection. Run unchanged against both crates.
use exact_kernel_style::ColorValue;
use exact_plan_kernel_helpers::decorations::face_color;

fn emit(tag: &str, data: &[u8], value: u64, expected: &[u8]) {
    let hex = |s: &[u8]| s.iter().map(|b| format!("{b:02x}")).collect::<String>();
    println!("{tag}\t{}\t{value}\t{}", hex(data), hex(expected));
}

fn main() {
    for s in [
        "\u{3000}color(--rec709 0.1 0.2 0.3)\u{3000}",
        "-exact-platform-color(web var(--x, red), blue)",
    ] {
        let tag = match face_color(s) {
            Some(ColorValue::Profiled(_)) => {
                assert!(exact_plan_kernel_helpers::bridge::role_colour(s).is_none());
                6
            }
            Some(ColorValue::Platform(_)) => 5,
            other => panic!("unexpected color for {s}: {other:?}"),
        };
        emit("profile", s.as_bytes(), tag, s.trim().as_bytes());
    }
    for s in [
        "var(--exact-accent-text, AccentColorText)",
        "VAR( --EXACT-ACCENT-TEXT,accentcolortext )",
    ] {
        let Some(ColorValue::Role(id)) = face_color(s) else {
            panic!("expected accent text for {s}");
        };
        emit("color", s.as_bytes(), 3, &u64::from(id).to_le_bytes());
    }

    use exact_kernel_style::{PropId, PropValue};
    use exact_plan_kernel_helpers::bridge::atom_face_paint;
    let input = "[18446744073709551615, -9223372036854775808, 1.50, 7e0]";
    let mut refused = vec![];
    let result = atom_face_paint(
        &exact_plan::Plan::default(),
        PropId::AtomFaces,
        PropValue::Str(input.into()),
        &mut refused,
    );
    assert!(refused.is_empty());
    let mut wire = (input.len() as u32).to_le_bytes().to_vec();
    wire.extend(input.as_bytes());
    wire.extend([0; 160]);
    let answer = result.as_str().unwrap();
    let mut out = (answer.len() as u32).to_le_bytes().to_vec();
    out.extend(answer.as_bytes());
    emit("paint", &wire, 0, &out);
    // A length declaration named "red" must not shadow the CSS color.
    let mut b = exact_plan::builder::PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, 1);
    b.theme_token("red", "", "15px", 1, &[]);
    let p = b.plan();
    let input = r#"[{"color":"red"}]"#;
    let result = atom_face_paint(p, PropId::AtomFaces, input.into(), &mut refused);
    assert!(refused.is_empty());
    let mut w = pack::Wire::default();
    w.blob(input.as_bytes());
    w.0.extend(pack::plan(p, &[]));
    let mut out = pack::Wire::default();
    out.blob(result.as_str().unwrap().as_bytes());
    emit("paint", &w.0, 0, &out.0);
}
#[allow(dead_code)]
mod analysis;
#[allow(dead_code)]
mod pack;
fn put(b: &mut Vec<u8>, s: &str) {
    b.extend(pack::word(s.len()).to_le_bytes());
    b.extend(s.as_bytes());
}
