#![allow(dead_code)]
use exact_game_core::{Data,data};
use data::{migrate,Migration,DecodeError,Reader,Writer,Shape};
include!("stepbind_def.rs");
use std::panic::{catch_unwind,AssertUnwindSafe};

fn emit(xs: &[u64]) { for word in xs { println!("{word}"); } }
fn exercise(m:&Migration, body:u64, value:u64, size:usize) {
    eprintln!("{body}\n{value}\n{size}");
    let bytes = value.to_le_bytes();
    let mut r=Reader::new(&bytes[..size]);
    let mut w=Writer::new();
    let (code,at) = match catch_unwind(AssertUnwindSafe(|| m.rewrite(&mut r,&mut w))) {
        Ok(Ok(true)) => (1,0),
        Ok(Ok(false)) => (2,0),
        Ok(Err(DecodeError::End{at})) => (3,at as u64),
        Ok(Err(DecodeError::Invalid{at,..})) => (4,at as u64),
        Ok(Err(e)) => panic!("unexpected {e:?}"),
        Err(panic) => {
            assert_eq!(body,7);
            assert!(panic.downcast_ref::<&str>().is_some_and(|s|s.contains("overflow")));
            (5,0)
        }
    };
    let mut result=[0u8;8];
    let len=w.as_bytes().len();
    result[..len].copy_from_slice(w.as_bytes());
    emit(&[m.source(),m.destination().unwrap(),code,(size-r.rest().len()) as u64,at,len as u64,u64::from_le_bytes(result)]);
}
fn default_value(s:Shape,variant:u32,tag:u32){
    let id=data::record_id(&s);
    let fields=match s {
        Shape::Record(record)=>record.fields,
        Shape::Enum(e)=>e.variants.into_iter().find(|v|v.tag==variant).unwrap().fields,
        _=>unreachable!(),
    };
    let field=fields.iter().find(|f| f.tag==tag).unwrap();
    let mut w=Writer::new();
    field.default.unwrap()(&mut w);
    let value=u32::from_le_bytes(w.as_bytes().try_into().unwrap());
    eprintln!("{id}\n{variant}\n{tag}");
    emit(&[id,variant.into(),tag.into(),w.as_bytes().len() as u64,value.into()]);
}
fn main(){
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for (i,m) in operations().iter().enumerate(){
        for (n,size) in [(0,0),(1,1),(3,2),(0x0201,2),(0x0100,3),(0xffff_ffff,4),
            (0x1_0000_0000,8),(120,8),(0,8),(u64::MAX,8),(i64::MAX as u64,8),
            (0x0101,8),(9_223_372_036_854_775,8),(9_223_372_036_854_776,8),
            ((-9_223_372_036_854_775i64) as u64,8),((-9_223_372_036_854_776i64) as u64,8)] {
            exercise(m,3+i as u64,n,size);
        }
    }
    std::panic::set_hook(hook);
    default_value(Plant::shape(),u32::MAX,4);
    default_value(Action::shape(),1,2);
    default_value(Inner::shape(),u32::MAX,2);
}
