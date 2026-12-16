#[derive(Debug,PartialEq)]
enum StaticDataFormat { Json, Text }
use std::path::Path;
fn name_error(id: &str, _: String, _: ()) -> u32 {
    match id {
        "data-path-invalid" => 3,
        "data-unsupported-format" => 4,
        _ => unreachable!(),
    }
}
include!("original.rs");
#[path="abi/static_data.rs"]
#[allow(dead_code)]
mod k;
fn main() {
    if std::env::args().len()>1 {return time_specs()}
    let mut seed = 0x51872u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed>>8) as usize
    };
    let mut counts = [0;6];
    for i in 0..1_000_000usize {
        let mut s = ["./","../","","./a/","../../","././","/","./x."][random()%8].to_owned();
        for _ in 0..random()%8 {
            s.push_str([".","..","a","/","//","\\","?","#","\0","\n","é","🐚","file","..a","a.b","./"][random()%16]);
        }
        if i%16==0 {s.push(char::from_u32((i/16%256) as u32).unwrap())}
        s.push_str([".md",".txt",".json",".TXT","",".","/","..md",".md/","json"][random()%10]);
        let expected = match original(&s) {
            Ok(StaticDataFormat::Json) => 1,
            Ok(StaticDataFormat::Text) => 2,
            Err(status) => status,
        };
        assert_eq!(k::cli_graph_spec(s.as_bytes()).unwrap(), expected, "{i}: {s:?}");
        counts[expected as usize]+=1;
    }
    println!("{counts:?}");
}

fn time_specs() {
    use std::hint::black_box;
    let specs = ["./one.json","./sub/../name.md","../long_data.txt","./é/λ.json"];
    let sample = |k_mode: bool| {
        let start = std::time::Instant::now();
        let mut sum = 0u32;
        for i in 0..100000 {
            let text = black_box(specs[i%4]);
            sum += if k_mode {
                k::cli_graph_spec(text.as_bytes()).unwrap()
            } else {
                match original(text).unwrap() {StaticDataFormat::Json=>1,StaticDataFormat::Text=>2}
            };
        }
        assert_eq!(sum,150000);
        start.elapsed().as_nanos()
    };
    println!("pair,rust_ns_100k,k_ns_100k,repeat_ns_100k");
    for i in 0..21 {
        let (r,k)=if i%2==0 {(sample(false),sample(true))} else {let k=sample(true);(sample(false),k)};
        println!("{i},{r},{k},{}",sample(false));
    }
}
