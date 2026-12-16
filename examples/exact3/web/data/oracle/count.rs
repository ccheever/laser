use std::{hint::black_box, time::Instant};
include!(env!("COUNT"));
include!(env!("BINDINGS"));

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}

fn read(name: &str, src: &[u8]) -> i64 {
    if std::str::from_utf8(src).is_err() { return -2 }
    Count::read(name, src).map_or(-1, |c| i64::from(c.unit))
}

fn run(unit: u32, data: &[u8]) -> u64 {
    let (Ok(unit), Ok(text)) = (u16::try_from(unit), std::str::from_utf8(data))
        else {return u64::MAX};
    let c = Count {name: String::new(), unit};
    (text.encode_utf16().count() as u64) << 32 | c.run(text) as u64
}

fn vectors(src: &str) {
    let name = "countLetters";
    let mut modules = vec![
        src.to_string(), format!("\u{2003} {src}\u{85}"), format!("//{src}"),
        src.replace("return total;", "return total + Date.now();"),
        src.replace("countLetters", "countOtherLetters").replace("97", "98"),
        src.replace("total++", "total--"), src.trim().to_string() + "!",
        src.replace("index++", "index--"), "".into(),
    ];
    for literal in ["", "0", "00", "05", "5", "4294967393", "99999999999", "+97", "097", "-1", "65535", "65536", "98", "x", "/", ":", "9"] {
        modules.push(src.replace("97",literal));
    }
    for module in modules {
        let k=if module.contains("countOtherLetters") {"countOtherLetters"} else {name};
        println!("read\t{}\t{}\t{}",hex(k.as_bytes()),hex(module.as_bytes()),read(k,module.as_bytes()));
    }
    for (k,s) in [("x",src.as_bytes()), (name,&[0xff]), (name,b"export function ")] {
        println!("read\t{}\t{}\t{}",hex(k.as_bytes()),hex(s),read(k,s));
    }
    let show=|unit, s:&[u8]| println!("run\t{unit}\t{}\t{}",hex(s),run(unit,s));
    for n in [8,64,512] {
        show(97,"aaaaaabc".repeat(n/8).as_bytes());
        show(97,"ab".repeat(n/2).as_bytes());
    }
    for unit in [0,97,98,233,0xd800,0xd83d,0xdbff,0xdc00,0xde42,0xdfff,65535,65536] {
        show(unit,"aé🙂a\0\u{ffff}\u{10000}\u{10ffff}".as_bytes());
    }
    show(0xdc00,"\u{10000}".as_bytes());
    show(0xdc01,"\u{10001}".as_bytes());
    show(0xdfff,"\u{10ffff}".as_bytes());
    show(u32::MAX,b"x");
    show(97,b"\xf4\x90\x80\x80");
    show(97,b""); show(97,b"a\xff"); show(97,b"bbbb");
}

fn fuzz(src: &str) {
    let mut seed=0x8f02dc48u32;
    let mut next=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); seed};
    let mut n=0;
    for i in 0..1_000_000 {
        let k=next();
        let s=src.replace("97",&(k%70000).to_string());
        let mut bytes=s.into_bytes();
        let pos=next() as usize%bytes.len();
        match i%7 {
            0 => bytes[pos]=next() as u8,
            1 => bytes.truncate(pos),
            2 => bytes.extend_from_slice(b"\r\n\t"),
            3 => bytes.insert(pos,0),
            4 => bytes.extend_from_slice(&[0xf0,0x80]),
            _ => {}
        }
        let name="countLetters";
        assert_eq!(ffi::web_data_count_read(name.as_bytes(),&bytes).unwrap(),read(name,&bytes),"{bytes:?}");
        let c=char::from_u32(next()%0x110000).unwrap_or('a');
        let mut buf=[0;4];
        let data=c.encode_utf8(&mut buf).as_bytes();
        let value=if i%3==0 {&bytes[pos..]} else {data};
        let unit=if i%2==0 {k%65537} else {u32::from(c.encode_utf16(&mut [0;2])[0])};
        assert_eq!(ffi::web_data_count_run(unit,value).unwrap(),run(unit,value),"{value:?} unit={unit}");
        n+=1;
    }
    println!("{n}");
}

fn main() {
    let src=include_str!(env!("FIXTURE"));
    match std::env::args().nth(1).as_deref() {
        Some("fuzz")=>fuzz(src),
        Some(mode @ ("rust"|"k"))=>{
            let text="aaaaaabc".repeat(64);
            let c=Count::read("countLetters",src.as_bytes()).unwrap();
            let mut total=0;
            let start=Instant::now();
            for _ in 0..30000 {
                total+=if mode=="rust" {black_box(&c).run(black_box(&text))}
                    else {ffi::web_data_count_run(black_box(c.unit as u32),black_box(text.as_bytes())).unwrap() as u32 as usize};
            }
            assert_eq!(total,30000*384);
            println!("{}",start.elapsed().as_nanos());
        }
        _=>vectors(src)
    }
}
