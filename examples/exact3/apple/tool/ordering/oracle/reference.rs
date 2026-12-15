#![allow(dead_code)]
#[cfg(standalone)]
#[derive(Debug)]
pub enum Failure { Internal(String) }
#[cfg(standalone)]
impl From<String> for Failure {
    fn from(s:String)->Self { Self::Internal(s) }
}
#[cfg(standalone)]
type Result<T> = std::result::Result<T,Failure>;
#[cfg(standalone)]
mod order_file;
#[cfg(standalone)]
use order_file::*;
#[cfg(not(standalone))]
use exact_apple_tool::{order_file::*,Failure};

fn lit(data:&[u8]) -> String {
    format!("b\"{}\"", data.iter().map(|b| format!("\\x{b:02x}")).collect::<String>())
}
fn failure(e: Failure)->String {
    match e { Failure::Internal(s)=>s, #[allow(unreachable_patterns)] _=>panic!("{e:?}") }
}
fn parse(data:&[u8], i:usize) {
    println!("pub fn test_parse_{i}() -> bool:\n\tlet s={}\n\tvar pairs: FixedArray[u32,128]=fixed_new()",lit(data));
    println!("\tlet n=at_validated_order_file_parse_bytes(s:, edit spans: pairs.as_mut_slice())");
    match ValidatedOrderFile::parse_bytes(data.to_vec(),"sample") {
        Ok(v)=>{
            assert_eq!(v.bytes(),data);
            println!("\tif n!={}: return false",v.symbols().len());
            for (j,name) in v.symbols().iter().enumerate(){
                println!("\tif pairs[{}]!={} or not s.eq_at(pairs[{}],{}): return false",2*j+1,name.len(),2*j,lit(name.as_bytes()));
            }
            println!("\treturn true");
        }
        Err(e)=>{
            let msg=failure(e);
            let code=[" is empty;", " exceeds ", " contains a NUL byte;", " is not valid UTF-8;", " has malformed symbol line ", " lists zero symbols;"].iter().position(|p|msg.starts_with(&format!("order file sample{p}"))).unwrap()+1;
            println!("\treturn n==-{code}");
        }
    }
}
fn main(){
    let mut cases=vec![vec![], b"# only comments\n\n".to_vec(), b"_main\0_foo\n".to_vec(),vec![255,254],b"_bad symbol\n".to_vec(),b"# launch order\n_main\narm64:_exact_session_create\n".to_vec(),b"_main\n_exact_session_create\n".to_vec(),b"\xff\0".to_vec(),b"a\nb:\r\n".to_vec(),"\u{2003}# c\n arm:o.o:  λ\r\nx\nx".as_bytes().to_vec(),"x\u{3000}y".as_bytes().to_vec(),b"\n #\t\n\t : #ok ".to_vec(),b"\xf0\x9f".to_vec()];
    let mut seed=1237001u32;
    for n in 1..33 {
        cases.push((0..n).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            b"abC_:# \n\r\t\x80\0"[(seed>>16) as usize%12]}).collect());
    }
    for (i,b) in cases.iter().enumerate(){parse(b,i);}
    for n in [MAX_ORDER_FILE_BYTES-1,MAX_ORDER_FILE_BYTES,MAX_ORDER_FILE_BYTES+1]{
        let mut b=vec![b' ';n]; b[0]=b'a';
        let ok=ValidatedOrderFile::parse_bytes(b,"sample").is_ok();
        println!("pub fn test_size_{n}() -> bool:\n\treturn at_ordering_size({n})=={}",if ok{0}else{-2});
    }
}
