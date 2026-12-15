#![allow(dead_code,unused_imports)]
use exact_game_3d::AtJoint;
use exact_game_asset::{animation::AnimatedModel,skeleton::Matrix};
use exact_game_core::{math::{Pose,Vec3},Entity,ViewId};
mod bytes;
struct Row { words:[u32;2] }
include!("scene.rs");
include!("socket.rs");

mod motion;
mod frame;
mod text;
mod shader;
mod projection;
fn main() {
    shader::harvest();
    motion::harvest();
    frame::harvest();
    projection::harvest(&animation_scene::record());
    std::fs::write("arm.bin",animation_scene::record()).unwrap();
    std::fs::write("wrist.bin",wrist().as_bytes()).unwrap();
    let mut ids=Vec::new();
    for l in [exact_game_3d::animation_list(),exact_game_3d::socket_list()] {
        assert_eq!(l.looks.len(),1);
        ids.extend(l.id.0.to_le_bytes());
        ids.extend(l.looks[0].id.to_le_bytes());
        println!("{} {}",l.name,l.looks[0].name);
    }
    std::fs::write("listing.bin",ids).unwrap();
    let mut out = Vec::new();
    for i in 0..32u32 {
        let a=Args{count:13,chain:if i&1==0 {0}else{2},shared_host:i&2!=0,wrong_scope:i&4!=0,
                   absent_name:i&8!=0,crowd:i&16!=0,offset:i as f32-16.,..Args::default()};
        let joint=attachment(a,i+2);
        let word=0x80000000|i.wrapping_mul(0xdeadbeef);
        for v in [joint.host.index,joint.host.generation,joint.name.len() as u32,
                  joint.scope.is_some() as u32,joint.scope.unwrap_or(ViewId(0)).0,
                  joint.offset.translation.z.to_bits(),word,stamp(Row{words:[91,word]},i&1!=0)] {
            out.extend(v.to_le_bytes());
        }
    }
    std::fs::write("attach.bin",out).unwrap();
    let mut out = Vec::new();
    for i in 0..65u32 {
        let mut m=Matrix::of(Pose::IDENTITY);
        for (j,v) in m.0.iter_mut().flatten().enumerate(){
            *v=f32::from_bits((i*12+j as u32).wrapping_mul(0x9e3779b9));
        }
        out.extend(u32::from(i!=0).to_le_bytes());
        for v in m.0.iter().flatten(){out.extend(v.to_le_bytes());}
        out.extend(encoded((i!=0).then_some(m)));
    }
    std::fs::write("packed.bin",out).unwrap();
}
