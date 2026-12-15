// Generate UTF-8 input, the domain of the original &str API.
fn main() {
    let mut seed = 6907_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize
    };
    let parts = ["", "\t", "\x00", "\x0b", "\r", "\n", "\u{2003}", "\u{85}", "漢",
        "rgb(", "(", "x", "color(", "from ", "-exact-platform-color(ios ", ")", "(,)", ", ",
        "calc(", " #ff00aa", "1", "+1", " - ", ".", "/", "*", "ü", "👁", "-.9", "9e-2",
        "1e", "-1e309", "11rem", "%", "0", "--", "\\", "\"", "'", "a.b", " ", "font: ", "light-dark("];
    let mut buf = vec![0u8; 131072];
    let mut count = 0usize;
    for i in 0..1_000_000 {
        let mut s=String::new();
        if i%8192 < 3 {
            s.push_str(&"a".repeat(4095+i%8192));
        } else if i%4096 < 6 {
            let n=31+i%3;
            s.push_str(&"f(".repeat(n));
            s.push_str(parts[next()%parts.len()]);
            s.push_str(&")".repeat(n));
        } else {
            for _ in 0..1+next()%22 {s.push_str(parts[next()%parts.len()]);}
        }
        let mut out=vec![];
        match css::parse(&s) {
            Ok(list)=>{u(&mut out,0);items(&mut out,&list)}
            Err(why)=>{u(&mut out,tag(css::refusal_id(&s,&why)));out.extend_from_slice(why.as_bytes())}
        }
        let n=k::forma_css(0,s.as_bytes(),b"",&mut buf).unwrap() as usize;
        assert!(n<=buf.len() && buf[..n]==out, "seed 6907 case {i} input {s:?}, Rust {out:?} K {:?}",&buf[..n.min(128)]);
        count+=1;
    }
    println!("{count}");
}
