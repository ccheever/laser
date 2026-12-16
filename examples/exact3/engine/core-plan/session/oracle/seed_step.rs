use std::{cell::Cell,rc::Rc};
#[derive(Clone,Default)]
struct Log(Rc<Cell<u64>>);
impl Log {
    fn hit(&self,n:u64){self.0.set(self.0.get()*16+n);}
}
struct Plan {log:Log,slots:Vec<()>,bits:u32}
fn uses_data(p:&Plan,_:&exact_core_plan::Counts)->bool{p.bits&1!=0}
struct Book(Log);
impl Book {
    fn replace_host_facts(&mut self,_:Log){self.0.hit(5);}
    fn enable_accounts(&mut self)->Result<(),()>{self.0.hit(8);Err(())}
}
#[derive(Clone,Copy)]
struct Provider {
    accounts:bool,viewport:Option<()>,terminal_surface:Option<()>,host_facts:Option<()>,
    lower:fn(&Plan,(),(),(),&(),Option<((),())>,Option<()>,Option<()>)->Result<Box<Book>,String>,
}
struct Links {data:Option<Provider>,fetches:()}
#[derive(Default)]
struct State {data:Option<Box<Book>>,live_times:Option<Box<live_time::LiveTimes>>,kept_seed:Option<Box<Kept>>,open_modals:Vec<String>}
#[derive(Clone)]
struct Kept {entries:Vec<()>}
struct Carry {surface:(),open_modals:Vec<String>}
struct Seed {boot_inits:Vec<()>,carry:Carry}
mod terminal_reload {
    pub(super) fn filter_open_modals(p:&super::Plan,ids:&[String])->Vec<String>{p.log.hit(6);ids.to_vec()}
}
mod exact_core_data {
    pub(super) mod terminal_reload {
        pub(in super::super) fn set_initial_terminal_surface(book:&mut super::super::Book,_:()){book.0.hit(7);}
    }
}
mod live_time {
    #[derive(Default)]
    pub(super) struct LiveTimes {pub(super) context:TimeContext}
    #[derive(Default)]
    pub(super) struct TimeContext(pub(super) bool);
    impl TimeContext {
        pub(super) fn from_host_facts(f:&super::Log)->Self{f.hit(3);Self(true)}
    }
}
fn original<const DATA:bool,const CARRY:bool>(p:&Plan)->Result<State,String>{
    let bits=p.bits;
    let links=Links{fetches:(),data:(bits&2!=0).then_some(Provider{
        viewport:None,terminal_surface:None,host_facts:None,accounts:bits&4!=0,
        lower:|p,_,_,_,_,_,_,_|{
            p.log.hit(1);
            if p.bits&8!=0 {Err("lower".into())}else{Ok(Box::new(Book(p.log.clone())))}
        }
    })};
    let (lower,failure_readers,dependent_joins,viewport_sample)=((),(),(),());
    let mut used=exact_core_plan::Counts::default();
    if bits&16!=0 {used.insert("prop.datetime".into(),0);}
    let used=&used;
    let host_facts=(bits&32!=0).then(||p.log.clone());
    let keep=Kept{entries:vec![();usize::from(bits&64!=0)]};
    let kept_seed=(bits&128!=0).then_some(&keep);
    let mut seed=Seed{boot_inits:Vec::new(),carry:Carry{surface:(),open_modals:vec!["dialog".into()]}};
    let mut carry=(bits&256!=0).then_some(&mut seed);
    include!("original_seed_step.rs")
}
pub(super) fn cases(){
    for bits in 0u32..2048 {
        let p=Plan{bits,log:Log::default(),slots:vec![()]};
        let result=match (bits&512!=0,bits&1024!=0) {
            (false,false)=>original::<false,false>(&p),
            (false,true)=>original::<false,true>(&p),
            (true,false)=>original::<true,false>(&p),
            (true,true)=>original::<true,true>(&p),
        };
        let status=match result.as_ref().err().map(String::as_str){
            None=>0,Some("link the declared sources")=>10,Some("lower")=>11,other=>panic!("{other:?}"),
        };
        let state=result.unwrap_or_default();
        let clock=state.live_times.map_or(0,|t|1+u64::from(t.context.0));
        super::record(&format!("seed_step_{}",bits/128),243,"",&[],&[bits.into()],0,
            &[status,p.log.0.get(),state.data.is_some().into(),clock,state.kept_seed.is_some().into(),state.open_modals.len() as u64]);
    }
}
