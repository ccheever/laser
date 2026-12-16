use exact_game_core::{Camera,Lens,math::{Pose,Vec3}};
use exact_game_asset::skeleton::Matrix;
use exact_game_render_core::{Placed,ViewMath};
include!("project_body.rs");
pub fn harvest(raw:&[u8]){
    let n=u32::from_le_bytes(raw[8..12].try_into().unwrap()) as usize;
    let bytes=&raw[40..40+n];
    let mut out=vec![];
    for i in 0..18 {
        let lens=if i%3==0{Lens::orthographic(4.)}else{Lens::perspective(1.1,0.1)};
        let view=ViewMath::of(&Camera::new(Pose::IDENTITY,lens),[427,239]);
        let mut m=Matrix::IDENTITY;
        m.0[0][0]=if i&1!=0{-1.}else{1.};
        m.0[0][3]=i as f32*0.17-0.5;
        m.0[1][3]=i as f32*0.11-0.2;
        m.0[2][3]=if i%3==2{6.}else{-4.};
        for x in m.0.as_flattened(){out.extend(x.to_le_bytes());}
        for x in view.matrix(){out.extend(x.to_le_bytes());}
        for x in view.viewport(){out.extend(x.to_le_bytes());}
        let result=project(bytes,0,m,&view).unwrap();
        out.extend(u32::from(result.is_none()).to_le_bytes());
        if let Some(hit)=result{
            for x in hit.rect{out.extend(x.to_le_bytes());}
            out.extend(hit.depth.to_le_bytes());
        }else{out.extend([0;20]);}
    }
    std::fs::write("project.bin",out).unwrap();
}
