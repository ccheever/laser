use std::sync::Mutex;
type Ticket=u64;
struct Work<C>{capability:C}
struct WorkerCapability{ticket:u64}
struct WorkerSession{
    work_queue:VecDeque<Work<WorkerCapability>>,
    pending_replies:VecDeque<(WorkerCapability,())>,
    cancelled_queue:VecDeque<Ticket>,
}
struct EngineCues(Vec<u8>);
impl EngineCues {
    fn take_haptics(&mut self,mut f:impl FnMut(u8)){
        for c in self.0.drain(..){f(c)}
    }
}
struct Loader{engine:EngineCues}
struct Meta {closed:bool,haptics:Vec<u8>}
struct WorkerCore{loaded:Loader,meta:(Mutex<Meta>,)}
type CapabilityInfo=u64;
enum Notice{Start{id:u64,stamp:u64,stream:bool},Cancel(u64)}
struct Publisher{activated:bool}

fn worker_cases() {
    let mut keys=KeyCompletion::default();
    for (finish,r) in include!("keys.rs"){
        let wake=if finish {keys.finish(r)} else {keys.needs_wake(r)};
        println!("key {finish} {r} {wake} {} {} {} {}",keys.ready.is_some() as u32,
                 keys.ready.unwrap_or(0),keys.waiting.is_some() as u32,keys.waiting.unwrap_or(0));
    }
    for n in 0..3{
        for &v in Verdict::ALL{
            let mut r=match n {0=>Recovery::Ready,1=>Recovery::Whole,_=>Recovery::Waiting};
            r.refused(v);
            println!("recover {n} {} {}",v as u32,r as u32);
        }
    }
    for active in [false,true] {
        for post in [Verdict::Queued,Verdict::Accepted,Verdict::Dropped]{
            for commit in [Verdict::Accepted,Verdict::Queued,Verdict::AppRefused]{
                let mut publisher=Publisher{activated:false};
                publisher.posted(active,post);
                publisher.committed(commit);
                println!("activate {active} {} {} {}",post as u32,commit as u32,publisher.activated);
            }
        }
    }
    for stream in [false,true] {
        for drain in [false,true] {
            let mut p=Projection::default();
            p.push(Notice::Start{id:1,stamp:7,stream});
            p.push(Notice::Start{id:2,stamp:8,stream:true});
            if drain {p.notices.clear()}
            let before=p.settled();
            p.push(Notice::Cancel(1));
            let id=match p.notices[0] {Notice::Start{id,..}|Notice::Cancel(id)=>id};
            println!("module {stream} {drain} {before} {} {} {id} {}",p.live.len(),p.notices.len(),p.settled());
        }
    }
    for closed in [false,true] {
        for old in [vec![],vec![4,1]]{
            for cues in [vec![],vec![0],vec![3,5],vec![255,77,255]]{
                let mut core=WorkerCore{meta:(Mutex::new(Meta{closed,haptics:old.clone()}),),
                    loaded:Loader{engine:EngineCues(cues.clone())}};
                let wake=core.publish_haptics();
                let meta=core.meta.0.lock().unwrap();
                println!("haptic {closed} {} {} {wake} {}",list(&old),list(&cues),list(&meta.haptics));
            }
        }
    }
    let mut pending=VecDeque::from([1]);
    for (payload,post) in [(2,Err(Verdict::QueueFull)),(3,Ok(7))] {
        let accepted=admit_signal(&mut pending,payload,||post).is_ok();
        println!("signal {} {accepted} {}",pending.len()-usize::from(accepted),pending.len());
    }
    let mut seed=19u32;
    for i in 0..36 {
        let mut sample=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>28) as u64};
        let mut batch=|n| (0..n).map(|_|sample()).collect::<Vec<_>>();
        let (work,replies,cancel)=match i {
            0=>(vec![3],vec![5],vec![3,5,4]),
            1=>(vec![0,0],vec![0,7],vec![0,7,7,9,9]),
            _=>(batch(i%5),batch(i%4),batch(i%7)),
        };
        let mut s=WorkerSession{work_queue:VecDeque::new(),pending_replies:replies.iter()
            .map(|&ticket|(WorkerCapability{ticket},())).collect(),cancelled_queue:VecDeque::new()};
        s.receive_requests(work.iter().map(|&ticket|Work{capability:WorkerCapability{ticket}}).collect(),cancel.clone());
        let left=s.work_queue.iter().map(|w|w.capability.ticket).collect::<Vec<_>>();
        let right=s.pending_replies.iter().map(|p|p.0.ticket).collect::<Vec<_>>();
        println!("retire {} {} {} {} {} {}",list(&work),list(&replies),list(&cancel),list(&left),list(&right),list(s.cancelled_queue.make_contiguous()));
    }
}
fn list<T:ToString>(xs:&[T])->String {
    if xs.is_empty(){return "-".into()}
    xs.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")
}
