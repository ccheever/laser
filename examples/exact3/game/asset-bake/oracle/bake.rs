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

pub fn shapes(){
    use exact_game_asset::record::Sampling;
    for kind in [Kind::Picture,Kind::Sound,Kind::Model]{
        for sampling in [Sampling::Nearest,Sampling::Linear]{
            for (grid,whole,layer) in [(Some([1u32,3]),Some("tiles"),16u32),(None,Some("glyphs"),128),(None,None,u32::MAX)]{
                let mut rects=Vec::new();
                let mut packed=vec![];
                let mut names=vec![];
                if grid.is_none(){
                    for name in ["walk", "x\\y\"z\n\r\t\0", "é🌖'\u{301}\u{1}\u{200d}\u{10ffff}"]{
                        let first=names.len();
                        names.extend(name.as_bytes());
                        let xywh=[0,1,2,u32::MAX];
                        let pivot=[i32::MIN,-3];
                        rects.push((name.to_string(),xywh,pivot));
                        for value in [first as u32,names.len() as u32].into_iter().chain(xywh).chain(pivot.map(|v|v as u32)){
                            packed.extend(value.to_le_bytes());
                        }
                    }
                }
                let shape=format!("{kind:?} {} 3 {sampling:?} {grid:?} {rects:?} {whole:?} {layer}",record::VERSION);
                let [cols,rows]=grid.unwrap_or_default();
                println!("shape {} {} {layer} {cols} {rows} {} {} {} {} {}",kind as u32,sampling as u32,grid.is_some(),
                    hex(whole.unwrap_or("").as_bytes()),hex(&names),hex(&packed),hex(shape.as_bytes()));
            }
        }
    }
}

// Observe cold and warm transactions including a shared rectangle,
// a duplicated declaration and a code-only name. Catalogue lookup
// gives the true path-to-record map even when the declarations move.
pub fn transactions(){
    use exact_game_asset::catalogue::Catalogue;
    use exact_game_core::data::fnv1a;
    for count in [3,5,10]{
        let mut input=game::game(count,None);
        input.declared.push(game::declared("art/p0002.png#a",3,&[],55));
        input.declared.push(input.declared[0].clone());
        let mut code=game::declared("code.wav",2,&[],56);
        code.code=true;
        input.declared.push(code);
        input.declared.reverse();
        let cold=bake(&input,&Memo::default(),Seeds::default()).unwrap();
        let c=Catalogue::read(&cold.catalogue).unwrap();
        let mut desc=vec![];
        let mut names=vec![];
        for a in &input.declared{
            let p=names.len();
            names.extend(a.path.as_bytes());
            for x in [p as u32,names.len()as u32,a.code as u32+2*(a.kind==3)as u32]{desc.extend(x.to_le_bytes());}
        }
        let mut records=vec![];
        for i in 0..c.len(){
            let e=c.entry(i).unwrap();
            let key=cold.memo.0.iter().find(|(_,m)|m.digest==e.digest).unwrap().0;
            assert!(input.declared.iter().any(|a|fnv1a(a.path.as_bytes())==e.handle));
            for x in [e.handle,*key,e.digest]{records.extend(x.to_le_bytes());}
        }
        for mode in 0..3{
            let mut memo=cold.memo.clone();
            if mode==0{memo.0.clear();}
            if mode==1{memo.0.retain(|key,_|key&1!=0);}
            let seen=memo.0.keys().flat_map(|k|k.to_le_bytes()).collect::<Vec<_>>();
            let result=bake(&input,&memo,Seeds::default()).unwrap();
            let made=result.made.iter().flat_map(|k|k.to_le_bytes()).collect::<Vec<_>>();
            let w=result.work;
            println!("transaction {} {} {} {} {} {} {} {}",w.hashed,w.decoded,w.made,hex(&names),hex(&desc),hex(&records),hex(&seen),hex(&made));
        }
    }
}
