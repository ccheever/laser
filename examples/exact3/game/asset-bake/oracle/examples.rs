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
    println!("binding 0 {} {}",hex(skin::ARM),hex(&record));
    for attr in ["JOINTS_0","WEIGHTS_0"]{
        let malformed=std::str::from_utf8(skin::ARM).unwrap().replace(attr,"MISSING_0");
        let error=gltf::bake_at(malformed.as_bytes(),"arm.gltf",1).err().unwrap();
        assert_eq!(error.id,"A-model-influences");
        assert!(error.message.contains("expected a bounded unsigned integer"));
        println!("binding 4 {} {}",hex(malformed.as_bytes()),hex(&record));
    }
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

pub fn bundles(){
    for n in [1,3,4]{
        for variant in 0..=4 {
            let mut b=bake(&game::game(n,None),&Memo::default(),Seeds::default()).unwrap();
            match variant {
                1=>{b.records.pop();},
                2=>b.catalogue[0]=0,
                3=>b.records[0].0^=1,
                4=>{b.records.reverse();b.records.push(b.records[0].clone());},
                _=>{}
            }
            let mut data=b.catalogue.clone();
            let mut records=Vec::new();
            for (key,rec) in &b.records{
                for word in [*key,data.len()as u64,rec.len()as u64]{records.extend(word.to_le_bytes());}
                data.extend_from_slice(rec);
            }
            let (code,wire)=match exact_game_asset_bake::model_picture::bake_dual_family(&b){
                Ok((bundle,wire))=>{
                    assert_eq!(bundle.families.len(),2);
                    assert_eq!(bundle.encode().unwrap(),wire);
                    (0,wire)
                },
                Err(e)=>{
                    assert_eq!(e.id,"A-bundle");
                    let c=match e.message.as_str(){
                        "asset bundle encode refused: E0837"=>1837,
                        "invalid baked catalogue: E0821"=>821,
                        "asset bundle encode refused: E0835"=>1835,
                        other=>panic!("{other}"),
                    };
                    println!("bundlefault {} {} {} {}",c/1000,c%1000,hex(e.message.as_bytes()),hex(e.fix.as_bytes()));
                    (c,vec![])
                }
            };
            assert!(wire.len()<=8192 && data.len()+b.catalogue.len()<=8192);
            println!("bundle {} {code} {} {} {}",b.catalogue.len(),hex(&data),hex(&records),hex(&wire));
        }
    }
}
