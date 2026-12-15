use exact_core_regions::template::{address, occurrences};

fn lit(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        s.push_str(&format!("\\x{b:02x}"));
    }
    s.push('"');
    s
}

fn path_case(path: &str, key: &str) {
    let answer = address(path, key);
    let (path, key, want) = (lit(path.as_bytes()), lit(key.as_bytes()), lit(answer.as_bytes()));
    println!("\tif not cr_check_address(path: {path}, key: {key}, want: {want}): return false");
    parse_case(&answer);
}

fn parse_case(s: &str) {
    let mut at = 0;
    for key in occurrences(s) {
        let start = key.as_ptr() as usize - s.as_ptr() as usize;
        let end = start + key.len();
        let span = ((start as u64) << 32) | end as u64;
        println!("\tif cr_next(data: {}, start: {at})!={span}: return false", lit(s.as_bytes()));
        at = end;
    }
    println!("\tif cr_next(data: {}, start: {at})!=0: return false", lit(s.as_bytes()));
}

fn main() {
    delivered();
    println!("pub fn test_cr_template() -> bool:");
    for (path,key) in [("", ""), ("/0","n:1"), ("/0:3:n:7/1","s:a key of more than nine bytes"),("/1:0:/99","s:海/🌲:")] {
        path_case(path, key);
    }
    for n in [0, 9, 10, 99, 100, 12_345, usize::MAX] {
        println!("\tif not cr_check_digits(n: {n}, want: b\"{n}\"): return false");
    }
    for s in ["/", "/:1:x",":+1:z",":01:z",":1:é",":33:",":4294967296:x",":1:a/:2:bc",":0::0:"] {
        parse_case(s);
    }
    let mut x = 817_u32;
    for _ in 0..16 {
        x=x.wrapping_mul(1664525).wrapping_add(1013904223);
        path_case(&format!("/{x}"), &"x".repeat((x%31) as usize));
    }
    println!("\treturn true");
}

use exact_core_regions::template::delivered::{own, resource};
use exact_plan::{Opcode, Operand, Stdlib};
include!("harvest/body.rs");

fn wire(code: &[u8]) {
    let src = lit(code);
    let value = resource(code).map_or(0, |n| n as u64 + 1);
    println!("\tif cr_own(body: {src}, index: true)!={}: return false", own(code));
    println!("\tif cr_resource({src})!={value}: return false");
}

fn delivered() {
    println!("pub fn test_cr_opcodes() -> bool:");
    for op in Opcode::ALL {
        if op!=Opcode::Call {wire(&body(op,0));}
    }
    wire(&[Opcode::LoadItem as u8]);
    for op in [Opcode::LoadItem, Opcode::LoadIndex] {
        let mut outer=body(op,0);
        outer[1]=1;
        wire(&outer);
    }
    println!("\treturn true\npub fn test_cr_roster() -> bool:");
    for id in 0..Stdlib::ALL.len() {
        wire(&body(Opcode::Call,id as u8));
    }
    for id in [0, 1, 0x8000007f, u32::MAX] {
        let mut buf=body(Opcode::LoadResource,0);
        buf[1..5].copy_from_slice(&id.to_le_bytes());
        for i in 0..=buf.len() {wire(&buf[..i]);}
    }
    println!("\treturn true\npub fn test_cr_random() -> bool:");
    let mut x=782_u64;
    for i in 0..64 {
        x=x.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut buf=body(Opcode::Call,x as u8);
        buf.extend_from_slice(&x.to_le_bytes()[..i%9]);
        wire(&buf);
    }
    println!("\treturn true");
}
