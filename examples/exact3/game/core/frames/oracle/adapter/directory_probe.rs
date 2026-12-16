#[allow(dead_code, unused_imports)]
mod pages { include!(env!("PAGES_ABI")); }
#[allow(dead_code, unused_imports)]
mod users { include!(env!("USERS_ABI")); }

fn main() {
    let mut group=users::host::Session::new(1).unwrap();
    group.create(0).unwrap();
    assert!(group.load(0,&[41,2,9,0, 29,10,7,0],true).unwrap());
    let mut ids=[0;2];
    let mut work=[0];
    assert_eq!(group.select(0,2,9,0,0,false,&mut ids,&mut work).unwrap(),1);
    assert_eq!((ids[0],work[0]),(41,3));
    assert_eq!(group.select(0,2,9,0,0,true,&mut ids,&mut work).unwrap(),1);
    assert_eq!(work[0],3);
    assert_eq!(group.select(0,10,6,0,7,false,&mut ids,&mut work).unwrap(),1);
    assert_eq!(ids[0],29);

    let mut table=pages::host::Session::new(1).unwrap();
    table.create(0).unwrap();
    let mut sizes=[0;2];
    let key=u32::MAX-1;
    assert_eq!(table.change(0,key,false,&[],&mut sizes).unwrap(),510);
    assert_eq!(table.locate(0,key).unwrap(),510);
    assert_eq!(table.change(0,0,false,&[],&mut sizes).unwrap(),512);
    assert!(table.pages(0,&mut ids).unwrap());
    assert_eq!(ids,[key/512,0]);
    assert!(table.reserve(0,1).unwrap());
    let bytes=table.retained(0,96).unwrap();
    assert!(bytes>96*1024);
    assert_eq!(table.change(0,key,true,&[],&mut sizes).unwrap(),510);
    let mut freed=[9];
    assert_eq!(table.compact(0,0,&mut freed).unwrap(),0);
    assert_eq!(freed,[0]);
    assert!(table.retained(0,96).unwrap()<bytes);
}
