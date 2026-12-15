use crate::{hex,game};
use exact_game_asset::Kind;
use exact_game_asset_bake::{bake,Memo,Seeds};
use std::collections::BTreeMap;
fn words(v:&[u32])->String{
    hex(&v.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>())
}
pub fn harvest(){
    for paths in [
        &[][..],
        &["a.png","a.png-.png","a.png.import","A.GLTF","secret","a.png","a.png-.png.import"],
        &["z.wav","Z.WAV","ignored.IMPORT","z.wav.import","z.wav.import","雪.gLb","z.wav"],
        &["b.png","a.png","unrelated","b.png","b.png","a.png","c.png","a.png"],
    ]{
        let mut input=game::game(0,None);
        input.files=paths.iter().map(|&s|(s.into(),vec![])).collect();
        let mut names=vec![];
        let (mut rows,mut flags,mut imports)=(vec![],vec![],vec![]);
        let (mut first,mut last,mut images)=(BTreeMap::new(),BTreeMap::new(),BTreeMap::new());
        for (i,&path) in paths.iter().enumerate(){
            let j=i as u32;
            first.entry(path).or_insert(j);
            if kind_of(path).is_some(){last.insert(path,j);}
            if let Some(p)=path.strip_suffix(".import"){imports.extend([j,p.len()as u32]);}
            rows.push(names.len()as u32);
            names.extend(path.as_bytes());
            rows.push(names.len()as u32);
            flags.push(1-j%2);
            images.insert((path,1-j%2),j);
        }
        let stock=bake(&input,&Memo::default(),Seeds::default()).unwrap();
        let notes=stock.notes.concat();
        let (mut lengths,mut marked)=(vec![],vec![]);
        for n in &stock.notes{lengths.push(n.len()as u32);}
        for path in last.keys(){marked.push(u32::from(paths.first()==Some(path)));}
        let values=|map:BTreeMap<&str,u32>|words(&map.into_values().collect::<Vec<_>>());
        let ordered=images.into_values().collect::<Vec<_>>();
        println!("sources {} {} {} {} {} {} {} {} {} {}",hex(&names),words(&rows),words(&flags),
            values(first),values(last),words(&imports),words(&ordered),words(&marked),words(&lengths),hex(notes.as_bytes()));
    }
}
