mod k {
    include!(env!("LANE_ABI"));
}
mod parts {
    use super::k;
    include!("adapter/parts.rs");
}
fn main() {
    let text = "abc🌎@00000000\\\"\n".repeat(12000);
    let mut fields = parts::Fields::default();
    let quoted = fields.lend(&text, true);
    let raw = fields.lend(&text, false);
    let frame = format!("\"{quoted}\"/{raw}");
    assert_eq!(
        fields.expand(frame.as_bytes()),
        format!("{text:?}/{text}").as_bytes()
    );
    println!("{}", text.len());
}
