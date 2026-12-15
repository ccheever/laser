fn hex(b:&str)->String{
    if b.is_empty(){return "-".into()}
    b.bytes().map(|x|format!("{x:02x}")).collect()
}
fn main(){
    for s in ["","hello","\n\t\\\"\r\u{8}\u{c}","a/猫","\0\u{1}\u{1f}",&(0..=127).map(char::from).collect::<String>()]{
        println!("quote {} {}",hex(s),hex(&escape_json(s)));
    }
    for value in ["true","false","trueeee","false2","null","-1","0","1.25","-0","1e2","3..4","+3","18-2","18446744073709551616","18446744073709551615","\"hi\"","\"💧\"","\"a\\nb\\r\\t\\u0000\\\\b\\\"\"","\"","\"\\",""]{
        for s in [format!("\"x\":{value}"),format!("{{\"x\":{value}}}"),format!(" \"x\"\u{3000}: \t{value} , \"x\":false"),format!(" \"x\" ?\"x\":{value}")]{
            let text=json_str(&s,"x");
            let n=|v:Option<u64>|v.map_or("-".to_string(),|x|x.to_string());
            println!("field {} {} {} {} {}",hex(&s),text.map_or("null".into(),|s|hex(&s)),
                n(json_bool(&s,"x").map(u64::from)),n(json_u64(&s,"x")),n(json_f32(&s,"x").map(|x|x.to_bits().into())));
        }
    }
}
