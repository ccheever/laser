use crate::{hex,skin};
use exact_game_clips::{Clip,Key,Kind};
use exact_game_core::data::encode;

fn observe(clips:&[Clip]){
    let (names,words)=clip_loan(clips);
    let raw=words.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>();
    let bytes=encode(&clips.to_vec());
    assert!(words.len()<=512 && bytes.len()<=4096);
    println!("simulation {} {} {} {}",clips.len(),hex(&names),hex(&raw),hex(&bytes));
}
pub fn harvest(){
    observe(&[]);
    for file in [skin::ARM.to_vec(),skin::translation(0,true),skin::interpolation(true)]{
        let m=exact_game_asset_bake::gltf::bake_at(&file,"model.gltf",1).unwrap();
        observe(&m.clips);
    }
    let clip=Clip::build("walk",9)
        .channel("frame",Kind::Frame,vec![Key::step(0,0i32),Key::step(5,2i32)])
        .channel("lift",Kind::Number,vec![Key::step(0,-0.0f32)])
        .marker(9,"end").marker(1,"start").finish().unwrap();
    observe(&[clip.clone(),clip]);
}
