// One allocation-free pass over the immutable texture writer. Share
// the exact recording sink. No command encoding or device submission.
#![allow(dead_code,unused_imports)]
use std::{hint::black_box,mem::size_of,time::Instant};
mod k {include!(concat!(env!("OUT_DIR"),"/joined-abi/joined.rs"));}
include!(concat!(env!("OUT_DIR"),"/allocation_reference.rs"));

#[derive(Clone,Copy)]
struct Cursor{width:u32,height:u32,pitch:u32,offset:u32,length:u32,level:u32}
fn next(c:&mut Cursor)->Cursor{
    let mut row=*c;
    assert!(row.width>0 && row.height>0 && row.width<=0x3fffffff);
    assert!(row.length<=u32::MAX-row.offset && row.level!=u32::MAX);
    row.pitch=row.width*4;
    row.length=row.pitch*row.height;
    assert!(row.length<=c.length);
    c.offset+=row.length;
    c.length-=row.length;
    c.width=(c.width/2).max(1);
    c.height=(c.height/2).max(1);
    c.level+=1;
    row
}
fn run<const ARM:usize>()->(u128,u64){
    let mut sink=Sink(Vec::with_capacity(60));
    let mut digest=0u64;
    let start=Instant::now();
    for i in 0..16384{
        sink.0.clear();
        let width=black_box(512u32+(i%127));
        let height=black_box(1+(i%5));
        let bytes=Span{offset:i,length:32768};
        if ARM==0{
            upload::<true>(width,height,10,bytes,&mut sink);
        }else{
            let mut cursor=k::RcImageLevel{width,height,pitch:0,offset:i,length:bytes.length,level:0};
            let mut control=Cursor{width,height,pitch:0,offset:i,length:bytes.length,level:0};
            for _ in 0..10{
                let row=if ARM==1{
                    let v=k::rc_present_level(&mut cursor,true).unwrap();
                    assert_ne!(v.pitch,0);
                    Cursor{width:v.width,height:v.height,pitch:v.pitch,offset:v.offset,length:v.length,level:v.level}
                }else{next(&mut control)};
                let rect=Rect{x:0,y:0,width:row.width,height:row.height};
                let span=Span{offset:row.offset,length:row.length};
                sink.push(if row.level==0{Command::WriteTexture((),rect,span,row.pitch,0)}
                    else{Command::WriteTextureMip((),rect,span,row.pitch,0,row.level)});
            }
        }
        assert_eq!(sink.0.len(),60);
        digest=black_box(&sink.0).iter().fold(digest,|h,v|h.wrapping_mul(1099511628211)^u64::from(*v));
    }
    (start.elapsed().as_nanos(),digest)
}
fn main(){
    eprintln!("Cursor K {} equivalent {}. Rust span {} plus three u32. Sink 240.",
        size_of::<k::RcImageLevel>(),size_of::<Cursor>(),size_of::<Span>());
    let mut expected = None;
    println!("round,first,stock_ns,k_ns,equivalent_ns,digest");
    for i in 0..24 {
        let mut times = [0; 3];
        for off in 0..3 {
            let j = (i + off) % 3;
            let (t, d) = match j {
                0 => run::<0>(),
                1 => run::<1>(),
                _ => run::<2>(),
            };
            assert_eq!(d, *expected.get_or_insert(d));
            times[j] = t;
        }
        if i >= 3 {
            println!(
                "{},{},{},{},{},{}",
                i - 3,
                i % 3,
                times[0],
                times[1],
                times[2],
                expected.unwrap()
            );
        }
    }
}
