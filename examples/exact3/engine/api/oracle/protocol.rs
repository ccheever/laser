use super::*;

// A receiver that implements only the required methods. Default methods
// are the ones in the unmodified API. Unexpected calls invalidate a trace.
struct Receiver(u32);
impl Engine for Receiver {
    type Capability=();
    fn info(_: &())->CapabilityInfo {unreachable!()}
    fn post(&mut self,_:Event)->Verdict {unreachable!()}
    fn run(&mut self)->Verdict {unreachable!()}
    fn sync(&mut self,_:Question)->Result<Answered,Verdict>{unreachable!()}
    fn deliver(&mut self,_:&(),_:Reply)->Verdict {self.0+=1; Verdict::Consumed}
    fn take_work(&mut self)->Vec<Work<()>> {unreachable!()}
    fn take_cancelled(&mut self)->Vec<Ticket>{unreachable!()}
    fn resize(&mut self,_:Viewport)->Verdict {self.0+=1; Verdict::Idle}
    fn acknowledge(&mut self,_:Acknowledgement)->Verdict {unreachable!()}
    fn refuse(&mut self,_:Acknowledgement)->Verdict {unreachable!()}
    fn take_revision(&mut self)->Result<Option<Revision>,String>{unreachable!()}
    fn open(&mut self,_:&str)->Result<String,Refusal>{unreachable!()}
    fn url(&self)->String{unreachable!()}
    fn turns(&self,from:u64)->Vec<Turn>{
        assert_eq!(from,0);
        vec![Turn {index:7,cause:Cause::Deliver(1),reads:vec![],writes:vec![],
            verdict: Verdict::Queued,released:vec![],cancelled:vec![],url:"/".into(),arrival:None};3]
    }
}

pub fn vectors() {
    let causes=[Cause::Open("/".into()),Cause::Event(Event::Back),Cause::Deliver(8),
        Cause::Edit("edit".into()),Cause::ClockFired(9u32)];
    for (tag,cause) in causes.into_iter().enumerate() {
        let mut calls=0;
        let turn=Turn {index:7,cause,reads:vec![],writes:vec![],verdict:Verdict::Queued,
            released:vec![5,7],cancelled:vec![3],url:"/".into(),arrival:2u32};
        let mapped=turn.map_record(|v|{calls+=1;v+5},|a|a*3);
        let (result,word)=match mapped.cause {
            Cause::Open(s)=>{assert_eq!(s,"/");(0,0)},
            Cause::Event(Event::Back)=>(1,0),
            Cause::Deliver(t)=>(2,t),
            Cause::Edit(s)=>{assert_eq!(s,"edit");(3,0)},
            Cause::ClockFired(f)=>(4,u64::from(f)),
            _=>unreachable!()
        };
        println!("mapping {tag} {calls} {result} {word} {} {} {} {}",mapped.arrival,mapped.index,
            mapped.released.len(),mapped.cancelled.len());
    }
    for a in [None,Some(Arrival::try_from(3.).unwrap())] {
        let mut e=Receiver(0);
        let reply=Reply::Failed{kind:FailureKind::Timeout,message:"".into()};
        let v=e.replay_delivery(&(),reply,a);
        let (resize,key)=e.resize_recorded(DEFAULT_VIEWPORT,a);
        assert!(key.is_none());
        assert_eq!(e.post_worker(Event::Back,a),Err(Event::Back));
        e.forget_turns(1);
        let done=e.retire_step();
        println!("defaults {} {} {} {} {} {} {}",a.is_some() as u8,v as u32,resize as u32,e.0,
            e.next_turn_index(),e.completions_held() as u8,done as u8);
    }
}
