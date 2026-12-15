use exact_game_foresight::HitstopPoseTracker;
use exact_game_math::{Pose,Vec3};
use std::{hint::black_box,time::Instant};
mod k {include!(concat!(env!("S"),"/abi/port.rs"));}
fn measure(port:bool)->(u128,u64){
    let mut sum=0u64;
    let mut t=HitstopPoseTracker::new();
    let mut state=[0;14];
    let pose=Pose{translation:Vec3::new(2.,3.,4.),..Pose::IDENTITY};
    let words=[2f32,3.,4.,0.,0.,0.,1.,1.,1.,1.].map(f32::to_bits);
    let start=Instant::now();
    if port {
        for _ in 0..10000 {
            assert_eq!(k::fs_trigger(&mut state,black_box(&words),5,0.05f32.to_bits(),0.35f32.to_bits()).unwrap(),0);
            for _ in 0..6 {
                let mut live=black_box(words);
                let gain=k::fs_sample_frame(&mut state,&mut live).unwrap();
                sum+=u64::from(black_box(live)[0]^gain);
            }
        }
    } else {
        for _ in 0..10000 {
            t.trigger(black_box(pose),5,0.05,0.35);
            for _ in 0..6 {
                let (p,g)=t.sample_frame(black_box(pose));
                sum+=u64::from(black_box(p).translation.x.to_bits()^g.to_bits());
            }
        }
    }
    (start.elapsed().as_nanos(),sum)
}
fn main(){
    println!("hitstop_10000,rust_ns,k_ns,checksum");
    for i in 0..11{
        let a=measure(i%2==1);
        let b=measure(i%2==0);
        assert_eq!(a.1,b.1);
        let (r,k)=if i%2==1 {(b,a)}else{(a,b)};
        println!("{i},{},{},{}",r.0,k.0,r.1);
    }
}
