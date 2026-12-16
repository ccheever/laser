#![allow(dead_code,unused_imports)]
mod api {include!("abi/payload.rs");}
use api::host::Session;
fn main() {
    let mut store=Session::new(1).unwrap();
    store.create(0).unwrap();
    for field in 0..5 {assert_eq!(store.measure(0,field).unwrap(),0);}
    assert!(!store.attach(0,&[3]).unwrap());
    assert!(!store.reprice(0,0,1).unwrap());
    assert!(!store.receive(0,0,0,false,&[1,0]).unwrap());
    assert!(store.receive(0,7,9,true,&[2,4294967295,4294967296,4294967299,u64::MAX]).unwrap());
    assert!(!store.receive(0,0,0,false,&[]).unwrap());
    for (i,n) in [7,9,1,5,0].into_iter().enumerate() {
        assert_eq!(store.measure(0,u32::try_from(i).unwrap()).unwrap(),n);
    }
    for (i,want) in [2,4294967295,4294967296,4294967299,u64::MAX,0].into_iter().enumerate(){
        assert_eq!(store.cell(0,i.try_into().unwrap()).unwrap(),want);
    }
    assert!(store.attach(0,&[4294967299,5]).unwrap());
    assert_eq!(store.measure(0,4).unwrap(),2);
    assert_eq!(store.slot(0,0).unwrap(),4294967299);
    assert_eq!(store.slot(0,1).unwrap(),5);
    assert_eq!(store.slot(0,2).unwrap(),0);
    assert!(store.reprice(0,9,14).unwrap());
    assert_eq!(store.measure(0,1).unwrap(),14);
    store.destroy(0).unwrap();
}
