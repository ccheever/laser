// Inputs added after automatic fault injection. Run unchanged against both crates.
use exact_kernel_style::ColorValue;
use exact_plan_kernel_helpers::decorations::face_color;

fn emit(tag: &str, data: &[u8], value: u64, expected: &[u8]) {
    let hex = |s: &[u8]| s.iter().map(|b| format!("{b:02x}")).collect::<String>();
    println!("{tag}\t{}\t{value}\t{}", hex(data), hex(expected));
}

fn main() {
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
}
