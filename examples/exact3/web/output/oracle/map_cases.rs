// Use the lead's host converter and the pinned publisher's path union.
// The same file can have both a body and a retained fingerprint.
#[path="file_map.rs"] mod file_map;
#[derive(Clone)]
struct Fingerprint { published_path:String, id:u32 }
fn publication_maps(seed:&mut u64)->usize {
    let keys=["","a","A","index.html","z","é","a/","x.js","\0","ß","a/b/c","e\u{301}"];
    let mut total=0;
    for case in 0..1_000_000 {
        let mut files=BTreeMap::new();
        for _ in 0..next(seed,10){
            let name=keys[next(seed,keys.len())].to_owned();
            let bytes=(0..next(seed,10)).map(|_|next(seed,256) as u8).collect::<Vec<u8>>();
            files.insert(name,bytes);
        }
        let mut paths=String::new();
        let mut ends=Vec::new();
        let mut assets=BTreeMap::new();
        for id in 1..=next(seed,8) as u32{
            let name=keys[next(seed,keys.len())];
            paths.push_str(name);
            ends.push(paths.len() as u32);
            assets.insert(id,Fingerprint{published_path:name.into(),id});
        }
        let flat=file_map::flat(&files);
        let mut dst=[0;512];
        let mut flags=[0;20];
        let mut order=[0;120];
        let n=k::web_output_publication(&flat,paths.as_bytes(),&ends,&mut order,&mut flags,&mut dst).unwrap();
        let (assets,names)=include!("original_union.rs");
        assert_eq!(n,names.len() as i64,"publication {case} {files:?} {paths:?}");
        let mut id=0;
        let mut used=0;
        for (i,key) in names.iter().enumerate(){
            let body=files.get(key);
            if body.is_some(){id+=1}
            let handle=assets.get(key).map_or(0,|a|a.id);
            let row=&order[6*i..6*i+6];
            assert_eq!(row[0],if body.is_some(){id}else{0},"file {case} {key:?}");
            assert_eq!(row[1],handle,"asset {case} {key:?}");
            assert_eq!(flags[i],body.is_some() as u8+2*(handle!=0) as u8);
            assert_eq!(&dst[row[2] as usize..row[3] as usize],key.as_bytes());
            assert_eq!(&dst[row[4] as usize..row[5] as usize],body.map_or(&[][..],Vec::as_slice));
            used=row[5] as usize;
        }
        assert_eq!(file_map::unflat(&dst[..used]).len(),names.len());
        total+=1;
    }
    total
}
