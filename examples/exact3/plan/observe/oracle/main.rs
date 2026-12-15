use exact_plan_observe::*;
fn hex(b:&[u8])->String{b.iter().map(|v|format!("{v:02x}")).collect()}
fn main(){
    let mut seed=71u32;
    for s in ["hello\n\"world\"","","🚀","\0\t\r\u{8}\u{c}\\\u{1f}"].into_iter().map(String::from)
      .chain((0..10).map(|_| (0..17).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>25) as u8 as char}).collect())){
        let mut result=String::new();
        quote_json(&s,&mut result);
        println!("quote {} {}",hex(s.as_bytes()),hex(result.as_bytes()));
    }
}
