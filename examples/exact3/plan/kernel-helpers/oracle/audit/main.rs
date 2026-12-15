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
}
