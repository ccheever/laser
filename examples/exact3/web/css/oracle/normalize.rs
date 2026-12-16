use std::collections::BTreeSet;
fn case(prefix: &str, body: &str, mask: u32, emit: bool) {
    use StyleId::*;
    let bits = [PaddingTop,PaddingRight,PaddingBottom,PaddingLeft,MarginTop,MarginRight,MarginBottom,MarginLeft,
        BorderRadiusTopLeft,BorderRadiusTopRight,BorderRadiusBottomRight,BorderRadiusBottomLeft,RowGap,ColumnGap];
    let exclude = bits.into_iter().enumerate().filter(|(i,_)| mask & (1<<i) != 0).map(|(_,id)| id).collect();
    let output = normalize_css(prefix, body, &exclude);
    if emit {
        fn hex(s:&str)->String {s.bytes().map(|b|format!("{b:02x}")).collect()}
        println!("{mask} {} {} {}",hex(prefix),hex(body),hex(&output));
    }
    #[cfg(compare)] {
        let mut buf=vec![0; output.len()];
        assert_eq!(web_css_normalize(prefix.as_bytes(),body.as_bytes(),mask,&mut buf),Ok(output.len() as i64),"{body:?} {mask}");
        assert_eq!(buf,output.as_bytes(),"{body:?} {mask}");
    }
}

#[cfg(compare)]
include!("webcss.rs");

fn main() {
    let authored = [/* authored */];
    for s in authored {
        for mask in [0,1,0x1080] {
            case("display:flex;",s,mask,true);
        }
    }
    for body in ["", ":", "no colon", "unknown: one; x:2; unknown:3;", "x:'\\:;';y:url('a;b');",
        "x:\"foo\\\";bar\";b:fn((;));a:3;","a:open(;b:2","q:);height:2; width :\u{2002}35\u{a0}",
        "padding-top:a;padding-right:b;padding-bottom:c;padding-left:d;padding:1",
        "padding:1;padding-top:a;padding-right:b;padding-bottom:c;padding-left:b;",
        "gap:0;column-gap:x;row-gap:x", "row-gap:;column-gap: ","row-gap:1;column-gap:2",
        "margin-top:1;margin-right:1;margin-bottom:1;margin-left:1;margin-top:2",
        "border-top-left-radius:1;border-top-right-radius:1;border-bottom-left-radius:1;border-bottom-right-radius:1",
        "background:url(data:text/plain;a);color:blue;display: block;color:red;", "x:'\\",
        "font-weight:600;box-shadow:0 0 #fff;clip-path:inset(50%);width:100px;"] {
        case("",body,0,true);
    }
    for first in ["border-radius:9", "border-top-left-radius:/1",
                  "border-top-left-radius:1/", "border-top-left-radius:1"] {
        let body=format!("{first};border-top-right-radius:1;border-bottom-right-radius:1;border-bottom-left-radius:1");
        case("",&body,0,true);
    }
    case("","margin:x;margin-right:y;margin-bottom:y;margin-left:y;gap:x;column-gap:x",0,true);
    case("","padding:x;padding-right:y;padding-bottom:y;padding-left:y",0,true);
    let complete = "padding-top:a;padding-right:b;padding-bottom:a;padding-left:b;margin-top:c;margin-right:d;margin-bottom:e;margin-left:f;row-gap:g;column-gap:g;border-top-left-radius:1;border-top-right-radius:1;border-bottom-right-radius:1;border-bottom-left-radius:1;";
    for i in 0..14 {case("",complete,1<<i,true)}
    let mut all=String::new();
    for (_,key,_) in styles::STYLES.iter().rev() {
        all.push_str(key);all.push_str(":v;");
    }
    case("",&all,0,true);
    let mut state=0x42f4a3c1u32;
    let mut next=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state>>8};
    let words=["border-radius:9;","border-top-left-radius:/1;","border-top-right-radius:1;",
        "border-bottom-right-radius:1;","border-bottom-left-radius:1;","border-top-left-radius:9;","/1","x","x:","''","(",")","\\",":",";","\"","  ","a(b;c)","\r\n","gap:","row-gap:1;","column-gap:1;","padding-top:1;","\0","😀","’","'","height:1;","a:b;","/",";width:0","\\;","margin-right:;","margin-left:;","margin-bottom:;","margin-top:;"];
    let mut compared=0u64;
    for i in 0..if cfg!(compare) {1_000_000} else {24} {
        let mut s=String::new();
        for _ in 0..next()%18 {s.push_str(words[next() as usize % words.len()])}
        case("p;",&s,next()&16383,i<24);
        compared+=1;
    }
    #[cfg(compare)] {
        println!("compared {compared}");
        // Equal keys have distinct values to check stability as well as order.
        use std::fmt::Write;
        use std::time::Instant;
        let mut body=String::new();
        let keys: Vec<_>=styles::STYLES.iter().rev().map(|(_,key,_)|key).collect();
        for i in 0..120_000 {
            write!(body,"{}:{i};",keys[i*keys.len()/120_000]).unwrap();
        }
        let empty=BTreeSet::new();
        let start=Instant::now();
        let want=normalize_css("", &body, &empty);
        let rust=start.elapsed();
        let mut dst=vec![0;want.len()];
        let start=Instant::now();
        let n=web_css_normalize(b"",body.as_bytes(),0,&mut dst).unwrap();
        let k=start.elapsed();
        assert_eq!(n,want.len() as i64);
        assert!(dst==want.as_bytes());
        println!("{} {} {}",body.len(),rust.as_micros(),k.as_micros());
    }
}
