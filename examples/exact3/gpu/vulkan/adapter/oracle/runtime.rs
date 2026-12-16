// Compile the pinned provider and reopen bodies with scripted external calls.
// No command reaches a Vulkan driver. The opaque ids are deliberately wider
// than 32 bits and include two physical ids with the same low word.
use ash::{vk,Entry};
use ash::vk::Handle;
use exact_gpu_device::Capabilities;
use std::{cell::RefCell,rc::Rc,io::Write};
const INSTANCE:u64=0x100000001;
const PHYSICAL:u64=0x200000001;
const ADAPTER:u64=0x300000002;
const CONTEXT:u64=0x400000003;
const DEVICE:u64=0x500000004;
const BINDING:u64=0x600000005;
const TRACE:u64=0x700000006;
const REQUEST:u64=0x800000007;
const WHY:&str="拒否\0λ\nprovider";
type Fields=Vec<(usize,u64)>;
struct Event{op:u32,args:Fields,bad:u32,code:i32,value:u64,devices:Vec<u64>,text:String}
#[derive(Default)]
struct World{fail:u32,events:Vec<Event>,devices:Vec<u64>,fences:bool,version:u32,injected:bool}
thread_local!{static W:RefCell<World>=RefCell::default();}
fn record(op:u32,args:Fields,value:u64)->Result<u64,String>{
    W.with_borrow_mut(|w|{
        let bad=w.fail==op;
        let text=if bad{WHY}else{""}.to_string();
        let devices=if op==3{w.devices.clone()}else{vec![]};
        w.events.push(Event{op,args,bad:bad as u32,code:0,value,devices,text:text.clone()});
        if bad{Err(text)}else{Ok(value)}
    })
}
fn event(op:u32,args:Fields){record(op,args,0).unwrap();}
fn request(c:Capabilities)->u64 {assert_eq!(c,Capabilities::default()); REQUEST}
struct Host;
struct Instance{raw:sim::Instance}
struct Adapter{profile:Profile}
struct Profile;
struct Context{instance:Rc<Instance>,trace:Rc<RefCell<trace::Trace>>}
struct VulkanDevice;
struct VulkanBinding;
trait Mode{}
mod presentation_mode{pub struct Plain;impl crate::Mode for Plain{}}
mod sim{pub use ::ash::{vk,Entry};pub struct Instance(pub u64);}
mod provider;
use provider::VulkanProvider;
#[path="../src/ffi/reopen.rs"] mod reopen;
#[derive(Clone,Copy,Debug,PartialEq)]
enum Point{Reopen}
mod trace{
    use super::*;
    pub struct Boundary{pub destroyed_device:bool,pub reopened_after_destroy:Option<bool>}
    impl Boundary{
        pub fn returned(&mut self,p:Point,v:vk::Result){
            assert_eq!(p,Point::Reopen);
            assert!(W.with_borrow(|w|w.injected));
            event(34,vec![(14,v.as_raw() as u32 as u64)]);
        }
    }
    pub struct Trace{pub boundary:Option<Boundary>,pub error:Option<vk::Result>}
    impl Trace{
        pub fn fire(&mut self,p:Point)->Option<vk::Result>{
            assert_eq!(p,Point::Reopen);
            if let Some(b)=&self.boundary{event(32,vec![(11,b.reopened_after_destroy.unwrap() as u64)])}
            event(33,vec![(10,TRACE)]);
            W.with_borrow_mut(|w|{let e=w.events.last_mut().unwrap();e.bad=self.error.is_some() as u32;e.code=self.error.unwrap_or(vk::Result::SUCCESS).as_raw()});
            self.error
        }
    }
    pub fn injected(){event(37,vec![(10,TRACE)]);W.with_borrow_mut(|w|w.injected=true)}
}
impl Instance{
    fn open(v:bool,_:Option<()>,p:Option<&dyn VulkanProvider>)->Result<Self,String>{
        assert!(p.is_some());
        Ok(Self{raw:sim::Instance(record(1,vec![(2,v as u64)],INSTANCE)?)})
    }
    fn physical_devices(&self)->Result<Vec<vk::PhysicalDevice>,String>{
        record(3,vec![(3,self.raw.0)],0)?;
        Ok(W.with_borrow(|w|w.devices.iter().copied().map(vk::PhysicalDevice::from_raw).collect()))
    }
}
// SAFETY: Only the scripted physical selection and scalar accessors run.
// Both real object creation entry points are unreachable in this oracle.
unsafe impl VulkanProvider for Host{
    fn api_version(&self,c:u32)->Result<u32,String>{
        let v=W.with_borrow(|w|w.version);
        record(21,vec![(10,c as u64)],v as u64).map(|n|n as u32)
    }
    fn requires_fences(&self)->bool{
        let b=W.with_borrow(|w|w.fences);
        record(4,vec![],b as u64).unwrap();b
    }
    unsafe fn physical_device(&self,i:&sim::Instance)->Result<vk::PhysicalDevice,String>{
        record(2,vec![(3,i.0)],PHYSICAL).map(vk::PhysicalDevice::from_raw)
    }
    unsafe fn create_instance(&self,_:&Entry,_:&vk::InstanceCreateInfo<'_>)->Result<vk::Instance,String>{unreachable!()}
    unsafe fn create_device(&self,_:&Entry,_:vk::PhysicalDevice,_:&vk::DeviceCreateInfo<'_>)->Result<vk::Device,String>{unreachable!()}
}
impl Adapter{
    fn probe<M:Mode>(i:&Instance,p:vk::PhysicalDevice,t:bool)->Result<Self,String>{
        record(5,vec![(3,i.raw.0),(4,p.as_raw()),(5,t as u64)],ADAPTER)?;
        Ok(Self{profile:Profile})
    }
}
impl Profile{fn grant(&self,r:Capabilities)->Result<(),String>{record(6,vec![(6,ADAPTER),(1,request(r))],0).map(drop)}}
impl Context{
    fn on_adapter<M:Mode>(i:Rc<Instance>,_:Adapter,r:Capabilities,empty:&[u8],p:Option<&dyn VulkanProvider>)->Result<(u64,()),String>{
        assert!(empty.is_empty()&&p.is_some());
        record(7,vec![(3,i.raw.0),(6,ADAPTER),(1,request(r))],CONTEXT).map(|c|(c,()))
    }
    fn on_instance<M:Mode>(i:Rc<Instance>,t:bool,r:Capabilities)->Result<Rc<Self>,String>{
        record(35,vec![(3,i.raw.0),(5,t as u64),(1,request(r))],CONTEXT)?;
        Ok(Rc::new(Self{instance:i,trace:Rc::new(RefCell::new(trace::Trace{boundary:None,error:None}))}))
    }
}
impl VulkanDevice{
    fn from_context(c:u64,r:Capabilities,v:bool,t:bool)->Result<Self,String>{
        record(8,vec![(7,c),(1,request(r)),(2,v as u64),(5,t as u64)],DEVICE)?;
        Ok(Self)
    }
    fn binding(&self)->Result<VulkanBinding,String>{
        record(9,vec![(8,DEVICE)],BINDING)?;
        Ok(VulkanBinding)
    }
}
fn hex(s:&[u8])->String{s.iter().map(|b|format!("{b:02x}")).collect()}
fn pairs(p:&Fields)->String{p.iter().map(|(i,v)|format!("{i}={v}")).collect::<Vec<_>>().join(",")}
fn run(file:&mut std::fs::File,init:Fields,answer:Result<(u32,Fields),String>){
    let (op,args,msg)=match answer{Ok((op,args))=>(op,args,String::new()),Err(text)=>(11,vec![],text)};
    event(op,args);
    let mut q=[0u64;15];
    for &(i,v) in &init{q[i]=v}
    writeln!(file,"start {}",pairs(&init)).unwrap();
    let mut dst=[0u8;128];
    let (mut bad,mut code,mut value,mut devices,mut detail)=(0,0,0,Vec::new(),String::new());
    for e in W.with_borrow_mut(|w|std::mem::take(&mut w.events)){
        let got=runtime_bridge::gv_runtime(&mut q,bad,code,value,&devices,detail.as_bytes(),&mut dst).unwrap();
        assert_eq!(got,e.op,"request mismatch");
        assert_eq!(q[0],e.op as u64,"stored request");
        for &(i,v) in &e.args{assert_eq!(q[i],v,"argument {i} at request {}",e.op)}
        writeln!(file,"step {}|{}|{}|{}|{}|{}|{}",bad,code,value,devices.iter().map(u64::to_string).collect::<Vec<_>>().join(","),hex(detail.as_bytes()),e.op,pairs(&e.args)).unwrap();
        (bad,code,value,devices,detail)=(e.bad,e.code,e.value,e.devices,e.text);
    }
    assert_eq!(&dst[..q[12] as usize],msg.as_bytes(),"terminal reason");
    writeln!(file,"end {}.",hex(msg.as_bytes())).unwrap();
}
#[test]
fn scripted_open(){
    let mut file=std::fs::File::create(std::env::var_os("GV_FLOW").unwrap()).unwrap();
    let r=Capabilities::default();
    for v in [false,true]{for fences in [false,true]{for fail in [0,1,2,3,5,6,7,8,9]{
        for devices in [vec![],vec![1],vec![PHYSICAL],vec![1,PHYSICAL,u64::MAX]]{
            W.set(World{devices,fences,fail,..Default::default()});
            let ans=VulkanDevice::with_provider(r,v,&Host).map(|_|(10,vec![(8,DEVICE),(9,BINDING)]));
            run(&mut file,vec![(0,0),(1,REQUEST),(2,v as u64)],ans);
        }
    }}}
    for fail in [0,21]{for ceiling in [0,4198400,4202496,u32::MAX]{for version in [0,4198399,4198400,4198401,4202496,4202497,u32::MAX]{
        W.set(World{version,fail,..Default::default()});
        let ans=provider::checked_version(&Host,ceiling).map(|v|(22,vec![(11,v as u64)]));
        run(&mut file,vec![(0,20),(10,ceiling as u64)],ans);
    }}}
    for t in [false,true]{for boundary in [None,Some(false),Some(true)]{for err in [None,Some(-4),Some(2),Some(0),Some(i32::MIN),Some(i32::MAX)]{for fail in [0,35]{
        W.set(World{fail,..Default::default()});
        let trace=Rc::new(RefCell::new(trace::Trace{boundary:boundary.map(|d|trace::Boundary{destroyed_device:d,reopened_after_destroy:None}),error:err.map(vk::Result::from_raw)}));
        let instance=Rc::new(Instance{raw:sim::Instance(INSTANCE)});
        let c=Context{instance:instance.clone(),trace:trace.clone()};
        let held=c.reopen_instance();drop(c);
        assert_eq!((Rc::strong_count(&instance),Rc::strong_count(&trace)),(2,2));
        event(31,vec![(3,INSTANCE),(10,TRACE),(7,0)]);
        let ans=held.open::<presentation_mode::Plain>(t,r).map(|_|(36,vec![(7,CONTEXT)]));
        assert_eq!(W.with_borrow(|w|w.injected),err.is_some());
        drop(held);
        assert_eq!((Rc::strong_count(&instance),Rc::strong_count(&trace)),(1,1));
        run(&mut file,vec![(0,30),(1,REQUEST),(3,INSTANCE),(5,t as u64),(7,CONTEXT),(10,TRACE),(11,boundary.unwrap_or(false) as u64),(13,boundary.is_some() as u64)],ans);
    }}}}
}
