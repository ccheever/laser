// Encode transitions between printable and escaped scalar ranges.
fn main(){
    let mut escaped=false;
    for n in 0..=0x10ffff {
        let Some(ch)=char::from_u32(n) else {continue};
        let next=format!("{:?}",ch.to_string()).starts_with("\"\\u{");
        if next!=escaped {
            for byte in &n.to_le_bytes()[..3]{print!("\\x{byte:02x}")}
            escaped=next;
        }
    }
}
