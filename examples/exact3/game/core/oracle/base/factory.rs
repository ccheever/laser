#![allow(dead_code, unused_imports)]
include!("factory_tally.rs");
include!("factory_double.rs");
mod counters {
    include!("factory_counter.rs");
    pub fn exercise() {
        super::exercise(1,&mut Counter("a",1));
        super::exercise(2,&mut Counter("b",2));
    }
}
mod boundary {
    include!("factory_stateless.rs");
    pub fn exercise() {
        super::exercise(3,&mut Dropper);
        super::exercise(4,&mut Probe::default());
    }
}

fn word(cap:&dyn Capability)->u64 {
    let saved=cap.checkpoint();
    if let Some(value)=saved.downcast_ref::<u64>() { *value }
    else { assert!(saved.is::<()>()); 0 }
}

fn exercise(body:u32,cap:&mut dyn Capability){
    use data::{Reader,Writer};
    let name=cap.name().as_bytes();
    let mut buffer=[0;16];
    buffer[..name.len()].copy_from_slice(name);
    eprintln!("{body}\n{}",name.len());
    for w in buffer {eprintln!("{w}");}
    let mut writer=Writer::new();
    cap.save(&mut writer);
    let n=writer.as_bytes().len();
    println!("{n}\n{}",word(cap));
    for v in [u64::MAX,0,9,0x9900_8000_7700_6600] {
        eprintln!("{v}");
        let before=cap.checkpoint();
        let data=v.to_le_bytes();
        cap.load(&mut Reader::new(&data[..n])).unwrap();
        println!("{}",word(cap));
        let copy=cap.checkpoint();
        cap.restore(&*before);
        println!("{}",word(cap));
        cap.restore(&*copy);
        println!("{}",word(cap));
    }
}

fn main(){
    counters::exercise();
    boundary::exercise();
    exercise(5,&mut Double::default());
    exercise(6,&mut brittle::Tally::default());
}
