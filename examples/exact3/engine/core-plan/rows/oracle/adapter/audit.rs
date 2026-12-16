#![allow(dead_code,unused_imports)]
mod storage {include!("abi/store.rs");}
use storage::host::Session;
fn main(){
    let mut store=Session::new(1).unwrap();
    store.create(0).unwrap();
    assert!(store.idle(0).unwrap());
    let t=store.fork(0,0).unwrap();
    assert_eq!(t,1<<32);
    let mut out=[0];
    for key in [b"z",b"a"]{
        assert_eq!(store.change(0,t,0,key,12,true).unwrap(),0);
    }
    assert_eq!(store.change(0,t,3,b"x",7,true).unwrap(),0);
    assert!(store.position(0,t,b"a",&mut out).unwrap()); assert_eq!(out[0],12);
    assert!(!store.position(0,t,b"x",&mut out).unwrap());
    assert_eq!(out,[12]);
    assert!(!store.idle(0).unwrap());
    assert!(!store.position(0,t,b"\xff",&mut out).unwrap());
    assert_eq!(store.count(0,t,0).unwrap(),2);
    assert!(store.next_cell(0,t,0,&mut out).unwrap()); assert_eq!(out[0],0);
    assert!(store.next_cell(0,t,1,&mut out).unwrap()); assert_eq!(out[0],3);
    assert!(!store.next_cell(0,t,4,&mut out).unwrap());
    assert_eq!(out,[3]);
    let mut dst=[0;1];
    assert_eq!(store.reader(0,t,0,1,&mut dst).unwrap(),2);
    assert_eq!(dst,*b"z");
    assert!(!store.position(0,t,b"a",&mut []).unwrap());
    assert!(!store.next_cell(0,t,0,&mut []).unwrap());
    assert_eq!(store.change(0,t,0,b"\xff",0,true).unwrap(),1);
    for value in [0,u32::MAX.into(),1<<32,(1<<32)+3,u64::MAX] {
        assert_eq!(store.change(0,t,0,b"a",value,true).unwrap(),0);
        assert!(store.position(0,t,b"a",&mut out).unwrap());
        assert_eq!(out[0],value);
        assert_eq!(store.change(0,t,value,b"m",1,true).unwrap(),0);
        assert!(store.next_cell(0,t,value,&mut out).unwrap());
        assert_eq!(out[0],value);
        assert!(store.reader(0,t,value,0,&mut dst).unwrap()>0);
    }
    let u=store.fork(0,t).unwrap();
    assert_eq!(store.change(0,u,0,b"z",0,false).unwrap(),0);
    assert!(!store.position(0,u,b"z",&mut out).unwrap());
    assert!(store.position(0,t,b"z",&mut out).unwrap()); assert_eq!(out[0],12);
    assert!(store.retire(0,u).unwrap());
    assert_eq!(store.fork(0,u).unwrap(),0);
    assert!(!store.retire(0,u).unwrap());
    for stale in [u,t+100]{
        assert!(!store.position(0,stale,b"a",&mut out).unwrap());
        assert_eq!(store.count(0,stale,3).unwrap(),0);
        assert!(!store.next_cell(0,stale,0,&mut out).unwrap());
        assert_eq!(store.change(0,stale,0,b"k",1,true).unwrap(),1);
        assert_eq!(store.reader(0,stale,0,0,&mut dst).unwrap(),0);
    }
    assert!(store.retire(0,t).unwrap());
    assert!(store.idle(0).unwrap());
    store.destroy(0).unwrap();
}
