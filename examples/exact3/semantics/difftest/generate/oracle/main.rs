#![allow(dead_code,unused_imports)]
mod rng;
mod gen;
mod candidate;
mod dt_ffi;
#[derive(Debug,PartialEq)]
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
    bindings::ffi::dt_gen_choice(state,kind,facts).unwrap() as usize
}
static BYPASS:std::sync::OnceLock<String>=std::sync::OnceLock::new();
thread_local! { static CLEAN:std::cell::Cell<bool>=const {std::cell::Cell::new(false)}; }
fn selected(name:&str)->bool { !CLEAN.get() && BYPASS.get().is_some_and(|x|x==name) }
fn replace()->bool { matches!(std::env::args().nth(2).as_deref(),Some("reply" | "substitute")) }
fn hex(s:&str)->String{s.bytes().map(|b|format!("{b:02x}")).collect()}
fn main(){
    BYPASS.set(std::env::args().nth(1).unwrap_or_default()).unwrap();
    if std::env::args().nth(2).as_deref()==Some("substitute") {
        return gen::substitution(BYPASS.get().unwrap());
    }
    if BYPASS.get().unwrap()=="names" {gen::examples();}
    let sequences=if selected("choice") || BYPASS.get().unwrap().starts_with("nav_") {0} else {gen::sequences()};
    let programs=gen::exercise();
    let scanned=gen::scan();
    let navigation=gen::nav_comparison();
    TABLE.with_borrow(|(n,table)|{
        println!("{programs} {n} {scanned} {sequences} {navigation}");
        for ((k,f,e),(s,a)) in table { println!("C {k} {f} {e} {s} {a}"); }
    });
    gen::examples();
    gen::vectors();
    gen::nav_samples();
}
