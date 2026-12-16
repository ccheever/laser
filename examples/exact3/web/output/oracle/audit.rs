#[path="output.rs"] mod k;
#[path="local_delivery.rs"] mod original;
mod adapter {
    use super::k as web_output_k;
    include!("adapter_local.rs");
    pub fn sliced(s:&str,n:usize)->Result<(),String>{parts(s,n)}
}
#[derive(Debug,PartialEq)]
enum Outcome { Answer(Result<(),String>), Panic(String) }
fn observed(f:impl FnOnce()->Result<(),String>+std::panic::UnwindSafe)->Outcome{
    match std::panic::catch_unwind(f){
        Ok(v)=>Outcome::Answer(v),
        Err(p)=>Outcome::Panic(*p.downcast::<String>().unwrap()),
    }
}
fn compare(s:&str,chunk:usize)->bool{
    let expected=observed(||original::check(s));
    let got=observed(||adapter::check(s));
    assert_eq!(got,expected,"direct {s:?}");
    let got=observed(||adapter::sliced(s,chunk));
    assert_eq!(got,expected,"chunk {chunk} {s:?}");
    matches!(expected,Outcome::Panic(_))
}
fn next(seed:&mut u64,n:usize)->usize{
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*seed>>32) as usize%n
}
fn generated(n:usize)->(usize,usize){
    let mut seed=11;
    let mut panics=0;
    let mut count=0;
    let names="routeGates requestFor carry encode reconcile scalar array field basis sync idle scan send gates release schedule decodeReply jsonError conclude deliver complete land".split_whitespace().collect::<Vec<_>>();
    let parts=["","...","a++","--","?.","//carry\n","/*/","*/","/x/za","/[/]x/g","/a\\//i","\\","\x60","\x24{","\x60raw \x24{","}foo\x24{","}\x60","'","\"","//","/**/","λ","\r\n","\u{2028}","\0","\u{200d}","function","function(","function f()","for(let ","for(","const ","let ","var "," of a)","let [","var {","function f(","return ","yield ","throw ","typeof ","switch","case ","(",")","{","}","[","]",";",":",","," ","=","?","/","|","!","<","^","~","a23456789012","'x\\'x'","/*\n*/","$","foo","\\'","}}","..","{x: "];
    for i in 0..n {
        let mut s=String::new();
        for _ in 0..next(&mut seed,16) {
            match next(&mut seed,10) {
                0..=2=>s.push_str(names[next(&mut seed,names.len())]),
                3=>s.push(char::from_u32(next(&mut seed,0x110000) as u32).unwrap_or('\0')),
                _=>s.push_str(parts[next(&mut seed,parts.len())]),
            }
            if next(&mut seed,3)==0{s.push(' ');}
        }
        match i%128 {
            0=>s.push_str(" function"),
            1=>s.push_str(" function a(land){"),
            2=>s.push_str(" for(let encode of a){"),
            3=>s.push_str(" \x60x\x24{/carry/}\x60"),
            4=>s.push_str(" var land; land"),
            5=>s.push_str(" function([carry]) { for(let send of carry){send} }"),
            _=>(),
        }
        panics+=compare(&s,16+next(&mut seed,24)) as usize;
        count+=1;
    }
    (count,panics)
}
include!("wide.rs");
fn main() {
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(move|info| {
        if !info.payload_as_str().is_some_and(|s|s.starts_with("index out of bounds: the len is ")){hook(info)}
    }));
    if std::env::args().nth(1).as_deref()==Some("wide"){
        println!("{:?}",wide());return
    }
    let mut edge=0;
    for line in include_str!("local-cases").lines(){
        let hex=line.split(' ').nth(1).unwrap();
        let bytes=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
        let input=String::from_utf8(bytes).unwrap();
        for n in 16..=32 {compare(&input,n);edge+=1;}
    }
    let total=std::env::args().nth(1).unwrap().parse().unwrap();
    let (count,panics)=generated(total);
    println!("{edge} {count} {panics}");
}
