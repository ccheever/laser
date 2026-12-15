use crate::{game,hex,models};
use exact_game_asset::{catalogue::Catalogue,FACT_NAMES};
use exact_game_asset_bake::{bake,settings,Memo,Seed,Seeds};
use exact_game_core::data::fnv1a;

pub fn harvest(){
    for (n,mode) in [(0,0),(1,0),(3,0),(4,0),(6,0),(1,1),(1,2),(4,3),(4,4),(0,5)] {
        let mut input=game::game(n,None);
        let seed=match mode{
            1=>Seed::FirstFactsRow,2=>Seed::DigestInFacts,3=>Seed::GroupsShareLayers,
            _=>Seed::KeepersOnce,
        };
        let seeds=if (1..=4).contains(&mode){Seeds::seeded(seed)}else{Seeds::default()};
        if mode==5{
            input.files.push(("model.glb".to_string(),models::triangle("","")));
            input.declared.push(game::declared("model.glb",5,&[],32));
        }else if n>0{
            input.declared[0].facts=vec!["size".into()];
            input.declared.push(game::declared("art/p0000.png",1,&["frames"],77));
        }
        let baked=bake(&input,&Memo::default(),seeds).unwrap();
        let cat=Catalogue::read(&baked.catalogue).unwrap();
        let mut names=b"start".to_vec();
        let mut src=vec![];
        let mut desc=vec![];
        let mut requests=vec![];
        let paths=input.declared.iter().map(|a|a.path.as_str()).collect::<std::collections::BTreeSet<_>>();
        for path in paths{
            let e=(0..cat.len()).map(|i|cat.entry(i).unwrap()).find(|e|e.handle==fnv1a(path.as_bytes())).unwrap();
            let m=baked.memo.0.values().find(|m|m.digest==e.digest).unwrap();
            let import=format!("{path}.import");
            let text=input.files.iter().find(|(p,_)|*p==import).map(|(_,b)|std::str::from_utf8(b).unwrap()).unwrap_or("");
            let s=settings::settings(text).unwrap();
            let a=names.len();
            names.extend(path.as_bytes());
            let b=names.len();
            names.extend(s.group.as_deref().unwrap_or("start").as_bytes());
            let start=src.len();
            src.extend_from_slice(&m.record);
            let [cols,rows]=s.grid.unwrap_or([1,1]);
            for x in [a as u64,b as u64,names.len()as u64,e.kind as u64,m.digest,start as u64,src.len()as u64,
                s.whole.is_some()as u64,s.keepers.unwrap_or(1)as u64,cols as u64,rows as u64,m.source[0]as u64,m.source[1]as u64,0,0]{
                desc.extend(x.to_le_bytes());
            }
        }
        for a in &input.declared{
            let p=names.len();
            names.extend(a.path.as_bytes());
            let mask=a.facts.iter().fold(0,|m,f|m|1<<FACT_NAMES.iter().position(|s|s==f).unwrap());
            for x in [p as u32,names.len()as u32,mask]{requests.extend(x.to_le_bytes());}
        }
        println!("publish {mode} {} {} {} {} {} {} {} {}",hex(&src),hex(&names),hex(&desc),hex(&requests),
            hex(&baked.catalogue),hex(baked.paths.as_bytes()),hex(&baked.facts),hex(baked.ledger.as_bytes()));
    }
}
