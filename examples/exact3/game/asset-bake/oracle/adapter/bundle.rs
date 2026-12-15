pub fn bake_dual_family(baked:&crate::Baked)->Result<(AssetBundle,Vec<u8>),Fault>{
    use exact_game_asset::AssetFamily;
    let fault=|why:String|Fault::new("A-bundle",why,"supply a valid baked catalogue and its records");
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
            1=>return Err(fault(format!("missing record {:016x}",state[2]))),
            11..=14=>{
                let why=["invalid model picture record","expected an uncompressed RGBA8 model picture record",
                    "missing mip level in model picture record","invalid ASTC 4x4 mip chain"][(c-11)as usize];
                return Err(Fault::new("A-model-picture",why.into(),"supply a valid uncompressed RGBA8 model picture record"));
            }
            2826=>return Err(fault("asset bundle encode refused: E0826".into())),
            _=>return Err(fault(format!("invalid baked catalogue: E{c:04}"))),
        }
    }
    rows.truncate(state[3]as usize);
    let mut order=vec![0;state[4]as usize];
    let mut wire=vec![];
    let mut need=[0];
    loop{
        let c=ab_bridge::ga_encode_bundle(&work,&families,&rows,&mut order,&mut wire,&mut need).unwrap();
        if c==838 && need[0]>wire.len()as u64{wire.resize(need[0]as usize,0);continue;}
        if c!=0{return Err(fault(format!("asset bundle encode refused: E{c:04}")));}
        break;
    }
    let mut counts=[0;2];
    let c=ab_bridge::ga_bundle(&wire,&mut families,&mut rows,&mut counts).unwrap();
    if c!=0{return Err(fault(format!("asset bundle decode refused: E{c:04}")));}
    let copy=|r:&[u64]|wire[r[1]as usize..(r[1]+r[2])as usize].to_vec();
    let families=families.chunks_exact(3).take(counts[0]as usize).map(|r|AssetFamily{
        encoding:[Encoding::Rgba8,Encoding::Astc4x4][r[0]as usize],catalogue:copy(r)
    }).collect();
    let records=rows.chunks_exact(3).take(counts[1]as usize).map(|r|(r[0],copy(r))).collect();
    Ok((AssetBundle{families,records},wire))
}
