// Compare reuse of admitted poses with the pinned reader and a Rust
// reader with the same keys and two-source plan as K. No GPU work.
#![allow(dead_code,unused_imports)]
use std::{hint::black_box,mem::size_of,time::Instant};
mod k {include!(concat!(env!("OUT_DIR"),"/joined-abi/joined.rs"));}
include!(concat!(env!("OUT_DIR"),"/cache_sink.rs"));

struct Table { keys:[u8;80], pair:Option<[Pose;2]> }
impl Table {
    fn read<const K:bool>(&mut self,poses:&Poses,before:Pose,now:Pose)->(Pose,Pose){
        let (a,b)=(poses::encode(&before),poses::encode(&now));
        let plan=if K {
            k::rc_view_cached(&mut self.keys,self.pair.is_some(),&a,&b).unwrap()
        } else {
            let find=|v:&[u8;40]|if self.pair.is_none(){0}
                else if self.keys[..40]==*v{1}
                else if self.keys[40..]==*v{2}
                else{0};
            let plan=find(&a)+4*if a==b{3}else{find(&b)};
            self.keys[..40].copy_from_slice(&a);
            self.keys[40..].copy_from_slice(&b);
            plan
        };
        let read=|n:u32,p|match n {
            0=>poses.admit(p),
            1|2=>self.pair.unwrap()[(n-1) as usize],
            _=>unreachable!(),
        };
        let left=read(plan&3,before);
        let right=match plan>>2 {3=>left,n=>read(n,now)};
        self.pair=Some([left,right]);
        (left,right)
    }
}
fn run<const ARM:usize>()->(u128,u64){
    let source=Poses(Cell::new(0));
    let mut table=Table{keys:[0;80],pair:None};
    let mut stock=FramePosePair::default();
    let mut digest=0u64;
    let pose=|value:u32| {
        let mut bits=[0;40];
        bits[36..].copy_from_slice(&value.to_le_bytes());
        Pose{bits,serial:0}
    };
    let start=Instant::now();
    for i in 0..65536 {
        let before=black_box(pose(i/8));
        let now=black_box(pose((i+6)/8));
        let (a,b)=match ARM {
            0=>stock.read(&source,before,now),
            1=>table.read::<true>(&source,before,now),
            _=>table.read::<false>(&source,before,now),
        };
        let tags=u64::from(a.serial)<<32|u64::from(b.serial);
        digest=digest.wrapping_mul(1099511628211)^tags;
        black_box((a,b));
    }
    assert_eq!(source.0.get(),8193);
    (start.elapsed().as_nanos(),digest)
}
fn main(){
    eprintln!("Reader bytes K and equivalent {}. Pinned {}. Synthetic pose {}",
        size_of::<Table>(),size_of::<FramePosePair>(),size_of::<Pose>());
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
