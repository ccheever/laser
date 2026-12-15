#![allow(dead_code,unused_imports)]
use std::{collections::BTreeMap,sync::{Mutex,OnceLock}};
mod binding {include!("abi/unit.rs");}
use binding::ffi as dt_ffi;
mod rng;
type Launch=(String,String);
fn resolve(e:&str,z:&str)->Result<Launch,String>{
    if e=="bad" || z=="bad" {return Err(format!("invalid {e}:{z}"))}
    Ok((e.into(),z.into()))
}
#[derive(Clone,Debug,PartialEq)]
enum Event{ TestClock(f64) }
#[derive(Clone)]
struct Driver{ pending:Vec<u64>, next:usize }
impl Driver{
    fn live(&self)->bool {self.next<self.pending.len()}
    fn mutation_requests(&self)->u64 {*self.pending.get(self.next).unwrap_or(&0)}
    fn step(&mut self,_:&Event)->Vec<String>{self.next+=1; vec![self.next.to_string()]}
}
fn hex(s:&str)->String{let mut out=String::from("x"); for b in s.bytes(){out.push_str(&format!("{b:02x}"));}out}
fn opt(s:Option<&str>)->String{s.map(hex).unwrap_or("-".into())}
static SKIP:OnceLock<String>=OnceLock::new();
fn skip(name:&str)->bool {SKIP.get().is_some_and(|s|s==name)}
fn test_clock(start:u64,pending:Vec<u64>,print:bool){
    let mut a=Driver{pending,next:0};
    let mut b=a.clone();
    let mut r=stock::MutationClock::new(start);
    let mut k=adapt::MutationClock::new(start);
    let expected=r.advance(&mut a);
    let actual=k.advance(&mut b);
    assert_eq!((&actual,k.end(),b.next),(&expected,r.end(),a.next),"{start} {:?}",a.pending);
    if print {println!("C {start} {} {} {} {}",r.end(),expected.2,expected.0.len(),a.pending.iter().map(|n|n.to_string()).collect::<Vec<_>>().join(" "));}
}
fn test(s:Option<&str>,v:&[String],mode:usize,print:bool){
    use contract_syntax::StateComparison::*;
    let kind=[Equal,In,AtLeast,AtMost][mode];
    let held=stock::state_holds(s,kind,v);
    let delivered=stock::delivered(v);
    let known=stock::delivered_kind(s.unwrap_or(""));
    assert_eq!(adapt::state_holds(s,kind,v),held,"{s:?} {kind:?} {v:?}");
    assert_eq!(adapt::delivered(v),delivered,"{v:?}");
    assert_eq!(adapt::delivered_kind(s.unwrap_or("")),known,"{s:?}");
    let mut bits=0;
    let ok=dt_ffi::dt_script_number(s.unwrap_or("").as_bytes(),&mut bits).unwrap();
    assert_eq!(ok.then_some(bits),s.and_then(property::number).map(f64::to_bits),"{s:?}");
    if print {println!("S {} {mode} {held} {delivered} {known} {ok} {bits} {}",opt(s),v.iter().map(|x|hex(x)).collect::<Vec<_>>().join(" "));}
}
fn launch(e:Option<&str>,z:Option<&str>,print:bool){
    let a=stock::facts(e,z);
    assert_eq!(adapt::facts(e,z),a,"{e:?} {z:?}");
    if print {let (epoch,zone)=a.unwrap(); println!("L {} {} {} {}",opt(e),opt(z),hex(&epoch),hex(&zone));}
}
fn main(){
    SKIP.set(std::env::args().nth(1).unwrap_or_default()).unwrap();
    test_clock(0,vec![2,3,3],true);
    for n in 0..=18 {test_clock(0,(1..=n).collect(),true);}
    test_clock(4,vec![1,22],true);
    test_clock(0,vec![u64::MAX,u64::MAX],true);
    test_clock(0,(1..=16).chain([16]).collect(),true);
    test(Some("Tap"),&["Tap".into(),"ran handler ".into()],0,true);
    let keys=[None,Some("0"),Some("UTC"),Some(""),Some("A"),Some("AB"),Some("B"),Some("2026-01-03")];
    for e in keys {for z in [None,Some("UTC"),Some("B"),Some("")] {launch(e,z,true);}}
    let samples=["", "Tap","Type","Clock","ExpectState","ExpectText","ExpectTree","ExpectSound","ExpectWakelock",
        "ExpectDisabled","ExpectFocused","ExpectMediaSession","ExpectMediaSessionAction","Tap ","tap","Size",
        "n0000000000000000","n8000000000000000","n3ff0000000000000","nfff0000000000000","n7ff0000000000000",
        "n7ff8000000000000","n+00000000000000a","n-000000000000001","n000000000000000g","n000000000000000",
        "n00000000000000000","nAABBCCDDEEFF00a1","N0000000000000000","ran handler ","ran handler","ran handler a ok"];
    test(None,&["".into()],0,true);
    test(Some(""),&[],3,true);
    for s in samples {
        for m in 0..4 {
            test(Some(s),&[s.into()],m,true);
            test(Some(s),&["n0000000000000000".into(),s.into()],m,true);
        }
    }
    test(Some("n0000000000000000"),&["n3ff0000000000000".into()],2,true);
    test(Some("n0000000000000000"),&["n3ff0000000000000".into()],3,true);
    test(Some("x"),&["ran handler".into()," a".into()],0,true);
    let mut r=rng::Rng::new(340);
    let mut total=0usize;
    for i in 0..1000000 {
        let s=match i%4 {
            0=>format!("n{:016x}",r.next_u64()),
            1=>format!("{}{}",r.pick(&samples),char::from(r.below(256) as u8)),
            2=>format!("n{:015x}{}",r.next_u64()>>4,char::from(r.below(256) as u8)),
            _=>r.pick(&samples).to_string()
        };
        let mut v=(0..r.below(5)).map(|_|r.pick(&samples).to_string()).collect::<Vec<_>>();
        if r.chance(1,3){v.push(s.clone());}
        test(if i%131==0 {None} else {Some(&s)},&v,r.below(4) as usize,false);
        launch(if i%23==1 {Some("bad")}else{*r.pick(&keys)},*r.pick(&keys),false);
        if i%100==0 {test_clock(r.below(6),(0..r.below(20)).map(|_|r.below(512)).collect(),false);}
        total+=1;
    }
    println!("COUNT {total}");
}
