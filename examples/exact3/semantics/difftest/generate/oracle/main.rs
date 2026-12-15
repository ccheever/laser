#![allow(dead_code,unused_imports)]
mod rng;
mod gen;
enum Event {Tap(String), Type(String,String), Clock(f64)}
mod bindings {include!("abi/unit.rs");}
use std::cell::RefCell;
use std::collections::BTreeMap;
thread_local! {
    static TABLE:RefCell<(u64,BTreeMap<(u32,u32,usize),(u64,u64)>)>=RefCell::new(Default::default());
}
fn record(kind:u32, facts:u32, expected:usize, seed:u64, after:u64){
    TABLE.with_borrow_mut(|(n,t)|{
        *n+=1;
        t.entry((kind,facts,expected)).or_insert((seed,after));
    });
}
fn choice(state:&mut u64,kind:u32,facts:u32)->usize{
    if BYPASS.get().is_some_and(|x|x=="choice"){return 0}
    bindings::ffi::dt_gen_choice(state,kind,facts).unwrap() as usize
}
static BYPASS:std::sync::OnceLock<String>=std::sync::OnceLock::new();
mod dt_ffi {
    pub fn dt_gen_names(s:&[u8],out:&mut [u64])->Result<u32,()> {
        if super::BYPASS.get().is_some_and(|x|x=="names"){return Ok(0)}
        Ok(super::bindings::ffi::dt_gen_names(s,out).unwrap())
    }
}
fn hex(s:&str)->String{s.bytes().map(|b|format!("{b:02x}")).collect()}
fn main(){
    BYPASS.set(std::env::args().nth(1).unwrap_or_default()).unwrap();
    if BYPASS.get().unwrap()=="names" {gen::examples();}
    let programs=gen::exercise();
    let scanned=gen::scan();
    TABLE.with_borrow(|(n,table)|{
        println!("{programs} {n} {scanned}");
        for ((k,f,e),(s,a)) in table { println!("C {k} {f} {e} {s} {a}"); }
    });
    gen::examples();
}
