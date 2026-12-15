use crate::{game,hex,models};
use exact_game_asset::{Kind,record};
use exact_game_asset_bake::{Inputs, Memo, Seeds, Seed, bake, settings, compress};
use exact_game_core::data::Hasher;

pub fn harvest(){
    for (kind,path,src,text) in [
        (Kind::Picture,"art/p.png",game::picture(4,2,3),"grid 2 1\n"),
        (Kind::Picture,"art/p.PNG",game::picture(5,3,5),"filter nearest\n"),
        (Kind::Sound,"bell.WaV",crate::encode::wav(1,1,8000,16,&[1,2,3,4]),"pack-pcm\n"),
        (Kind::Sound,"bell.wav",crate::encode::wav(1,1,8000,16,&[1,2,3,4]),""),
        (Kind::Model,"art/m.glb",models::triangle("",""),""),
    ]{
        for hz in [60,120]{
            let mut files=vec![(path.to_string(),src.clone())];
            if !text.is_empty(){files.push((format!("{path}.import"),text.as_bytes().to_vec()));}
            let inputs=Inputs{root:"assets".into(),files,declared:vec![game::declared(path,kind as u8,&[],2)],named:vec![],hz};
            let baked=bake(&inputs,&Memo::default(),Seeds::default()).unwrap();
            let s=settings::settings(text).unwrap();
            let manifest=settings::Manifest::default();
            let sampling=s.filter.unwrap_or(manifest.filter);
            let shape=format!("{kind:?} {} 3 {sampling:?} {:?} {:?} {:?} {}",record::VERSION,s.grid,s.rects,s.whole,manifest.layer);
            assert_eq!(baked.memo.0.len(),1);
            let (&key,made)=baked.memo.0.iter().next().unwrap();
            let warm=bake(&inputs,&baked.memo,Seeds::default()).unwrap();
            assert_eq!(warm.work.decoded,0);
            let mut stale=baked.memo.clone();
            stale.0.get_mut(&key).unwrap().digest^=1;
            let redo=bake(&inputs,&stale,Seeds::default()).unwrap();
            assert_eq!(redo.work.decoded,1);
            let seeded=bake(&inputs,&stale,Seeds::seeded(Seed::RecordTrusted)).unwrap();
            assert_eq!(seeded.work.decoded,0);
            println!("memo {} {hz} {} {key} {} {} {} {} {}",kind as u32,s.pack_pcm.is_some(),made.digest,
                hex(path.as_bytes()),hex(shape.as_bytes()),hex(&src),hex(&made.record));
        }
    }
    for enc in 0u8..4{
        for srgb in [true,false]{
            let image=game::picture(4,2,enc as u32);
            let mut h=Hasher::new();
            h.bytes(b"model-picture-2");
            h.bytes(&[enc]);
            h.u64(compress::ENCODER_VERSION.into());
            h.bytes(&[srgb as u8]);
            h.bytes(&image);
            println!("texturekey {enc} {srgb} {} {}",h.finish(),hex(&image));
        }
    }
}
