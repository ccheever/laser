#[allow(unused)]
mod k {include!(env!("K_BINDINGS"));}
use exact_game_core::math::{Vec3,Quat,Pose};
use exact_game_spatial::Aabb;
use std::{hint::black_box,time::Instant};
fn point(p:Vec3)->k::SpacePoint3{k::SpacePoint3{x:p.x,y:p.y,z:p.z}}
fn main(){
    let mut expected=None;
    for round in 0..3 {
        for use_k in [round%2==1,round%2==0] {
            let start=Instant::now();
            let mut check=0u64;
            for i in 0..100_000 {
                let p=black_box(Pose{translation:Vec3::new(i as f32/1024.,-2.,3.),rotation:Quat{x:0.5,y:-0.5,z:0.5,w:0.5},scale:Vec3::new(-0.5,1.,1.5)});
                let o=black_box(Vec3::new(-0.1,0.3,0.2));
                let h=black_box(Vec3::new(1.1,0.5,0.7));
                let (a,b)=if use_k{
                    let q=p.rotation;
                    let v=k::game_space_pose(point(p.translation),point(Vec3::new(q.x,q.y,q.z)),q.w,point(p.scale),point(o),point(h),0).unwrap();
                    (v.lo,v.hi)
                }else{
                    let v=Aabb::of_offset(&p,None,o,h);
                    (point(v.min),point(v.max))
                };
                for x in black_box([a.x,a.y,a.z,b.x,b.y,b.z]){check+=x.to_bits() as u64;}
            }
            let ns=start.elapsed().as_nanos();
            assert_eq!(*expected.get_or_insert(check),check);
            println!("offset-box,{round},{},{ns},{check}",if use_k{"K"}else{"Rust"});
        }
    }
}
