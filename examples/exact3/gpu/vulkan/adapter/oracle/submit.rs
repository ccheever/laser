// The reference is the pinned module, including real mpsc and worker code.
// The host below records arguments at ash's API boundary. It issues no GPU work.
use ash::vk::{self,Handle};
use std::{cell::{RefCell,Cell},rc::Rc,sync::{Arc,Mutex,mpsc},time::{Instant,Duration},io::Write};
type Result<T>=std::result::Result<T,vk::Result>;
#[derive(Debug)]
enum SubmitError{Before(vk::Result),Queue(vk::Result)}
enum Point{End,ResetFence,Submit,Completed,Wait,Idle}
struct Encoder{cmd:vk::CommandBuffer}
mod model{pub fn truncated_fence_serials()->bool{super::SHORT.get()}}
thread_local!{static SHORT:Cell<bool>=const{Cell::new(false)};static INJECTED:Cell<bool>=const{Cell::new(false)};}
mod trace{pub fn injected(){super::INJECTED.set(true)}}
mod present{
    use super::*;
    pub const BOUND:Duration=Duration::from_secs(1);
    pub struct Picture{pub wait:vk::Semaphore,pub signal:vk::Semaphore}
    pub struct Presentation{pub pictures:std::collections::BTreeMap<u32,Picture>}
}
mod surface_boundary{
    use super::*;
    pub enum Event{Submit(u64,Vec<vk::Semaphore>,Vec<vk::Semaphore>)}
}
macro_rules! native{($c:expr,$op:ident)=>{}}
#[path="../src/ffi/submit.rs"] mod stock;
type Fields=Vec<(usize,u64)>;
struct Event(u32,Fields,u32,i32);
#[derive(Default)]
struct Host{calls:Vec<Event>,fail:u32,code:i32}
#[derive(Default,Clone)]
struct Raw(Arc<Mutex<Host>>);
impl Raw{
    fn push(&self,id:u32,args:Fields,status:u32,code:i32){
        self.0.lock().unwrap().calls.push(Event(id,args,status,code));
    }
    fn call(&self,id:u32,args:Fields)->Result<()>{
        let mut h=self.0.lock().unwrap();
        let bad=id==h.fail;
        let e=if bad{h.code}else{0};
        h.calls.push(Event(id,args,bad as u32,e));
        if bad{Err(vk::Result::from_raw(e))}else{Ok(())}
    }
    unsafe fn end_command_buffer(&self,c:vk::CommandBuffer)->Result<()>{self.call(11,vec![(7,c.as_raw())])}
    unsafe fn reset_fences(&self,f:&[vk::Fence])->Result<()>{
        assert_eq!(f.len(),1);self.call(13,vec![(20,f[0].as_raw())])
    }
    unsafe fn queue_submit(&self,q:vk::Queue,infos:&[vk::SubmitInfo<'_>],f:vk::Fence)->Result<()>{
        assert_eq!(infos.len(),1);
        let info=&infos[0];
        let count=info.wait_semaphore_count as usize;
        assert_eq!(info.command_buffer_count,1);
        // SAFETY: The original caller lends these arrays and its optional
        // timeline structure for this synchronous call, with the stated counts.
        let args=unsafe{
            let mut a=vec![(20,q.as_raw()),(21,(*info.p_command_buffers).as_raw()),(22,f.as_raw()),(23,info.signal_semaphore_count as u64),(14,count as u64)];
            for i in 0..count{
                let k=26+5*i;
                a.extend([(k,(*info.p_wait_semaphores.add(i)).as_raw()),(k+1,(*info.p_signal_semaphores.add(i)).as_raw()),(k+2,(*info.p_wait_dst_stage_mask.add(i)).as_raw() as u64)]);
            }
            if !info.p_next.is_null(){
                let t=&*info.p_next.cast::<vk::TimelineSemaphoreSubmitInfo<'_>>();
                assert_eq!((t.wait_semaphore_value_count,t.signal_semaphore_value_count),(count as u32,count as u32+1));
                for i in 0..count{
                    a.extend([(29+5*i,*t.p_wait_semaphore_values.add(i)),(30+5*i,*t.p_signal_semaphore_values.add(i))]);
                }
                a.extend([(24,(*info.p_signal_semaphores.add(count)).as_raw()),(25,*t.p_signal_semaphore_values.add(count))]);
            }else{a.extend([(24,0),(25,0)])}
            a
        };
        self.call(15,args)
    }
    unsafe fn wait_for_fences(&self,f:&[vk::Fence],all:bool,n:u64)->Result<()>{
        assert!(all);assert_eq!(f.len(),1);
        self.call(if n==0{25}else{26},vec![(20,n),(21,f[0].as_raw())])
    }
    fn timeline(&self,op:u32,i:&vk::SemaphoreWaitInfo<'_>,n:u64)->Result<()>{
        assert_eq!(i.semaphore_count,1);
        // SAFETY: Both single-element arrays live until this call returns.
        unsafe{self.call(op,vec![(20,n),(21,(*i.p_semaphores).as_raw()),(22,*i.p_values)])}
    }
    unsafe fn wait_semaphores(&self,i:&vk::SemaphoreWaitInfo<'_>,n:u64)->Result<()>{self.timeline(if n==0{29}else{30},i,n)}
    unsafe fn queue_wait_idle(&self,q:vk::Queue)->Result<()>{
        self.push(32,vec![(20,q.as_raw())],0,0);
        let h=self.0.lock().unwrap();
        if h.fail==33{Err(vk::Result::from_raw(h.code))}else{Ok(())}
    }
}
struct Ext(Raw);
impl Ext{
    unsafe fn wait_semaphores(&self,i:&vk::SemaphoreWaitInfo<'_>,n:u64)->Result<()>{self.0.timeline(if n==0{27}else{28},i,n)}
}
struct Extensions{timeline:Option<Ext>}
struct Instance{_entry:Arc<()>}
struct Boundary{
    events:Vec<surface_boundary::Event>,
    idle_return:Option<(mpsc::Sender<()>,mpsc::Receiver<()>)>
}
struct Trace{boundary:Option<Boundary>,hold:bool,raw:Raw}
impl Trace{
    fn pending(&mut self,s:u64,n:Option<u64>)->bool{
        if let Some(x)=n{assert_eq!(x,1_000_000_000)}
        self.raw.push(if n.is_some(){23}else{22},vec![(1,s)],self.hold as u32,0);
        self.hold
    }
}
struct Wsi{submitted:Cell<u64>}
struct Context{
    raw:Raw,instance:Rc<Instance>,queue:vk::Queue,fences:[vk::Fence;3],semaphore:vk::Semaphore,
    trace:RefCell<Trace>,extensions:Extensions,wsi:Option<Wsi>,idle_wait:RefCell<Option<mpsc::Receiver<Result<()>>>>,
}
impl Context{
    fn inject(&self,p:Point)->Result<()>{
        self.raw.call(match p{Point::End=>10,Point::ResetFence=>12,Point::Submit=>14,Point::Completed=>20,Point::Wait=>21,Point::Idle=>31},vec![])
    }
    fn boundary<T>(&self,f:impl FnOnce(&mut Boundary)->T)->Option<T>{self.trace.borrow_mut().boundary.as_mut().map(f)}
    fn note_queue_idle(&self){self.raw.push(35,vec![],0,0)}
    fn observe(&self,e:vk::Result){self.raw.push(34,vec![(16,e.as_raw() as u32 as u64)],0,0)}
}
const SERIAL:u64=(1u64<<48)+5;
fn context(mode:u32,fail:u32,code:i32,b:bool,w:bool,hold:bool)->Context{
    let raw=Raw(Arc::new(Mutex::new(Host{fail,code,..Default::default()})));
    Context{extensions:Extensions{timeline:(mode==2).then(||Ext(raw.clone()))},
        instance:Rc::new(Instance{_entry:Arc::new(())}),queue:vk::Queue::from_raw(0x200000003),
        fences:[17,18,19].map(vk::Fence::from_raw),semaphore:vk::Semaphore::from_raw(if mode==0{0}else{0x300000002}),
        trace:RefCell::new(Trace{boundary:b.then(||Boundary{events:vec![],idle_return:None}),hold,raw:raw.clone()}),
        wsi:w.then(||Wsi{submitted:Cell::new(!SERIAL)}),idle_wait:RefCell::new(None),raw}
}
fn row(c:&Context,op:u64)->Vec<u64>{
    let mut q=vec![0;26];
    q[0]=op;q[1]=SERIAL;q[2]=c.semaphore.as_raw();q[3]=c.extensions.timeline.is_some() as u64;
    for (i,f) in c.fences.iter().enumerate(){q[4+i]=f.as_raw()}
    q[7]=0x500000006;q[8]=c.queue.as_raw();q[9]=c.idle_wait.borrow().is_some() as u64;
    q[10]=91;q[11]=35;q[13]=SHORT.get() as u64;
    q[18]=c.trace.borrow().boundary.is_some() as u64;q[19]=c.wsi.is_some() as u64;q
}
fn pairs(p:&Fields)->String{p.iter().map(|(i,v)|format!("{i}={v}")).collect::<Vec<_>>().join(",")}
fn check(file:&mut std::fs::File,c:&Context,mut q:Vec<u64>,answer:std::result::Result<u32,(u32,vk::Result)>){
    let mut events=std::mem::take(&mut c.raw.0.lock().unwrap().calls);
    if INJECTED.replace(false){events.push(Event(24,vec![],0,0))}
    let (done,mut args)=match answer{Ok(v)=>(v,vec![]),Err((tag,e))=>(tag,vec![(16,e.as_raw() as u32 as u64)])};
    args.push((9,c.idle_wait.borrow().is_some() as u64));
    events.push(Event(done,args,0,0));
    writeln!(file,"start {}",q.iter().map(u64::to_string).collect::<Vec<_>>().join(",")).unwrap();
    let(mut status,mut code)=(0,0);
    for Event(op,fields,reply,native) in events{
        let next=runtime_bridge::gv_submit_next(&mut q,status,code).unwrap();
        assert_eq!(next,op,"request mismatch q={q:?}");
        assert_eq!(q[0],op as u64);
        for &(k,v) in &fields{assert_eq!(q[k],v,"argument {k} for {op} q={q:?}")}
        writeln!(file,"step {status}|{code}|{op}|{}.",pairs(&fields)).unwrap();
        (status,code)=(reply,native);
    }
}
fn normal(r:Result<()>)->std::result::Result<u32,(u32,vk::Result)>{r.map(|_|90).map_err(|e|(93,e))}
fn boolean(r:Result<bool>)->std::result::Result<u32,(u32,vk::Result)>{r.map(|b|if b{92}else{91}).map_err(|e|(93,e))}
#[test]
fn scripted_submit(){
    let mut file=std::fs::File::create(std::env::var_os("GV_FLOW").unwrap()).unwrap();
    let command=Encoder{cmd:vk::CommandBuffer::from_raw(0x500000006)};
    for fail in [0,10,11]{
        let c=context(0,fail,-4,false,false,false);
        check(&mut file,&c,row(&c,0),normal(c.end(&command)));
    }
    for mode in 0..2{for n in [0u32,1,2,3,7]{for fail in [0,12,13,14,15]{for short in [false,true]{
        SHORT.set(short);
        let c=context(mode,fail,if short{-4}else{-3},!short,n%2==0,false);
        let mut q=row(&c,1);q[14]=n as u64;
        let mut batch=present::Presentation{pictures:Default::default()};
        for i in (0..n).rev(){
            batch.pictures.insert(i,present::Picture{wait:vk::Semaphore::from_raw(0x600000000+i as u64),signal:vk::Semaphore::from_raw(0x700000000+i as u64)});
        }
        for p in batch.pictures.values(){q.extend([p.wait.as_raw(),p.signal.as_raw(),91,92,93])}
        let result=c.submit(&command,SERIAL,&batch).map(|_|90).map_err(|e|match e{SubmitError::Before(r)=>(94,r),SubmitError::Queue(r)=>(95,r)});
        c.boundary(|b|{for surface_boundary::Event::Submit(serial,waits,signals) in &b.events{
            let mut fields=vec![(1,*serial),(14,waits.len() as u64)];
            assert_eq!(signals.len(),waits.len());
            for (i,(a,b)) in waits.iter().zip(signals).enumerate(){fields.extend([(26+5*i,a.as_raw()),(27+5*i,b.as_raw())])}
            c.raw.push(16,fields,0,0)
        }});
        if let Some(w)=&c.wsi{if w.submitted.get()!=!SERIAL{c.raw.push(17,vec![(1,w.submitted.get())],0,0)}}
        check(&mut file,&c,q,result);
    }}}}
    SHORT.set(false);
    for mode in 0..3{for op in [2,3]{for hold in [false,true]{for code in [0,2,-4,-2]{for inject in [false,true]{
        let requested=if inject{18+op}else{25+2*([0,2,1][mode as usize])+op-2};
        let c=context(mode,if code==0{0}else{requested},code,false,false,hold);
        let q=row(&c,op as u64);
        let answer=if op==2{boolean(c.completed(SERIAL))}else{normal(c.wait(SERIAL))};
        check(&mut file,&c,q,answer);
    }}}}}
    idle(&mut file);
}
fn delivery(c:&Context,status:u32,code:i32,timeout:u64){
    let mut h=c.raw.0.lock().unwrap();
    let at=h.calls.iter().position(|e|e.0==34||e.0==35).unwrap_or(h.calls.len());
    h.calls.insert(at,Event(33,vec![(20,timeout)],status,code));
}
fn idle(file:&mut std::fs::File){
    let later=||Instant::now()+Duration::from_secs(30);
    let c=context(0,0,0,false,false,false);
    check(file,&c,row(&c,5),boolean(c.finish_idle_wait(later())));
    for op in [4,5,6]{for code in [0,-4,-2,2]{
        let c=context(0,33,code,false,false,false);
        if op==5{
            let(tx,rx)=mpsc::channel();
            tx.send(if code==0{Ok(())}else{Err(vk::Result::from_raw(code))}).unwrap();
            c.idle_wait.replace(Some(rx));
        }else if code==0{c.raw.0.lock().unwrap().fail=0}
        let q=row(&c,op);
        let answer=match op{4=>normal(c.idle_until(later())),5=>boolean(c.finish_idle_wait(later())),_=>normal(c.wait_queue(later()))};
        delivery(&c,(code!=0) as u32,code,56);
        check(file,&c,q,answer);
    }}
    for e in [-4,2]{
        let c=context(0,31,e,false,false,false);
        let q=row(&c,4);
        check(file,&c,q,normal(c.idle_until(later())));
    }
    // A suspended sender gives a deterministic timeout, then disconnection.
    // The reference keeps the receiver on both paths.
    let c=context(0,0,0,false,false,false);
    let(tx,rx)=mpsc::channel();
    c.idle_wait.replace(Some(rx));
    let mut q=row(&c,4);q[10]=0;
    let answer=normal(c.idle_until(Instant::now()));
    delivery(&c,2,0,0);
    check(file,&c,q,answer);
    drop(tx);
    let q=row(&c,5);
    let answer=boolean(c.finish_idle_wait(later()));
    delivery(&c,3,0,56);
    check(file,&c,q,answer);
    // The worker returned from its driver call but still holds the loader.
    // Allow the result out only after the first host deadline.
    let c=context(0,31,2,true,false,false);
    let(reached,notification)=mpsc::channel();
    let(release,gate)=mpsc::channel();
    c.boundary(|b|b.idle_return=Some((reached,gate)));
    let mut q=row(&c,4);q[12]=1;
    let answer=normal(c.idle_until(later()));
    notification.recv_timeout(Duration::from_secs(30)).unwrap();
    delivery(&c,2,0,0);
    check(file,&c,q,answer);
    let q=row(&c,5);
    release.send(()).unwrap();
    let answer=boolean(c.finish_idle_wait(later()));
    delivery(&c,0,0,56);
    check(file,&c,q,answer);
}
