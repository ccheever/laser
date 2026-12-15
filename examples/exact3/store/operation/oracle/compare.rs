include!(concat!(env!("S"), "/abi/op.rs"));
use exact_operation::form::{Form, Kind, Refusal, Type};
use std::sync::atomic::{AtomicUsize, Ordering};
pub static FORMS: AtomicUsize=AtomicUsize::new(0);
fn ty(t:Type)->u64{match t{Type::Text=>1,Type::Int=>2,Type::Bool=>3}}
fn error(r: Refusal)->u64{
    use Kind::*;
    let kind=match r.kind{
        Magic=>1,Digest=>2,Header=>3,Encoding=>4,TrailingBytes=>5,
        Limit{what,found,bound}=>6|((what as u64+1)<<16)|((bound as u64)<<20)|((found as u64)<<32),
        Param=>7,Code=>8,UnboundSlot=>9,Collection=>10,Arity=>11,EmptySet=>12,FieldOrder=>13,SlotOrder=>14,ReadAfterSet=>15,StackUnderflow=>16,StackNotEmpty=>17,Operand{expected,found}=>18|(ty(expected)<<20)|(ty(found)<<32),
    };
    kind|(r.at.map_or(0,|x| x as u64+1)<<8)
}

fn literal(data:&[u8])->String{
    data.iter().map(|x| format!("\\x{x:02x}")).collect()
}
pub fn record(line:impl FnOnce()->String, limit:usize){
    use std::io::Write;
    thread_local!{static COUNT:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
    if COUNT.get()>=limit{return}
    COUNT.set(COUNT.get()+1);
    let old=crate::ALLOCATIONS.replace(None);
    let t=std::thread::current();
    let name=t.name().unwrap().replace("::","_");
    let path=format!("{}/cases/{}",env!("S"),name);
    writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),"{}",line()).unwrap();
    crate::ALLOCATIONS.set(old);
}
pub fn decode(data:&[u8])->Result<Form<'_>,Refusal>{
    let f=Form::decode(data);
    let expected=f.as_ref().err().map_or(0,|r|error(*r));
    let got=ffi::op_finish(data).unwrap();
    assert_eq!(got,expected,"{data:?} {f:?}");
    let mut dst=[0xa5;24900];
    assert_eq!(ffi::op_rebuild(data,&mut dst).unwrap(),expected);
    if expected==0{assert_eq!(data,&dst[..data.len()]);}
    FORMS.fetch_add(1,Ordering::Relaxed);
    record(||format!("if not op_check_form(data: b\"{}\", want: {expected}): return false",literal(data)),64);
    f
}
