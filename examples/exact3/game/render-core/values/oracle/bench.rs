use exact_game_core::{Camera,Lens,math::{Pose,Vec3}};
use exact_game_render_core::ViewMath;
use std::{hint::black_box,time::Instant};
mod k {include!("abi/unit.rs");}

fn project(native:bool)->(u128,u64){
    let view=ViewMath::of(&Camera::new(Pose::IDENTITY,Lens::perspective(1.,0.1)),[800,600]);
    let mut m=[0;26];
    m[..16].copy_from_slice(&view.matrix().map(f32::to_bits));
    m[16..20].copy_from_slice(&view.viewport());
    let mut dst=[0;6];
    let mut sum=0u64;
    let start=Instant::now();
    for i in 0..200000 {
        let p=black_box(Vec3::new((i%97) as f32,(i%13) as f32,-((i%71+1) as f32)));
        let output=if native{
            let query=[p.x.to_bits(),p.y.to_bits(),p.z.to_bits(),0,0,0,1f32.to_bits(),0,0];
            assert_eq!(k::rc_view_project(black_box(&m),&query,&mut dst).unwrap(),0);
            [dst[0],dst[1],dst[2]]
        }else{black_box(&view).project(p).unwrap().map(f32::to_bits)};
        for n in output{sum+=u64::from(n)}
    }
    (start.elapsed().as_nanos(),sum)
}
fn main(){
    println!("pair,k_first,rust_ns,k_ns,checksum");
    for i in 0..24{
        let k_first=i%2==1;
        let a=project(k_first);
        let b=project(!k_first);
        assert_eq!(a.1,b.1);
        let (r,k)=if k_first{(b,a)}else{(a,b)};
        if i>=3{println!("{},{},{},{},{}",i-3,k_first,r.0,k.0,r.1)}
    }
}
