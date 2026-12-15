// Debug for a Rust string escapes a different set from char literals.
fn main(){
    let mut escaped=false;
    let mut count=0;
    print!("const FORMA_ESCAPES: Slice[u8]=b\"");
    for i in 0..=0x10ffffu32{
        if let Some(c)=char::from_u32(i){
            count+=1;
            let debug=format!("{:?}",c.to_string());
            let next=debug.starts_with("\"\\u{");
            if next!=escaped{
                for b in i.to_le_bytes(){print!("\\x{b:02x}")}
                escaped=next;
            }
        }
    }
    assert_eq!(count,1112064);
    println!("\"");
    println!("{count}");
}
