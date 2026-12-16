include!("abi/entry.rs");
struct Step<'a> { rows: u8, tag: &'a str }
struct Lower { row_depth: u8 }
include!("child_stock.rs");
fn main() {
    let count: usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut invalid=0;
    let mut x=0x75ee48ea12ca9785_u64;
    let long="🞛".repeat(16384);
    for i in 0..count {
        x=x.wrapping_mul(6364136223846793005).wrapping_add(1);
        let raw=x.to_be_bytes();
        let byte=[i as u8];
        let parts: [&[u8];12]=[b"dl",b"column",b"view",b"row",b"",b"\x00",b"{\n[()]}","雪".as_bytes(),b"column\0",b"DL",&raw,&byte];
        let parent=if i<256 {&byte[..]} else if i%4==0 {b"dl"} else {parts[x as usize%parts.len()]};
        let tag=if i==256 {long.as_bytes()} else if i<512 {&byte} else {parts[(x>>16) as usize%parts.len()]};
        let depth=if i%3==0 {2} else {(x>>24) as u8};
        let rows=if i%2==0 {0} else {(x>>32) as u8};
        let expected=match (std::str::from_utf8(parent),std::str::from_utf8(tag)) {
            (Ok(p),Ok(t))=>Lower{row_depth:depth}.child(Step{rows,tag:t},Some(p)),
            _=>{invalid+=1;u32::MAX}
        };
        assert_eq!(cl_entry_child(depth,rows,parent,tag),Ok(expected),"case {i} {depth} {rows} {parent:?} {tag:?}");
    }
    println!("child {count}, invalid UTF-8 {invalid}");
}
