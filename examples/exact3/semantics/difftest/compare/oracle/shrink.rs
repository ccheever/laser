// The original shrink module runs unchanged. Script only its external calls.
// Each arm consumes the same replies. Record the entire order and payloads.
extern crate self as exact_plan;
use std::cell::RefCell;
use script::{Case,Event};

#[derive(Clone)]
pub struct Plan;
mod script {
    #[derive(Debug,Clone,PartialEq)]
    pub enum Event { Tap(String), Type(String,String), Clock(f64), TestClock(f64), Land, InputLand }
    #[derive(Clone)]
    pub struct Case { pub events: Vec<Event> }
}
fn event(t:u8) -> Event {
    match t {
        0=>Event::Tap("a".into()), 1=>Event::Type("x".into(),"y".into()),
        2=>Event::Clock(3.), 3=>Event::TestClock(4.), 4=>Event::Land, _=>Event::InputLand,
    }
}
fn tag(e:&Event)->u8 {
    match e { Event::Tap(_)=>0, Event::Type(..)=>1, Event::Clock(_)=>2,
        Event::TestClock(_)=>3, Event::Land=>4, Event::InputLand=>5 }
}
#[derive(Default,Debug,PartialEq)]
struct World { seed:u64, trace:Vec<u8>, seen:Vec<Vec<String>>, steps:usize }
thread_local! { static WORLD: RefCell<World> = RefCell::default(); }
fn push(value:u8) { WORLD.with_borrow_mut(|w| w.trace.push(value)) }
fn submit(op:u8, c:&Case) {
    push(op);
    push(c.events.len() as u8);
    for e in &c.events { push(tag(e)); }
}
fn random(seed:&mut u64)->u8 {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed>>56) as u8
}
fn reply(n:u8)->u8 {
    WORLD.with_borrow_mut(|w| {
        let v=random(&mut w.seed)%n;
        w.trace.push(v);
        v
    })
}
fn seen(lines:&[String]) { WORLD.with_borrow_mut(|w| w.seen.push(lines.to_vec())); }
mod oracle {
    use super::*;
    pub struct Oracle;
    impl Oracle {
        pub fn for_case(_:&Plan,c:&Case)->Self { submit(1,c); Self }
    }
}
mod observe {
    use super::*;
    pub struct Driver;
    impl Driver {
        pub fn new(_:Plan,_:oracle::Oracle)->(Self,Vec<String>) { (Self,vec!["boot".into()]) }
        pub fn step(&mut self, e:&Event)->Vec<String> {
            push(2); push(tag(e));
            WORLD.with_borrow_mut(|w| w.steps+=1);
            vec![reply(2).to_string(),format!("{e:?}")]
        }
    }
}
mod settle {
    pub fn delivered(lines:&[String])->bool { lines[0]=="1" }
}
fn compile(case:&Case)->Result<Plan,String> {
    submit(4,case);
    if reply(2)==0 { Err("refused".into()) } else { Ok(Plan) }
}
enum Verdict { Agree, Diverge { at:usize } }
struct Outcome { case:Case, verdict:Verdict, observations:Option<(Vec<String>,Vec<String>)> }
fn check(mut cases:Vec<Case>,batch:usize,label:&str)->Result<Vec<Outcome>,String> {
    assert_eq!((batch,cases.len(),label),(1,1,"fixture"));
    let case=cases.remove(0);
    submit(5,&case);
    let r=WORLD.with_borrow_mut(|w| random(&mut w.seed));
    if r<6 { push(2); return Err("unavailable".into()); }
    push(r%2);
    let verdict=if r%2==1 { Verdict::Diverge{at:0} } else { Verdict::Agree };
    let observations=(r>=64).then(|| (vec![r.to_string()],vec![]));
    Ok(vec![Outcome { case, verdict, observations }])
}
fn predicate(_:&[String])->bool {
    push(3);
    if reply(2)==1 { push(6); true } else { false }
}

#[derive(Debug,PartialEq)]
struct OutcomeTrace { world:World, lines:Vec<String>, kept:Vec<usize>, attempts:usize }

macro_rules! run {
    ($module:ident,$mode:ident,$case:ident,$seed:ident) => {{
        WORLD.with_borrow_mut(|w| *w=World{seed:$seed,..World::default()});
        let mut c=$case.clone();
        let mut lines=vec![];
        let mut kept=vec![];
        let mut attempts=0;
        let mut ok=true;
        match $mode {
            0=>{
                let x=$module::runner(&Plan,&c,&["old".into()],predicate,seen);
                lines=x.observation; kept=x.kept; attempts=x.candidates; c=x.case;
            },
            1=>match $module::divergence(&c,"fixture",seen) {
                Ok((best,n))=>{ c=best; attempts=n; },
                Err(s)=>{assert_eq!(s,"unavailable"); ok=false}
            },
            _=>{ (lines,kept)=$module::normalized(&Plan,&mut c); }
        }
        if ok {
            submit(0,&c);
            if $mode!=1 { for i in &kept {push(*i as u8)} }
            push(attempts.try_into().unwrap());
        } else {push(7)}
        let world=WORLD.with_borrow_mut(std::mem::take);
        OutcomeTrace {world,lines,kept,attempts}
    }};
}
static SKIP: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
fn main(){
    if let Some(i)=std::env::args().nth(2){SKIP.set(i.parse().unwrap()).unwrap();}
    let mut stream=1017;
    let rounds=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut attempts=0;
    for i in 0..rounds {
        let tags=match i/3 {
            0=>vec![],
            1=>vec![0,4], // authored clock data
            2=>vec![0,5,3,4], // original shrink test's splice
            3=>vec![1,5,3,3,2,0,3,4,5,0,0],
            4=>vec![5,3,3,4,5,3,2,2,2,1,1,0,5],
            _=>(0..random(&mut stream)%18).map(|_|random(&mut stream)%6).collect()
        };
        let case=Case{events:tags.iter().copied().map(event).collect()};
        let mode=i%3;
        let seed=stream;
        let ranges=original::ranges(&case.events);
        assert_eq!(ranges,adapted::ranges(&case.events));
        let want=run!(original,mode,case,seed);
        let got=run!(adapted,mode,case,seed);
        assert_eq!(got,want,"{i} {tags:?}");
        attempts+=want.attempts;
        if i<60 {
            let mut input=vec![mode as u8,tags.len() as u8];
            input.extend(&tags);
            input.push(ranges.len() as u8);
            for range in ranges { input.push(range.end as u8); }
            input.extend(want.world.trace);
            for b in input { print!("{b:02x}"); }
            println!();
        }
        random(&mut stream);
    }
    eprintln!("checked {rounds} shrink jobs, {attempts} completed candidate decisions");
}
