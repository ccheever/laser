// The context's prepare and Drop bodies are taken from the reference.
// Only driver calls and handle containers are supplied here.
use ash::vk::{self,Handle};
use std::{cell::RefCell,rc::Rc,io::Write};
type Result<T>=std::result::Result<T,vk::Result>;
type Fields=Vec<(usize,u64)>;
struct Event(u32,Fields,u32,i32,u64);
#[derive(Default)]
struct Recorder{fail:u32,inject:bool,events:Vec<Event>,fences:u32}
thread_local!{static REC:RefCell<Recorder>=RefCell::default();}
fn emit(op:u32,args:Fields){REC.with_borrow_mut(|r|r.events.push(Event(op,args,0,0,0)))}
fn make(op:u32,args:Fields)->Result<u64>{
    REC.with_borrow_mut(|r|{
        let bad=op==r.fail;
        let v=if bad{0}else{(u64::from(op)<<32)+7};
        r.events.push(Event(op,args,bad as u32,if bad{-2}else{0},v));
        if bad{Err(vk::Result::ERROR_OUT_OF_DEVICE_MEMORY)}else{Ok(v)}
    })
}
mod model{
    use super::*;
    pub fn refused_saved_cache()->Option<vk::Result>{
        REC.with_borrow_mut(|r|{
            let v=r.inject;
            r.events.push(Event(11,vec![],v as u32,if v{-3}else{0},0));
            v.then_some(vk::Result::ERROR_INITIALIZATION_FAILED)
        })
    }
}
trait Mode{const PACED:bool;}
struct Plain;
struct Paced;
impl Mode for Plain{const PACED:bool=false;}
impl Mode for Paced{const PACED:bool=true;}
#[derive(PartialEq)]
enum Path{Legacy,Core}
struct Profile{completion:Path}
struct SharedPool(vk::CommandPool);
impl SharedPool{fn new(h:vk::CommandPool)->Self{Self(h)} fn handle(&self)->vk::CommandPool{self.0}}
struct Memory;
impl Drop for Memory{fn drop(&mut self){emit(28,vec![(14,51)])}}
struct Boundary{destroyed_device:bool}
struct Trace{boundary:Option<Boundary>}
struct Raw;
impl Raw{
    unsafe fn create_command_pool(&self,i:&vk::CommandPoolCreateInfo<'_>,_:Option<()>)->Result<vk::CommandPool>{
        make(12,vec![(19,i.flags.as_raw() as u64)]).map(vk::CommandPool::from_raw)
    }
    unsafe fn create_pipeline_cache(&self,i:&vk::PipelineCacheCreateInfo<'_>,_:Option<()>)->Result<vk::PipelineCache>{
        if i.initial_data_size!=0{
            // SAFETY: A live input byte slice is borrowed from the stock request.
            assert_eq!(unsafe{std::slice::from_raw_parts(i.p_initial_data.cast::<u8>(),i.initial_data_size)},b"abc\0xyz");
            make(13,vec![(3,i.initial_data_size as u64)]).map(vk::PipelineCache::from_raw)
        }else{make(14,vec![]).map(vk::PipelineCache::from_raw)}
    }
    unsafe fn create_semaphore(&self,i:&vk::SemaphoreCreateInfo<'_>,_:Option<()>)->Result<vk::Semaphore>{
        // SAFETY: prepare supplies a live timeline creation record.
        let ty=unsafe{&*i.p_next.cast::<vk::SemaphoreTypeCreateInfo<'_>>()};
        assert_eq!(ty.semaphore_type,vk::SemaphoreType::TIMELINE);
        make(15,vec![]).map(vk::Semaphore::from_raw)
    }
    unsafe fn create_fence(&self,_:&vk::FenceCreateInfo<'_>,_:Option<()>)->Result<vk::Fence>{
        let id=REC.with_borrow_mut(|r|{r.fences+=1;15+r.fences});
        make(id,vec![]).map(vk::Fence::from_raw)
    }
    unsafe fn destroy_semaphore(&self,v:vk::Semaphore,_:Option<()>){emit(22,vec![(10,v.as_raw())]);REC.with_borrow_mut(|r|r.fences=0)}
    unsafe fn destroy_fence(&self,v:vk::Fence,_:Option<()>){
        let i=REC.with_borrow_mut(|r|{r.fences+=1;r.fences-1});
        emit(23+i,vec![(11+i as usize,v.as_raw())]);
    }
    unsafe fn destroy_pipeline_cache(&self,v:vk::PipelineCache,_:Option<()>){emit(26,vec![(9,v.as_raw())])}
    unsafe fn destroy_command_pool(&self,v:vk::CommandPool,_:Option<()>){emit(27,vec![(8,v.as_raw())])}
    unsafe fn destroy_device(&self,_:Option<()>){emit(29,vec![(5,82)])}
}
struct Context{
    raw:Raw,profile:Profile,idle_wait:RefCell<Option<()>>,memory:RefCell<Option<Memory>>,instance:Rc<()>,
    trace:Rc<RefCell<Trace>>,commands:RefCell<SharedPool>,cache:vk::PipelineCache,semaphore:vk::Semaphore,fences:[vk::Fence;3]
}
impl Context{
    fn command_pool_info(&self,flags:vk::CommandPoolCreateFlags)->vk::CommandPoolCreateInfo<'static>{
        vk::CommandPoolCreateInfo::default().flags(flags)
    }
}
macro_rules! native{($c:expr,$op:ident)=>{}}
include!("gv_life.inc");
fn run(f:&mut std::fs::File,q:&mut [u64],events:Vec<Event>){
    writeln!(f,"start {}",q.iter().map(u64::to_string).collect::<Vec<_>>().join(",")).unwrap();
    let(mut status,mut code,mut value)=(0,0,0);
    for Event(op,args,bad,e,v) in events{
        q[17]=value;
        let next=runtime_bridge::gv_lifetime_next(q,status,code).unwrap();
        assert_eq!(next,op,"request mismatch {q:?}");
        assert_eq!(q[0],op as u64);
        for &(k,expected) in &args{assert_eq!(q[k],expected,"word {k} at {op}")}
        writeln!(f,"step {status}|{code}|{op}|{}|{value}.",args.iter().map(|(i,v)|format!("{i}={v}")).collect::<Vec<_>>().join(",")).unwrap();
        (status,code,value)=(bad,e,v);
    }
}
fn take()->Vec<Event>{REC.with_borrow_mut(|r|std::mem::take(&mut r.events))}
#[test]
fn scripted_lifetime(){
    let mut file=std::fs::File::create(std::env::var_os("GV_FLOW").unwrap()).unwrap();
    for paced in [false,true]{for timeline in [false,true]{for saved in [false,true]{for inject in [false,true]{for fail in [0,12,13,14,15,16,17,18]{
        let pending=fail==0&&inject&&!saved;
        let memory=fail==0;
        let boundary=fail%2==0;
        let trace=Rc::new(RefCell::new(Trace{boundary:boundary.then_some(Boundary{destroyed_device:false})}));
        let instance=Rc::new(());
        let mut c=Context{raw:Raw,profile:Profile{completion:if timeline{Path::Core}else{Path::Legacy}},
            idle_wait:RefCell::new(pending.then_some(())),memory:RefCell::new(memory.then(||Memory)),instance:instance.clone(),trace:trace.clone(),
            commands:RefCell::new(SharedPool::new(vk::CommandPool::null())),cache:vk::PipelineCache::null(),semaphore:vk::Semaphore::null(),fences:[vk::Fence::null();3]};
        REC.set(Recorder{fail,inject,..Default::default()});
        let bytes:&[u8]=if saved{b"abc\0xyz"}else{b""};
        let mut q=vec![0,paced as u64,timeline as u64,bytes.len() as u64,81,82,pending as u64,boundary as u64,0,0,0,0,0,0,if memory{51}else{0},0,0,0,0,0];
        let r=if paced{c.prepare::<Paced>(bytes)}else{c.prepare::<Plain>(bytes)};
        let mut fields=vec![(8,c.commands.borrow().handle().as_raw()),(9,c.cache.as_raw()),(10,c.semaphore.as_raw())];
        for (i,h) in c.fences.iter().enumerate(){fields.push((11+i,h.as_raw()))}
        let terminal=match r{
            Ok(refused)=>{fields.extend([(15,refused.is_some() as u64),(16,refused.map_or(0,|e|e.as_raw() as u32 as u64))]);90},
            Err(e)=>{fields.push((18,e.as_raw() as u32 as u64));91}
        };
        emit(terminal,fields);
        run(&mut file,&mut q,take());
        q[0]=1;
        drop(c);
        let mut events=take();
        if Rc::strong_count(&instance)>1{
            assert!(events.is_empty());
            events.push(Event(20,vec![(4,81),(14,51)],0,0,0));
            events.push(Event(92,vec![],0,0,0));
        }else{
            if trace.borrow().boundary.as_ref().is_some_and(|b|b.destroyed_device){events.insert(0,Event(21,vec![],0,0,0))}
            events.push(Event(93,vec![],0,0,0));
        }
        run(&mut file,&mut q,events);
    }}}}}
}
