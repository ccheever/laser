#![allow(dead_code,unused_imports)]
mod api { include!("abi/cohort.rs"); }
use api::host::Session;
fn main(){
    let mut store=Session::new(1).unwrap();
    store.create(0).unwrap();
    let g=0x100000002;
    let mut row=[0;6];
    let mut frame=[0;7];
    let mut pair=[0;2];
    let mut text=[0;14];
    assert!(!store.begin(0,0).unwrap());
    assert!(store.begin(0,g).unwrap());
    assert!(!store.begin(0,g+1).unwrap());
    assert!(!store.publish(0,g,0,0,false,0).unwrap());
    assert!(!store.part(0,g-1,4,0,b"").unwrap());
    assert!(!store.part(0,g,1,2,b"").unwrap());
    assert!(!store.part(0,g,2,0,b"\xff").unwrap());
    assert!(!store.part(0,g,3,0,b"").unwrap());
    assert!(!store.part(0,g,6,1,b"").unwrap());
    assert!(!store.part(0,g,8,1,b"").unwrap());
    assert_eq!(store.enclose(0,g,1,1,0,0,false,0).unwrap(),0);
    assert_eq!(store.enclose(0,g,0,8,4,0,false,0).unwrap(),1);
    assert!(store.part(0,g,1,1,b"").unwrap());
    assert_eq!(store.enclose(0,g,1,9,5,7,true,u64::MAX).unwrap(),2);
    assert!(store.part(0,g,4,0,b"").unwrap());
    assert_eq!(store.enclose(0,g,1,2,3,0,true,0).unwrap(),3);
    assert!(!store.pin(0,g).unwrap());
    assert!(!store.frame(0,g,1,&mut frame).unwrap());
    assert!(store.part(0,g,2,0,b"abc\0xy").unwrap());
    assert!(store.part(0,g,0,0x7ff8000000000034,b"").unwrap());
    assert_eq!(store.enclose(0,g,0,1,0,0,false,0).unwrap(),0);
    assert!(!store.publish(0,g-1,1,2,false,1).unwrap());
    assert!(store.publish(0,g,u64::MAX,123,true,2).unwrap());
    assert!(!store.part(0,g,4,0,b"").unwrap());
    assert!(!store.row(0,g,&mut row[..5]).unwrap());
    assert!(!store.row(0,g-1,&mut row).unwrap());
    assert!(store.row(0,g,&mut row).unwrap());
    assert_eq!(row,[3,4,u64::MAX,1,123,2]);
    let mut ids=[99;2];
    assert_eq!(store.lineage(0,g-1,1,&mut ids).unwrap(),0);
    assert_eq!(store.lineage(0,g,0,&mut []).unwrap(),1);
    assert_eq!(store.lineage(0,g,4,&mut ids).unwrap(),0);
    assert_eq!(store.lineage(0,g,2,&mut ids[..1]).unwrap(),0);
    assert_eq!(ids,[99;2]);
    assert_eq!(store.lineage(0,g,3,&mut ids).unwrap(),3);
    assert_eq!(ids,[1,3]);
    assert!(store.pin(0,g).unwrap());
    assert!(!store.release(0,g+1).unwrap());
    assert!(store.release(0,g).unwrap());
    assert!(!store.frame(0,g,0,&mut frame).unwrap());
    assert!(!store.frame(0,g,4,&mut frame).unwrap());
    assert!(!store.frame(0,g,1,&mut frame[..6]).unwrap());
    for (i,want) in [[0,8,0,0,0,4,0],[1,9,1,1,u64::MAX,5,7],[1,2,2,1,0,3,0]].into_iter().enumerate(){
        assert!(store.frame(0,g,1+u32::try_from(i).unwrap(),&mut frame).unwrap());
        assert_eq!(frame,want);
    }
    assert!(!store.read(0,g,0,&mut pair,&mut text).unwrap());
    assert!(!store.read(0,g,2,&mut pair[..1],&mut text).unwrap());
    assert!(!store.read(0,g,3,&mut pair,&mut text[..5]).unwrap());
    for (i,want) in [[1,1],[4,0],[3,6],[0,0x7ff8000000000034]].into_iter().enumerate(){
        assert!(store.read(0,g,1+u32::try_from(i).unwrap(),&mut pair,&mut text[..6]).unwrap());
        assert_eq!(pair,want);
    }
    assert_eq!(&text[..6],b"abc\0xy");
    assert!(store.release(0,g).unwrap());
    assert!(!store.read(0,g,1,&mut pair,&mut text).unwrap());
    assert!(!store.release(0,g).unwrap());
    assert!(!store.begin(0,g).unwrap());
    let g=g+1;
    assert!(store.begin(0,g).unwrap());
    assert!(store.part(0,g,2,0,b"longer than an inline value").unwrap());
    assert!(store.part(0,g,5,0,b"").unwrap());
    assert!(!store.part(0,g,5,2,b"").unwrap());
    assert!(store.part(0,g,6,2,b"").unwrap());
    assert!(store.part(0,g,5,1,b"").unwrap());
    assert!(store.part(0,g,7,0,b"").unwrap());
    assert!(store.publish(0,g,0,1,false,0).unwrap());
    for (i,tag) in [(1,5),(2,7)]{
        assert!(store.read(0,g,i,&mut pair,&mut text).unwrap());
        assert_eq!(pair[0],tag);
        assert_ne!(pair[1],0);
    }
    assert!(store.release(0,g).unwrap());
    assert!(store.begin(0,g+1).unwrap());
    assert!(store.part(0,g+1,2,0,b"unpublished long text").unwrap());
    assert!(store.release(0,g+1).unwrap());
    assert!(store.begin(0,g+2).unwrap());
    assert!(store.part(0,g+2,0,1,b"").unwrap());
    assert!(store.part(0,g+2,4,0,b"").unwrap());
    assert!(store.publish(0,g+2,0,0,false,0).unwrap());
    assert!(store.release(0,g+2).unwrap());
    store.destroy(0).unwrap();
}
