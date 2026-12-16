use std::cell::{Cell,RefCell};
use std::rc::Rc;
type Value=Option<Rc<u64>>;
#[derive(Clone,Copy)]
struct Revision(u64);
struct Resources {slots: Vec<Slot>}
include!("capture_def.rs");

fn emit(values:&[u64]) {for word in values {println!("{word}");}}
fn show(resources:&Resources,capture:&ResourceCapture){
    for (i,s) in resources.slots.iter().enumerate(){
        let value=s.value.borrow();
        let same=match (value.as_ref(),capture.values[i].as_ref()) {
            (Some(a),Some(b))=>Rc::ptr_eq(a,b),
            (None,None)=>true,
            _=>false,
        };
        emit(&[resources.is_present(i) as u64,value.as_ref().map_or(0,|x|**x),
               value.as_ref().map_or(0,|x|Rc::strong_count(x) as u64),s.mark.get(),
               resources.marked(i,Revision(20)) as u64,s.hash.get().is_some() as u64,
               s.hash.get().unwrap_or_default(),same as u64]);
    }
}
fn main(){
    let mut resources=Resources {slots:Vec::new()};
    let values=[
        (false,Some(12),Some(17),true,Some(12),Some(18)),
        (false,None,None,true,Some(27),Some(44)),
        (true,Some(32),Some(0),true,Some(39),Some(45)),
        (true,Some(40),Some(u64::MAX),true,None,None),
        (false,Some(51),Some(52),false,None,None),
        (true,None,None,false,None,None),
        (true,Some(60),None,true,Some(61),Some(62)),
        (true,Some(71),Some(72),false,None,None),
    ];
    for (i,(content,old,hash,replace,new,digest)) in values.iter().copied().enumerate(){
        for n in [content as u64,old.unwrap_or_default(),hash.is_some() as u64,hash.unwrap_or_default(),
                  replace as u64,new.unwrap_or_default(),digest.is_some() as u64,digest.unwrap_or_default()]{
            eprintln!("{n}");
        }
        resources.slots.push(Slot{
            value:RefCell::new(old.map(Rc::new)),mark:Cell::new(i as u64+1),
            hash:Cell::new(hash),content,
        });
    }
    let saved=resources.capture();
    for h in &saved.content_hashes {emit(&[h.is_some() as u64,h.unwrap_or_default()]);}
    show(&resources,&saved);
    for (i,(_,_,_,replace,new,digest)) in values.iter().copied().enumerate() {
        if replace {
            let s=&resources.slots[i];
            drop(s.replace(new.map(Rc::new),Revision(20),false));
            s.hash.set(digest);
        }
    }
    show(&resources,&saved);
    let held=resources.restore(&saved,Revision(21));
    emit(&[held.len() as u64]);
    for v in &held {emit(&[v.is_some() as u64,v.as_ref().map_or(0,|x|**x)]);}
    show(&resources,&saved);
    drop(held);
    emit(&[resources.restore(&saved,Revision(22)).len() as u64]);
    show(&resources,&saved);
    drop(saved);
    for s in &resources.slots {
        emit(&[s.value.borrow().as_ref().map_or(0,|x| Rc::strong_count(x) as u64)]);
    }
}
