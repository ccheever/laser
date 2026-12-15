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
