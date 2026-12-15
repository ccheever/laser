pub fn bake_dual_family(baked:&crate::Baked)->Result<(AssetBundle,Vec<u8>),Fault>{
    use exact_game_asset::AssetFamily;
    let fault=|stage,code,digest|{
        let (mut msg,mut fix,mut ends)=([0;192],[0;128],[0;2]);
        let id=ab_bridge::ab_bundle_error(stage,code,digest,&mut msg,&mut fix,&mut ends).unwrap();
        Fault::new(["","A-bundle","A-model-picture"][id as usize],
            String::from_utf8(msg[..ends[0]as usize].to_vec()).unwrap(),std::str::from_utf8(&fix[..ends[1]as usize]).unwrap())
    };
    let mut src=baked.catalogue.clone();
    let mut records=vec![];
    for (id,record) in &baked.records{
        records.extend([*id,src.len()as u64,record.len()as u64]);
        src.extend_from_slice(record);
    }
    let mut state=[0u64;6];
    let mut families=[0u64;6];
    let (mut work,mut rows)=(vec![],vec![]);
    loop{
        let c=ab_bridge::ab_dual_prepare(&src,baked.catalogue.len()as u32,&records,&mut state,&mut work,&mut rows,&mut families).unwrap();
        match c{
            0=>break,
            254=>{work.resize(state[0]as usize,0);rows.resize(state[1]as usize,0);}
            _=>return Err(fault(0,c,state[2])),
        }
    }
    rows.truncate(state[3]as usize);
    let mut order=vec![0;state[4]as usize];
    let mut wire=vec![];
    let mut need=[0];
    loop{
        let c=ab_bridge::ga_encode_bundle(&work,&families,&rows,&mut order,&mut wire,&mut need).unwrap();
        if c==838 && need[0]>wire.len()as u64{wire.resize(need[0]as usize,0);continue;}
        if c!=0{return Err(fault(1,c,0));}
        break;
    }
    let mut counts=[0;2];
    let c=ab_bridge::ga_bundle(&wire,&mut families,&mut rows,&mut counts).unwrap();
    if c!=0{return Err(fault(2,c,0));}
    let copy=|r:&[u64]|wire[r[1]as usize..(r[1]+r[2])as usize].to_vec();
    let families=families.chunks_exact(3).take(counts[0]as usize).map(|r|AssetFamily{
        encoding:[Encoding::Rgba8,Encoding::Astc4x4][r[0]as usize],catalogue:copy(r)
    }).collect();
    let records=rows.chunks_exact(3).take(counts[1]as usize).map(|r|(r[0],copy(r))).collect();
    Ok((AssetBundle{families,records},wire))
}
