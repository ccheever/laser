use exact_core_data::{host_facts::HostFacts, terminal_surface::Sample};
use exact_plan::{Plan, page::Page};
use exact_core_eval::Demand;
use std::{cell::Cell, rc::Rc};

struct ActionError;
#[derive(Default)]
struct ActionIntents { demands: std::collections::BTreeMap<usize, Demand> }

#[derive(Clone, Default)]
struct Log(Rc<Cell<u64>>);
impl Log {
    fn push(&self, n:u64) { self.0.set(self.0.get()*16+n); }
}
struct Data {
    log: Log,
    surface: Option<Sample>,
    host: Option<HostFacts>,
}
impl Data {
    fn replace_terminal_surface(&mut self, next: Sample) -> Option<Sample> {
        self.log.push(1);
        let sample=self.surface.as_mut()?;
        (*sample!=next).then(||std::mem::replace(sample,next))
    }
    fn replace_host_facts(&mut self, next: HostFacts) -> Option<HostFacts> {
        self.log.push(2);
        let host=self.host.as_mut()?;
        (*host!=next).then(||std::mem::replace(host,next))
    }
    fn replace_window_page(&mut self, next:Option<Page>) -> Option<Page> {
        self.log.push(3);
        std::mem::replace(&mut self.host.as_mut()?.window_page,next)
    }
    fn host_facts(&self) -> Option<&HostFacts> { self.host.as_ref() }
    fn host_fact_rows(&self) -> &[usize] { if self.host.is_some() { &[0] } else { &[] } }
    fn surface_rows(&self) -> &[usize] { &[1] }
}
struct Live { context:f64 }
struct State { data:Option<Data>, live_times:Option<Live> }
struct Session<'a,const DATA:bool> {
    plan:&'a Plan, state:Option<State>, log:Log, fail:bool,
    rows:u64, staged:u64,
}
impl<const DATA:bool> Session<'_,DATA> {
    fn settle(&mut self, _: &(), writer:impl FnOnce(&Plan,&State)->Result<ActionIntents,ActionError>,
              _:impl FnOnce(&mut (), &State)->Result<(),ActionError>) -> Result<(),ActionError> {
        self.log.push(4);
        let Some(s)=self.state.as_ref() else { return Err(ActionError); };
        self.staged=s.live_times.as_ref().map_or(0,|t|t.context as u64);
        self.rows=writer(self.plan,s)?.demands.keys().fold(0,|mask,&i|mask|(1<<i));
        if self.fail { Err(ActionError) } else { Ok(()) }
    }
    fn set_time_context(&mut self, next:f64) -> Result<bool,ActionError> {
        self.log.push(5);
        let Some(live)=self.state.as_mut().and_then(|s|s.live_times.as_mut()) else { return Ok(false); };
        if live.context==next { return Ok(false); }
        if self.fail { return Err(ActionError); }
        live.context=next;
        Ok(true)
    }
}
mod methods {
    use super::*;
    fn refresh_rows(rows:&[usize])->ActionIntents {
        ActionIntents{demands:rows.iter().map(|&id|(id,Demand::Refresh)).collect()}
    }
    include!("original_host.rs");
}
fn probe<const DATA:bool>(plan:&Plan, kind:u64, f:u64) {
    let log=Log::default();
    let mut previous=HostFacts::default();
    previous.epoch_at_zero=1.;
    if f&64!=0 { previous.window_page=Some(Page::default()); }
    let fresh=f&16!=0;
    let mut s=Session::<DATA>{
        plan, log:log.clone(), rows:0, staged:0, fail:f&32!=0,
        state:(f&1!=0).then(||State{
            data:(f&2!=0).then(||Data{
                log:log.clone(),surface:(f&4!=0).then(Sample::default),
                host:(f&4!=0).then(||previous.clone())
            }),
            live_times:(f&8!=0).then_some(Live{context:1.})
        }),
    };
    let next=Page::from_bits(Page::default().bits()^16);
    let mut facts=previous;
    if fresh { facts.epoch_at_zero=2.; }
    let result=match kind {
        0=>s.update_terminal_surface(Sample{seq:fresh.into(),..Default::default()}),
        1=>s.update_host_facts(facts),
        2=>s.set_window_page(if fresh {next} else {Page::default()}),
        3=>s.refresh_terminal_sources(if fresh {&["left"]} else {&["missing"]}),
        _=>Ok(s.host_facts().is_some()),
    };
    let state=s.state.as_ref();
    let data=state.and_then(|s|s.data.as_ref());
    let host=data.and_then(|d|d.host.as_ref());
    let out=[
        match result {Ok(false)=>0, Ok(true)=>1, Err(_)=>2}, log.0.get(), s.rows, s.staged,
        state.and_then(|s|s.live_times.as_ref()).map_or(0,|t|t.context as u64),
        data.and_then(|d|d.surface.as_ref()).map_or(0,|t|t.seq),
        host.map_or(0,|t|t.epoch_at_zero as u64),
        host.and_then(|h|h.window_page).map_or(0,|p|if p==next {2} else {1}),
    ];
    super::record(&format!("host_change_{kind}"),183,"",&[],&[kind,f,DATA.into()],0,&out);
}
pub fn cases() {
    refresh_cases();
    let p=contract::compile(r#"type Page = { hasFocus: bool, visibilityState: string }
component App:
  resource page = exactPage() as shape Page
  resource a = left() as shape number
  view:
    text "host"
"#).unwrap();
    assert_eq!(p.str(p.resources[0].source),"exactPage");
    for kind in 0..5 {
        for f in 0..128 {
            probe::<true>(&p,kind,f);
            probe::<false>(&p,kind,f);
        }
    }
}

fn refresh_batch<const DATA:bool>(plan:&Plan, sources:&[&str], label:&str) {
    let mut s=Session::<DATA>{
        plan,log:Log::default(),rows:0,staged:0,fail:false,
        state:Some(State{data:None,live_times:None}),
    };
    let changed=s.refresh_terminal_sources(sources).unwrap_or_else(|_|panic!("refresh refused"));
    let mut text=String::new();
    let mut ends=Vec::new();
    for name in sources.iter().copied().chain(plan.resources.iter().map(|r|plan.str(r.source))){
        text.push_str(name);
        ends.push(text.len() as u64);
    }
    let mut out=vec![u64::from(changed)];
    out.extend((0..plan.resources.len()).filter(|i|s.rows&(1<<i)!=0).map(|i|i as u64));
    super::record(label,197,&text,&ends,&[sources.len() as u64,u64::from(DATA)],0,&out);
}

fn refresh_cases(){
    let p=contract::compile(r#"type Page = { hasFocus: bool, visibilityState: string }
component App:
  resource page = exactPage() as shape Page
  resource a = left() as shape number
  resource b = right() as shape number
  resource c = left() as shape number
  resource d = leftward() as shape number
  view:
    text "host"
"#).unwrap();
    let names=["left","right","exactPage","leftward","Left","🐾","","left"];
    for mask in 0u32..256{
        let label=format!("refresh_batch_{}",mask/32);
        let selected=names.iter().copied().enumerate().filter(|(i,_)|mask&(1<<i)!=0)
            .map(|(_,s)|s).collect::<Vec<_>>();
        refresh_batch::<true>(&p,&selected,&label);
        refresh_batch::<false>(&p,&selected,&label);
    }
}
