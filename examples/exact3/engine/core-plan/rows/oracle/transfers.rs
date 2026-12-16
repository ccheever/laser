pub(super) fn check_transfers(r:&Rows,p:&Patch) {
    let patch=p.runs.as_ref().unwrap();
    let mut info=[0;2];
    let input:Vec<_>=packed(&patch.runs).into_iter().map(|n|n as u64).collect();
    assert_eq!(native::cp_rows_prepare_install(false,true,r.kept.len() as u64,r.kept.capacity() as u64,patch.len as u64,patch.inserted.len() as u64,&input,&mut info).unwrap(),0);
    let decode=|s|match s{Source::Kept(i)=>i as u64+1,Source::Patch(i)=>4294967297+i as u64};
    let (offset,want)=match r.stage_order(p).unwrap().moves{
        Moves::Truncated(n)=>{assert_eq!(info,[2,n as u64]);return},
        Moves::Appended(v)=>{assert_eq!(info[0],1);(r.kept.len(),v.into_iter().map(|i|decode(Source::Patch(i))).collect::<Vec<_>>())},
        Moves::Moved{sources,after,..}=>{assert_eq!(info,[3,after.capacity() as u64]);(0,sources.into_iter().map(decode).collect())}
    };
    let entry=|id:&str|p.kept.iter().position(|(k,v)|k==id&&v.is_some()).map_or(u32::MAX,|i|i as u32);
    let overrides:Vec<_>=r.kept.iter().map(|k|entry(&k.identity)).collect();
    let inserts:Vec<_>=patch.inserted.iter().flat_map(|(i,k)|[*i as u64,u64::from(entry(k))]).collect();
    let mut actual=vec![0;want.len()];
    let mut positions=vec![0;want.len()];
    assert!(native::cp_rows_transfers(offset as u64,if info[0]==1{&[]}else{&input},&overrides,&inserts,&mut actual,&mut positions).unwrap());
    assert_eq!(actual,want);
    for (i,pos) in positions.into_iter().enumerate(){
        if pos!=0 {assert_ne!(i,pos as usize-1);assert_eq!(patch.map_old(pos as usize-1),Some(i));}
    }
}
