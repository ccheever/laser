#![allow(dead_code,unused_imports)]
mod api {include!("abi/patch.rs");}
use api::host::Session;
fn main(){
    let mut store=Session::new(1).unwrap();
    store.create(0).unwrap();
    for field in 0..4 {assert_eq!(store.measure(0,field).unwrap(),0);}
    assert!(!store.view(0,&mut [],&mut [],&mut []).unwrap());
    assert!(!store.seal(0,3,&[1,2,1],&[],&[]).unwrap());
    assert_eq!(store.measure(0,1).unwrap(),0);
    assert!(!store.seal(0,2,&[],&[1,1],b"z").unwrap());
    assert_eq!(store.measure(0,2).unwrap(),0);
    let spans=[2,0,1,0,3,2];
    let ends=[2,0,1,3];
    assert!(store.seal(0,5,&spans,&ends,b"a\0b").unwrap());
    assert!(!store.seal(0,0,&[],&[],b"").unwrap());
    for (field,val) in [5,6,4,3].into_iter().enumerate(){assert_eq!(store.measure(0,u32::try_from(field).unwrap()).unwrap(),val);}
    assert_eq!(store.position(0,0).unwrap(),4);
    assert_eq!(store.position(0,2).unwrap(),1);
    assert_eq!(store.position(0,3).unwrap(),0);
    for i in [4294967295,4294967296,4294967299,u64::MAX]{
        assert_eq!(store.position(0,i).unwrap(),0);
        assert_eq!(store.lookup(0,b"missing",i).unwrap(),0);
    }
    assert_eq!(store.lookup(0,b"",1).unwrap(),3);
    assert_eq!(store.lookup(0,b"a\0b",2).unwrap(),2);
    assert_eq!(store.lookup(0,b"a\0c",1).unwrap(),5);
    assert_eq!(store.lookup(0,b"a",u64::MAX).unwrap(),0);
    let (mut r,mut e,mut t)=([0;6],[0;4],[0;3]);
    assert!(store.view(0,&mut r,&mut e,&mut t).unwrap());
    assert_eq!((r,e,t),(spans,ends,*b"a\0b"));
    store.destroy(0).unwrap();
    store.create(0).unwrap();
    for field in 0..4 {assert_eq!(store.measure(0,field).unwrap(),0);}
    assert!(!store.seal(0,1,&[u64::MAX,0,1],&[],b"").unwrap());
    assert!(store.seal(0,u64::MAX,&[0,0,u64::MAX-1],&[u64::MAX-1,1],b"w").unwrap());
    assert_eq!(store.measure(0,0).unwrap(),u64::MAX);
    assert_eq!(store.position(0,u64::MAX-2).unwrap(),u64::MAX-1);
    assert_eq!(store.lookup(0,b"w",0).unwrap(),u64::MAX);
    store.destroy(0).unwrap();
    store.create(0).unwrap();
    for field in 0..4 {assert_eq!(store.measure(0,field).unwrap(),0);}
    assert!(store.seal(0,0,&[],&[],b"").unwrap());
    assert!(store.view(0,&mut [],&mut [],&mut []).unwrap());
    store.destroy(0).unwrap();
}
