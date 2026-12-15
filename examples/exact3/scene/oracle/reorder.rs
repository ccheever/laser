use super::*;

fn compare(raw: &str) {
    let answer = parse_reorder_drop_payload(raw);
    let mut dst = [0xaa; 1024];
    let mut ends = [u32::MAX; 5];
    let status = ffi::scene_parse_reorder_drop_payload(raw.as_bytes(), &mut dst, &mut ends).unwrap();
    assert_eq!(status, answer.is_some() as u32, "{raw:?}");
    let mut pos = 0;
    if let Some(p) = answer {
        assert_eq!(ends[4], p.before_key.is_some() as u32,"{raw:?}");
        for (i,key) in [p.item_key,p.before_key.unwrap_or_default(),p.from_list_id,p.to_list_id].iter().enumerate() {
            assert_eq!(key.as_bytes(), &dst[pos..ends[i] as usize],"{raw:?}");
            pos = ends[i] as usize;
        }
    } else {
        assert_eq!(ends, [u32::MAX;5]);
    }
    assert!(dst[pos..].iter().all(|&b| b==0xaa));
}

pub fn run() {
    let mut seed = 1209;
    let mut count=0;
    let mut observe=|s:&str|{compare(s);count+=1};
    let tokens = ["", "a", "🌍", "é", "東京", r#"\b\f\n\r\t\/\"\\"#, r"\uD800\uDC00",
                  r"\uDBff\udfff",r"\uD800",r"\uDC00",r"\u0FFF",r"\u0000",r"\uGGGG",
                  r"\u007f\u0080\u07ff\u0800",r"\u0061",r"\x", "\n","a,b"];
    for n in 1000..1020 {
        observe(&format!(r#"["{}",null,"a","b"]"#,"k".repeat(n)));
    }
    observe(r#"["a,\"b\"\\c","","todo","done"]"#);
    observe(r#"["card-1",null,"todo","todo"]"#);
    for i in 0..500_000 {
        let mut pick = || tokens[random(&mut seed) as usize%tokens.len()];
        let a=pick();
        let b=if i%3==0 {"null".to_owned()} else {format!("\"{}\"",pick())};
        let raw=format!(" [ \"{a}\", {b}, \"{}\", \"{}\" ]\r\n",pick(),pick());
        observe(&raw);
        let mut bytes=raw.into_bytes();
        let pos=random(&mut seed) as usize%bytes.len();
        if bytes[pos].is_ascii() {bytes[pos]=(random(&mut seed)%128) as u8;}
        observe(std::str::from_utf8(&bytes).unwrap());
    }
    println!("{count} reorder results matched");
}
