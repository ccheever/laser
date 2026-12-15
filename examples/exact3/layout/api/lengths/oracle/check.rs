use exact_layout::*;
use std::io::{self,Write};
fn record(src:&[u32],dst:&[u32]){
    let mut w=io::stdout().lock();
    for x in [src.len() as u32,dst.len() as u32].iter().chain(src).chain(dst){
        w.write_all(&x.to_le_bytes()).unwrap();
    }
}
fn percent(p:AuthoredPercentage)->[u32;3]{
    let s=format!("{p:?}");
    let v:Vec<_>=s.split(": ").skip(1).map(|x|x.split([',',' ']).next().unwrap().parse::<i64>().unwrap() as u32).collect();
    v.try_into().unwrap()
}
fn main(){
    let inputs=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for s in inputs.lines().chain(["","0","00.00",".","-",".e","aE2","+2.3.4","42e+","e1","1E999999999999","1e2147483648","1e-2147483648","1.000e-2147483647","1e2147483647","1.2e+3","-.2","-0.00","+1.","000000000000000000002","9223372036854775807","9223372036854775808","-9223372036854775808","92233720368547758070","99999999999999999999","1e-4e5","1%","３"]){
        let mut src=vec![1];
        src.extend(s.bytes().map(u32::from));
        let mut dst=[0;4];
        match s.parse::<AuthoredPercentage>(){
            Ok(p)=>dst[1..].copy_from_slice(&percent(p)),
            Err("percentage exponent")=>dst[0]=1,
            Err("percentage number")=>dst[0]=2,
            Err("percentage precision")=>dst[0]=3,
            _=>unreachable!()
        }
        record(&src,&dst)
    }
}
