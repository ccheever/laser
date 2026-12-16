#![allow(dead_code,unused_imports)]
mod storage {include!("abi/store.rs");}
use storage::host::Session;
fn main(){
    let mut store=Session::new(1).unwrap();
    store.create(0).unwrap();
    let t=store.fork(0,0).unwrap();
    assert_eq!(t,1<<32);
    for key in [b"z",b"a"]{
        assert_eq!(store.change(0,t,0,key,12).unwrap(),0);
    }
    assert_eq!(store.change(0,t,3,b"x",7).unwrap(),0);
    assert_eq!(store.position(0,t,b"a").unwrap(),12);
    assert_eq!(store.position(0,t,b"x").unwrap(),0);
    assert_eq!(store.position(0,t,b"\xff").unwrap(),0);
    assert_eq!(store.count(0,t,0).unwrap(),2);
    assert_eq!(store.next_cell(0,t,0).unwrap(),1);
    assert_eq!(store.next_cell(0,t,1).unwrap(),4);
    let mut dst=[0;1];
    assert_eq!(store.reader(0,t,0,1,&mut dst).unwrap(),2);
    assert_eq!(dst,*b"z");
    let u=store.fork(0,t).unwrap();
    assert_eq!(store.change(0,u,0,b"z",0).unwrap(),0);
    assert_eq!(store.position(0,u,b"z").unwrap(),0);
    assert_eq!(store.position(0,t,b"z").unwrap(),12);
    assert!(store.retire(0,u).unwrap());
    assert_eq!(store.fork(0,u).unwrap(),0);
    assert!(!store.retire(0,u).unwrap());
    for stale in [u,t+100]{
        assert_eq!(store.position(0,stale,b"a").unwrap(),0);
        assert_eq!(store.count(0,stale,3).unwrap(),0);
        assert_eq!(store.next_cell(0,stale,0).unwrap(),0);
        assert_eq!(store.change(0,stale,0,b"k",1).unwrap(),1);
        assert_eq!(store.reader(0,stale,0,0,&mut dst).unwrap(),0);
    }
    assert!(store.retire(0,t).unwrap());
    store.destroy(0).unwrap();
}
