// A sorted table of scalar ranges that Rust string Debug prints as \u{...}.
fn main(){
    let mut ranges=String::new();
    let mut first=None;
    for i in 0..=0x110000 {
        if char::from_u32(i).is_some_and(|c|format!("{:?}",c.to_string()).starts_with("\"\\u{")) {
            first.get_or_insert(i);
        } else if let Some(start)=first.take(){
            for value in [start,i] {
                for b in value.to_le_bytes().iter().take(3){ranges.push_str(&format!("\\x{b:02x}"));}
            }
        }
    }
    println!("\tlet ranges=b\"{ranges}\"");
}
