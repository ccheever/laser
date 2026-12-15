fn main(){
    let mut last=false;
    for u in 0..=0x110000 {
        let escape=char::from_u32(u).is_some_and(|c|format!("{:?}",c.to_string()).starts_with("\"\\u{"));
        if escape!=last{print!("{}",u.to_le_bytes().map(|b|format!("\\x{b:02x}")).join(""));last=escape;}
    }
}
