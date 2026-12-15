use exact_game_core::{Camera,Lens,math::{Pose,Vec3,Quat}};
use exact_game_asset::skeleton::Matrix;
use exact_game_render_core::{Placed,ViewMath};
include!("bounds.rs");
fn main(){
    let mut out=Vec::<u8>::new();
    for i in 0..48 {
        let lens=if i%3==0{Lens::orthographic(4.)}else{Lens::perspective(1.1,0.1)};
        let view=ViewMath::of(&Camera::new(Pose::IDENTITY,lens),[427,239]);
        let cube=i&2!=0;
        let bounds=if cube{[[-0.5;3],[0.5;3]]}else{[[-2.1,-1.7,-0.8],[1.2,0.4,0.6]]};
        let t=Vec3::new(i as f32*0.17-0.5,i as f32*0.11-0.2,if i%3==2{6.}else{-4.});
        let s=Vec3::new(if i&4!=0{-1.5}else{1.25},0.75,0.81);
        let q=Quat{x:0.,y:0.6,z:0.,w:0.8};
        let pose=Pose{translation:t,rotation:q,scale:s};
        let mut m=Matrix::IDENTITY;
        m.0[0]=[s.x,0.12,0.,t.x];
        m.0[1]=[0.,s.y,0.3,t.y];
        m.0[2]=[0.,0.,s.z,t.z];
        let result=if i&1==0{rigid(&view,bounds,pose)}else{bounds_at(&view,bounds,m)};
        let row=[t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z,0.,0.];
        for x in if i&1==0{&row[..]}else{m.0.as_flattened()}{out.extend(x.to_le_bytes());}
        for x in view.matrix(){out.extend(x.to_le_bytes());}
        for x in view.viewport(){out.extend(x.to_le_bytes());}
        for x in bounds.as_flattened(){out.extend(x.to_le_bytes());}
        out.extend(u32::from(result.is_none()).to_le_bytes());
        if let Some(hit)=result{
            for x in hit.rect{out.extend(x.to_le_bytes());}
            out.extend(hit.depth.to_le_bytes());
        }else{out.extend([0;20]);}
    }
    std::fs::write("boxes.bin",out).unwrap();
}
