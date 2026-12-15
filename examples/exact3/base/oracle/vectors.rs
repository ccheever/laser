// Standalone Rust oracle. Print K tests with literal answers, without linking K.
use std::fmt::Write;
fn lit(s:&[u8])->String {
    let mut b=String::from("b\"");
    for x in s {write!(b,"\\x{x:02x}").unwrap();}
    b.push('"');
    b
}
fn seed(mut x:u64)->u64 {
    x^=x<<13; x^=x>>7; x^(x<<17)
}
fn start(i:usize) {
    println!("\n@export_abi\npub fn test_base_replay_{i}() -> bool:\n\tfacets no_gc, fuel");
}
fn end(){println!("\treturn true");}
fn bytes(var:&str,bytes:&[u8]) {
    println!("\tif not base_expected(a: {var}.as_slice(), b: {}): return false",lit(bytes));
}
fn text() {
    let random=seed(9874563).to_le_bytes();
    for (i,&s) in [b"" as &[u8],b"ab",b"::",b"z",b"\xed\xa0\x80",b"\xf0\x9f", "😀:Straße:Σ".as_bytes(),"AΣ".as_bytes(),&random].iter().enumerate() {
        start(i);
        let input=lit(s);
        let cmp=s.cmp(b"abc") as i32;
        let pos=s.iter().position(|&b|b==58).map_or(-1,|j|j as i64);
        println!("\tif base_compare(a: {input}, b: b\"abc\")!={cmp}: return false");
        println!("\tif base_find(s: {input}, needle: b\":\", start: 0)!={pos}: return false");
        let fields:Vec<_>=s.split(|&b|b==58).collect();
        println!("\tvar ends: FixedArray[u32, 8]=fixed_new()\n\tif base_split(s: {input}, sep: 58, edit ends: ends.as_mut_slice())!={}: return false",fields.len());
        let mut p=0;
        for (j,field) in fields.iter().enumerate(){
            p+=field.len();println!("\tif ends[{j}]!={p}: return false");p+=1;
        }
        let valid=std::str::from_utf8(s);
        let code=valid.map_or_else(|e| e.valid_up_to() as u64|((e.error_len().unwrap_or(0) as u64)<<32),|v|v.len() as u64);
        println!("\tif base_validate({input})!={code}: return false");
        if let Ok(st)=valid {
            println!("\tvar buf: FixedArray[u8, 64]=fixed_new()");
            for (j,c) in st.char_indices(){
                let expected=((j+c.len_utf8()) as u64)<<32|c as u64;
                println!("\tif base_scalar(s: {input}, at: {j})!={expected}: return false");
            }
            for (upper,want) in [(true,st.to_uppercase()),(false,st.to_lowercase())] {
                println!("\tif base_case(s: {input}, upper: {upper}, edit dst: buf.as_mut_slice())!={}: return false",want.len());
                bytes("buf",want.as_bytes());
                println!("\tif base_ascii(edit s: buf.as_mut_slice(), upper: {})!=64: return false",!upper);
                bytes("buf",if upper {want.to_ascii_lowercase()}else{want.to_ascii_uppercase()}.as_bytes());
            }
        }
        end();
    }
}

fn vector() {
    for i in 0..3 {
        start(i);
        let mut v=Vec::new();
        let mut records=Vec::new();
        let src=seed(1234+i as u64).to_le_bytes();
        let ops=[(0,2),(2,1),(0,u32::MAX),(3,1),(0,0),(0,u32::MAX),(8,2),(4,2)];
        println!("\tvar ops: FixedArray[u64, 8]=fixed_new()\n\tvar trace: FixedArray[u64, 8]=fixed_new()\n\tvar dst: FixedArray[u8, 2]=fixed_new()\n\tvar src: FixedArray[u64, 16]=fixed_new()\n\tvar pairs: FixedArray[u64, 4]=fixed_new()");
        for (j,&x) in src.iter().enumerate(){
            println!("\tsrc[{}]={x}\n\tsrc[{}]={}",2*j,2*j+1,255-x);
        }
        let mut trace=Vec::new();
        for (j,(at,n)) in ops.into_iter().enumerate(){
            println!("\tops[{j}]={}",at as u64|((n as u64)<<32));
            let status=match n {
                0=>{v.truncate(at);records.truncate(at);0},
                u32::MAX=>{records.pop();u64::from(v.pop().is_none())},
                _ if at+n as usize>src.len()=>2,
                _ if v.len()+n as usize>2=>3,
                _=>{let part=&src[at..at+n as usize];v.extend_from_slice(part);records.extend(part.iter().map(|&b|[b,255-b]));0}
            };
            trace.push((status<<32)|v.len() as u64);
        }
        for call in [format!("base_bytes(src: {}, ops: ops.as_slice(), edit dst: dst.as_mut_slice(), edit trace: trace.as_mut_slice())",lit(&src)),
                     "base_records(src: src.as_slice(), ops: ops.as_slice(), edit dst: pairs.as_mut_slice(), edit trace: trace.as_mut_slice())".into()]{
            println!("\tif {call}!={}: return false",v.len());
            for (j,t) in trace.iter().enumerate(){println!("\tif trace[{j}]!={t}: return false\n\ttrace[{j}]=99");}
        }
        bytes("dst",&v);
        for (j,x) in records.iter().flatten().enumerate(){println!("\tif pairs[{j}]!={x}: return false");}
        end();
    }
}
fn main(){
    println!("fn base_expected(a,b: Slice[u8]) -> bool:\n\tif b.len>a.len: return false\n\tfor i in 0..<b.len:\n\t\tif a[i]!=b[i]: return false\n\treturn true");
    match std::env::args().nth(1).unwrap().as_str(){
        "text"=>text(),
        "vector"=>vector(),
        _=>panic!("unknown module")
    }
}
