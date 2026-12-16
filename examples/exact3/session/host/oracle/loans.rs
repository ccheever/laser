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
    let quoted = fields.lend(&text);
    let frame = format!("\"{quoted}\"");
    assert_eq!(
        fields.expand(frame.as_bytes()),
        format!("{text:?}").as_bytes()
    );
    println!("{}", text.len());
}
