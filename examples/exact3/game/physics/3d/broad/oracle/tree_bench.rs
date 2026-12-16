// Compile against the same generated library as the Broad observer.
use group_bridge as k;
use std::hint::black_box;
use std::time::Instant;

fn box_at(id:u32)->k::P3Box{
    let x=(id*2) as f32;
    k::P3Box{lo:k::GMV3{x,y:0.,z:0.},hi:k::GMV3{x:x+0.5,y:0.5,z:0.5}}
}
#[cfg(not(resident))]
fn main(){
    let n:u32=4096;
    let mut t=k::p3_tree_empty().unwrap();
    let mut words=vec![0;k::p3_tree_words(n-1).unwrap() as usize];
    for id in 0..n {
        t=k::p3_tree_update(&t,id,&box_at(id),false,&mut words,&mut []).unwrap();
    }
    assert_eq!(t.nodes,2*n-1);
    let mut ids=[u32::MAX;64];
    let start=Instant::now();
    let mut visits=0u64;
    let mut checksum=0u64;
    for i in 0..512 {
        let id=(2017*i+37)%n;
        let q=k::p3_tree_begin(&t).unwrap();
        let end=k::p3_tree_node_batch(t.nodes,&q,black_box(&words),&box_at(id),&mut ids).unwrap();
        assert_eq!((end.at,end.count,ids[0]),(u32::MAX,1,id));
        checksum=checksum.wrapping_mul(31).wrapping_add(u64::from(ids[0]));
        visits+=end.visits;
    }
    println!("{} {visits} {checksum}",start.elapsed().as_nanos());
}

#[cfg(resident)]
fn main(){
    let n:u32=4096;
    let mut owner=k::resident::host::Session::new(1).unwrap();
    owner.create(0).unwrap();
    for id in 0..n {
        let b=box_at(id);
        assert!(owner.change(0,id,true,false,false,0,b.lo.x,b.lo.y,b.lo.z,
                             b.hi.x,b.hi.y,b.hi.z).unwrap());
    }
    let mut header=[0;12];
    assert!(owner.snapshot(0,&mut header).unwrap());
    assert_eq!(header[1],u64::from(2*n-1));
    let mut ids=[u32::MAX;64];
    let start=Instant::now();
    let mut visits=0u64;
    let mut checksum=0u64;
    for i in 0..512 {
        let id=(2017*i+37)%n;
        let b=black_box(box_at(id));
        let mut cursor=[0;3];
        let count=owner.query(0,true,b.lo.x,b.lo.y,b.lo.z,b.hi.x,b.hi.y,b.hi.z,
                              &mut cursor,&mut ids).unwrap();
        assert_eq!((cursor[0],count,ids[0]),(u64::MAX,1,id));
        checksum=checksum.wrapping_mul(31).wrapping_add(u64::from(ids[0]));
        visits+=cursor[2];
    }
    println!("{} {visits} {checksum}",start.elapsed().as_nanos());
}
