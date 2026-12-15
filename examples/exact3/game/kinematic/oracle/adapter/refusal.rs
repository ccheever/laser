#![allow(unexpected_cfgs)]
use exact_game_core::Entity;
use laser_k as k;
use crate::Character;

fn label(code:u32)->&'static str {
    static LABELS:[std::sync::OnceLock<String>;8]=[const{std::sync::OnceLock::new()};8];
    LABELS[(code-320) as usize].get_or_init(|| {
        let mut dst=[0;5];
        let n=k::kin_reason_code(code,&mut dst).unwrap();
        std::str::from_utf8(&dst[..n as usize]).unwrap().into()
    })
}
#[track_caller]
fn issue(code:u32,a:u64,b:u64,c:k::KinCharacter,motion:k::GMV3)->!{
    let mut args=[0;12];
    let delivery=cfg!(any(exact_delivery_refusals,exact_kinematic_delivery_refusals,
        all(target_arch="wasm32",not(debug_assertions))));
    let raw=[c.radius,c.height,c.slope,c.step,c.snap,c.skin,c.plane.x,c.plane.y,c.plane.z,
        motion.x,motion.y,motion.z].map(f32::to_bits);
    let r=k::kin_reason(code,a,b,&raw,c.touches,c.planar!=0,delivery&&cfg!(exact_kinematic_seed_refusal),&mut args).unwrap();
    if delivery {
        use exact_game_core::data::refusal::{raise_refusal,Argument,Refusal};
        let arguments=(0..r.count as usize).map(|i|{
            if r.fragment!=0 && i==9 {
                Argument::Nested(Box::new(Refusal{code:label(r.fragment),
                    arguments:args[i..i+r.nested as usize].iter().map(|&v|Argument::Float(v as u32)).collect()}))
            }else if r.float_mask & (1<<i)!=0 {Argument::Float(args[i] as u32)}
            else {Argument::Unsigned(args[i])}
        }).collect();
        raise_refusal(Refusal{code:label(r.code),arguments})
    }
    let mut buf=[0;1024];
    let size=k::kin_sentence(&r,&args,&mut buf).unwrap() as usize;
    panic!("{}",std::str::from_utf8(&buf[..size]).unwrap());
}
#[track_caller]
pub(crate) fn character_invalid(e:Entity,c:Character)->!{
    issue(320,e.index.into(),e.generation.into(),c.value(),Default::default())
}
#[track_caller]
pub(crate) fn missing_character(i:u32,g:u32)->!{
    issue(321,i.into(),g.into(),Default::default(),Default::default())
}
#[track_caller]
pub(crate) fn non_finite_motion(i:u32,g:u32,x:f32,y:f32,z:f32)->!{
    issue(322,i.into(),g.into(),Default::default(),k::GMV3{x,y,z})
}
#[track_caller]
pub(crate) fn character_has_parent(i:u32,g:u32)->!{
    issue(323,i.into(),g.into(),Default::default(),Default::default())
}
#[track_caller]
pub(crate) fn missing_transform(i:u32,g:u32)->!{
    issue(324,i.into(),g.into(),Default::default(),Default::default())
}
#[track_caller]
pub(crate) fn pairs_limit(n:usize,most:usize)->!{
    issue(325,n as u64,most as u64,Default::default(),Default::default())
}
