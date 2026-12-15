#![allow(dead_code,unused_imports)]
use std::{path::{Path,PathBuf},collections::{BTreeMap,BTreeSet},os::unix::ffi::OsStringExt};
mod bindings {include!("abi/unit.rs");}
use bindings::ffi as dt_ffi;
mod rng;
use rng::Rng;
static SKIP:std::sync::OnceLock<String>=std::sync::OnceLock::new();
fn skip(name:&str)->bool {SKIP.get().is_some_and(|x|x==name)}
fn hex(s:&[u8])->String{let mut out=String::from("x");for b in s{out.push_str(&format!("{b:02x}"));}out}
fn text(s:&str)->String{hex(s.as_bytes())}
#[derive(Default)]
struct Options{walks:usize,steps:usize,confirm:usize,runner_only:bool,types:bool,prove:Option<String>}
struct Control{id:String,press:Option<()>,input:Option<()>}
#[derive(Debug,PartialEq)]
enum Event{Tap(String),Type(String,String),Clock(f64)}
mod gen {pub fn input(_: &mut super::Rng)->String {"random".into()}}
struct Entry(PathBuf);
impl Entry { fn path(self)->PathBuf{self.0} }
thread_local!{static FILES:std::cell::RefCell<Vec<PathBuf>>=Default::default();}
fn listing(_: &Path)->Result<Vec<Result<Entry,()>>,()>{
    FILES.with_borrow(|v|Ok(v.iter().cloned().map(|p|Ok(Entry(p))).chain([Err(())]).collect()))
}
fn main(){
    SKIP.set(std::env::args().nth(1).unwrap_or_default()).unwrap();
    let mut r=Rng::new(0x43991);
    let paths=["a.test.contract","b.test.contract","app.test.contract","a.contract","", ".test.contract",
        "file test.contract","é.test.contract","x.test.contract.bak","d.test.contract"];
    let examples=["", "AZ09/._-az","n0000000000000000","n8000000000000000","n7ff0000000000000","nFFF0000000000000",
        "n7ff8000000000000","n7FEFFFFFFFFFFFFF","n0000000000000001","n3ff0000000000000n3FE0000000000000",
        "nn0000000000000000","An3ff0000000000000","9n3ff0000000000000","-n3ff0000000000000","n+000000000000001",
        "n000000000000000","n1234","nδ\0\n","💡","'","a'b'"," $x","a/_.-","Z[0:@A/z","n000000000000000g","n0000000000000000z"];
    let mut total=0usize;
    for i in 0..1000000 {
        let print=i<60;
        let s=if i<examples.len(){examples[i].to_owned()}else{
            format!("{}n{:016x}{}{}",r.pick(&examples),r.next_u64(),r.pick(&examples),char::from(r.below(256) as u8))
        };
        let expected=stock::readable(&s);
        assert_eq!(adapt::readable(&s),expected,"{s:?}");
        let mut file=Path::new("other.contract");
        if i%4!=3 {file=Path::new("app.contract");}
        let mut entries:Vec<_>=(0..r.below(9)).map(|_|PathBuf::from(r.pick(&paths))).collect();
        if i%3==0 {entries.push(std::ffi::OsString::from_vec([&[255][..],b".test.contract"].concat()).into());}
        FILES.with_borrow_mut(|f|*f=entries);
        let files=stock::test_files(file);
        assert_eq!(adapt::test_files(file),files,"{file:?}");
        let seed=r.next_u64();
        let opts=Options{walks:i,steps:r.next_u64() as usize,confirm:r.below(42) as usize,runner_only:i%2==0,
            types:i%4>=2,prove:if i%3==0{None}else{Some(r.pick(&examples).to_string())}};
        let command=stock::Receipt{file:&s,seed}.command(&opts);
        assert_eq!(adapt::Receipt{file:&s,seed}.command(&opts),command,"{s:?}");
        let names:Vec<_>=(0..r.below(5)).map(|_|r.pick(&examples).to_string()).collect();
        let labels=stock::names(&names);
        assert_eq!(adapt::names(&names),labels,"{names:?}");
        let steps=1+r.below(4) as usize;
        let flags:Vec<_>=(0..r.below(9)).map(|_|r.below(8) as u8).collect();
        let visit=r.below(6) as usize;
        let result=stock::choose(&flags,steps,seed,visit);
        assert_eq!(adapt::choose(&flags,steps,seed,visit),result,"{flags:?} {steps} {seed} {visit}");
        if print {
            println!("R {} {}",text(&s),text(&expected));
            println!("C {} {} {seed} {} {} {} {} {} {}",opts.walks,opts.steps,opts.confirm,opts.runner_only,opts.types,text(&s),opts.prove.as_deref().map(text).unwrap_or("-".into()),text(&command));
            println!("N {} {}",text(&labels),names.iter().map(|s|text(s)).collect::<Vec<_>>().join(" "));
            let raw=|p:&PathBuf|hex(p.as_os_str().as_encoded_bytes());
            println!("F {} {} {} | {}",hex(file.as_os_str().as_encoded_bytes()),raw(&files[1]),FILES.with_borrow(|f|f.iter().map(raw).collect::<Vec<_>>().join(" ")),files[2..].iter().map(raw).collect::<Vec<_>>().join(" "));
        }
        if i<256 {
            let code=match result.0 {Event::Tap(x)=>2+(x.parse::<u64>().unwrap()<<32),
                Event::Type(x,_)=>3+(x.parse::<u64>().unwrap()<<32),
                Event::Clock(ms)=>u64::from(ms==60000.)};
            let draw=stock::Inputs::fixture().draw("x",visit,&mut Rng::new(seed));
            assert_eq!(adapt::Inputs::fixture().draw("x",visit,&mut Rng::new(seed)),draw);
            let d=match draw.as_str() {"a0"=>1,"a1"=>5,"l0"=>2,"l1"=>6,_=>0};
            println!("W {} {steps} {seed} {code} {} {visit} {d}",hex(&flags),result.1);
        }
        total+=1;
    }
    println!("COUNT {total}");
}
