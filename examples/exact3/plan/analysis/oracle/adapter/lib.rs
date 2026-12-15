use exact_plan::{Plan,Value,NodesId,TypesId,ResourcesRow};
include!("integratedabi/integrated.rs");

type Kernel=fn(u32,&[u8],&mut[u8],&mut[u32])->Result<u32,LaserError>;
fn call(f:Kernel,op:u32,s:&[u8])->Vec<u8>{
    let mut cap=128usize;
    loop{
        let mut d=vec![0;cap];let mut w=vec![0;cap];
        let n=f(op,s,&mut d,&mut w).expect("discard trapped analysis");
        if n!=u32::MAX{
            assert!(n as usize<=cap);
            d.truncate(n as usize);return d
        }
        cap=cap.checked_mul(2).filter(|n|*n<u32::MAX as usize).expect("analysis exceeds portable capacity");
    }
}
fn value(s:&[u8])->Option<Value>{
    if s.is_empty(){None}else{Some(Value::from_bytes(s).unwrap())}
}
fn keyword(s:&[u8],words:&[&'static str])->&'static str{
    let v=value(s).unwrap();
    words.iter().copied().find(|x|Some(*x)==v.as_str()).unwrap()
}
fn word(b:&[u8])->usize{u32::from_le_bytes(b[..4].try_into().unwrap())as usize}
fn bits(b:&[u8])->u64{u64::from_le_bytes(b[..8].try_into().unwrap())}
fn get<'a>(b:&mut &'a [u8])->&'a [u8]{
    let n=word(b);let v=&b[4..4+n];*b=&b[n+4..];v
}
fn string(b:&mut &[u8])->String{std::str::from_utf8(get(b)).unwrap().into()}
fn put(b:&mut Vec<u8>,s:&str){b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());b.extend(s.as_bytes())}
mod wire;
pub mod page;
pub mod delivery;
pub mod viewport;
pub mod viewport_reads;
pub mod device;
pub mod surface_record;
pub mod canvas_performance;
pub mod row_deps;
pub mod tools{
    include!("tool_wire.rs");
    pub fn check(json:&Json,t:&Shape,path:&str)->Result<(),String>{
        let b=super::call(super::pa_check,0,&pack(json,t,path));
        if b.is_empty(){Ok(())}else{Err(String::from_utf8(b).unwrap())}
    }
    pub fn sends(p:&exact_plan::Plan,i:usize)->bool{
        super::call(super::pa_scans,1,&super::wire::pack(p,i.try_into().unwrap()))[0]!=0
    }
    include!("test_tools.rs");
}
pub mod rows{
    pub fn repeated(p:&exact_plan::Plan,i:exact_plan::NodesId)->bool{
        super::call(super::pa_scans,2,&super::wire::pack(p,i.0))[0]!=0
    }
}
pub mod orientation{
    include!("orientation_rom.rs");
    pub fn types(word:&str)->Option<u8>{
        std::num::NonZeroU8::new(super::call(super::pa_values,6,word.as_bytes())[0]).map(|v|v.get())
    }
}
pub mod midi{include!("midi_rom.rs");}
pub mod transport{include!("transport_rom.rs");}
include!("timer_rom.rs");
pub fn press_writes_router(p:&Plan)->bool{call(pa_scans,0,&wire::pack(p,!0))[0]!=0}
pub fn press_writes_router_at(p:&Plan,i:NodesId)->Option<bool>{
    [Some(false),Some(true),None][call(pa_scans,0,&wire::pack(p,i.0))[0]as usize]
}
pub fn type_zero(p:&Plan,t:TypesId)->Option<Value>{value(&call(pa_values,1,&wire::pack(p,t.0)))}
pub fn resource_placeholder(p:&Plan,r:&ResourcesRow,v:&[Option<Value>],flag:bool)->Option<Value>{
    value(&call(pa_values,2,&wire::placeholder(p,r,v,flag)))
}
