type Turn=u32;
mod k { include!("abi/data.rs"); }
use std::collections::BTreeMap;

fn random(seed:&mut u64)->u64 {
    *seed^=*seed<<13;
    *seed^=*seed>>7;
    *seed^=*seed<<17;
    *seed
}

fn table(seed:&mut u64)->usize {
    let mut reference=BTreeMap::new();
    let mut map=k::ce_data_conditional_new().unwrap();
    let mut rows=Vec::new();
    let mut count=0;
    for step in 0..1_000_000 {
        let r=random(seed);
        let ticket=match r%32 {0=>0,1=>u64::MAX,n=>n<<32};
        let entry=k::CeConditional{ticket,resource:random(seed),a:random(seed),b:r,c:!r,d:random(seed)};
        if r&32!=0 {
            loop {
                match k::ce_data_keep_bind(&mut map,&mut rows,&entry).unwrap(){
                    1=>break,
                    2=>{
                        assert_eq!(map.count as usize,rows.len());
                        assert_eq!(reference.len(),rows.len());
                        rows.push(k::CeConditional::default())
                    }
                    x=>panic!("put {step} {entry:?} status {x}")
                }
            }
            reference.insert(ticket,entry);
        } else {
            let mut out=entry;
            let expected=reference.remove(&ticket);
            let got=k::ce_cancelled_work(&mut map,&mut rows,ticket,&mut out).unwrap();
            assert_eq!(got,expected.is_some() as u32,"take {step} {ticket}");
            assert_eq!(out,expected.unwrap_or(entry),"value {step} {ticket}");
        }
        assert_eq!(map.count as usize,reference.len());
        assert!(reference.values().eq(&rows[..reference.len()]),"order after {step} {entry:?}");
        count+=1;
    }
    count
}

mod turns {
use super::*;
struct TurnLog {forgotten:u64,turns:Vec<u32>}
impl TurnLog {
    // NEXT_INDEX
    // SINCE
}
pub fn journal(seed:&mut u64)->usize {
    let mut count=0;
    for _ in 0..1000 {
        let mut log=TurnLog{forgotten:random(seed)>>1,turns:vec![0;(random(seed)%16) as usize]};
        let first=log.next_index();
        let mut store=k::ce_data_turn_begin(log.forgotten,log.turns.len() as u32).unwrap();
        let mut handles=vec![0;64];
        for i in 0..64 {
            let index=log.next_index();
            assert_eq!(k::ce_data_turn_index(&store).unwrap(),index);
            let handle=(random(seed) as u32)|1;
            log.turns.push(handle);
            assert_eq!(k::ce_data_turn_append(&mut store,&mut handles,index,handle).unwrap(),handle);
            let probe=first+random(seed)%(i+2);
            let expected=log.since(probe).first().copied().unwrap_or_default();
            assert_eq!(k::ce_data_turn_get(&store,&handles,probe).unwrap(),expected);
            count+=1;
        }
    }
    count
}

}
mod exact_core_plan {
    pub mod host_facts {pub type HostFacts=u64;}
}
#[derive(Debug,PartialEq)]
enum Verdict {Accepted, CommitRefused}
struct Host {facts:Option<Box<u64>>}
struct Session {facts:Option<u64>,result:Result<bool,()>,calls:Vec<u64>}
impl Session {
    fn host_facts(&self)->Option<&u64>{self.facts.as_ref()}
    fn update_host_facts(&mut self,candidate:u64)->Result<bool,()>{
        self.calls.push(candidate);
        self.result
    }
}
struct Status(bool);
impl Status {fn changed(&mut self,_:bool){self.0=true}}
struct View {status:Status}
struct Engine {host:Host,session:Option<Session>,view:View}
impl Engine {
    // HOST_UPDATE
}
fn hosts(seed:&mut u64)->usize {
    let mut count=0;
    for i in 0..8192 {
        let host=(i&1!=0).then(||random(seed));
        let sample=(i&2!=0).then(||random(seed));
        let outcome=(i>>2)%4;
        let result=match outcome {1=>Ok(false),2=>Ok(true),_=>Err(())};
        let session=(outcome!=0).then_some(Session{facts:sample,result,calls:vec![]});
        let mut engine=Engine{host:Host{facts:host.map(Box::new)},session,view:View{status:Status(false)}};
        let mask=random(seed);
        let want=engine.update_host_facts(move |x|*x^=mask);
        let mut candidate=match k::ce_data_fact_source(host.is_some(),outcome!=0 && sample.is_some()).unwrap(){
            0=>host.unwrap(),1=>sample.unwrap(),2=>0,_=>unreachable!()
        };
        let mut job=k::ce_facts_start(1,2,if outcome==0 {0} else {3}).unwrap();
        assert_eq!(k::ce_data_host_request(&mut job).unwrap(),1);
        candidate^=mask;
        assert_eq!(k::ce_data_host_request(&mut job).unwrap(),0);
        let called=k::ce_data_host_updated(&mut job,2).unwrap();
        assert_eq!(called,if outcome==0 {0}else{3});
        if let Some(session)=engine.session {assert_eq!(session.calls,[candidate]);}
        let op=k::ce_data_host_commit(&mut job,2,outcome).unwrap();
        assert_eq!(want,match op{44|45=>Verdict::Accepted,15=>Verdict::CommitRefused,_=>panic!("op {op}")});
        assert_eq!(engine.view.status.0,op==45);
        assert_eq!(engine.host.facts.as_deref().copied(),if op==15{host}else{Some(candidate)});
        count+=1;
    }
    count
}
fn main(){
    let mut seed=0x65a97f342;
    println!("{{\"conditional\":{},\"turns\":{},\"host_updates\":{}}}",table(&mut seed),turns::journal(&mut seed),hosts(&mut seed));
}
