mod k {
    include!(env!("BINDINGS"));
}
use exact_piece_table as reference;
fn main() {
    scan();
    let mut x = 4921u32;
    for i in 0..1000 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let dir = ["tests", "x", "a/tests/b", "testsx", ""][i % 5];
        let stem = ["tests", "x_tests", "a.test.x", "é", "", "a"][i % 6];
        let ext = ["rs", "c", "swift", "h", "java", "js", "ts", "mjs", "txt"][(x % 9) as usize];
        let name = format!("{dir}/{stem}.{ext}");
        assert_eq!(
            k::pt_counted(name.as_bytes()).unwrap(),
            reference::is_counted(&name),
            "{name}"
        );
    }
    println!("1000 classifications matched");
}

fn scan(){
    let mut x=914u32;
    let mut src=String::new();
    let tokens=["r##\"","*/","/*","//","'a'","'\\u{ab}'","'é'","r#r","cr\"","\"##","\n","\r\n","\t","😀","\\\"","'\\x44'","\x0b","\x0c"," "];
    for i in 0..2500 {
        if i%90==0 {src.clear();}
        x=x.wrapping_mul(1664525).wrapping_add(1013904223);
        src.push_str(tokens[x as usize%tokens.len()]);
        for f in ["a.rs","a.ts"] {
            assert_eq!(k::pt_lines(f.as_bytes(),src.as_bytes()).unwrap(),reference::source_lines(f,&src) as u64,"{src:?}");
        }
    }
    println!("5000 source counts matched");
}
