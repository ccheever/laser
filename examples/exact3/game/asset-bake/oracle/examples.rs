use crate::{hex,game,models,skin};
use exact_game_asset_bake::{bake, gltf, Memo, Seeds};

pub fn harvest(){
    let mut verdicts=Vec::new();
    for (name,input) in models::hostile(){
        verdicts.extend(name.as_bytes());
        let e=gltf::bake(&input,"triangle.glb").err().unwrap();
        verdicts.extend(e.id.as_bytes());
    }
    for src in [models::triangle("",""),models::float_colours()]{
        verdicts.extend(gltf::bake(&src,"triangle.glb").unwrap().record);
    }
    assert_eq!(exact_game_core::data::fnv1a(&verdicts),models::verdicts());
    let record=gltf::bake_at(skin::ARM,"arm.gltf",1).unwrap().record;
    println!("modeldigest {} {} {} {}",skin::digest(),skin::model_digest(),hex(&verdicts),hex(&record));
    for n in [1,4,40]{
        let baked=bake(&game::game(n,None),&Memo::default(),Seeds::default()).unwrap();
        let mut ends=vec![];
        let mut data=vec![];
        for part in [&baked.catalogue[..],&baked.facts,baked.paths.as_bytes()].into_iter().chain(baked.records.iter().map(|(_,r)|&r[..])){
            data.extend_from_slice(part);
            ends.extend((data.len()as u32).to_le_bytes());
        }
        println!("outputs {} {} {}",game::outputs(&baked),hex(&data),hex(&ends));
    }
}
