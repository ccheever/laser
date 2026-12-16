fn encode_table(keys:&ShaderKeys)->Vec<u8>{
    let mut out=vec![0;12];
    assert_eq!(k::rc_bundle_begin(keys.0.len().try_into().unwrap(),&mut out).unwrap(),12);
    for (s,r) in &keys.0 {
        let start=out.len();
        let size=s.name.len()+4*s.words.len()+48;
        out.resize(start+size,0);
        let n=k::rc_bundle_append(s.name.as_bytes(),&s.words,&r.key.0,r.text,&mut out[start..]).unwrap();
        assert_eq!(n as usize,size);
    }
    out
}

fn decode_table(bundle:&[u8])->Result<(ShaderKeys,&[u8]),String>{
    let end=k::rc_bundle_end(bundle).unwrap() as usize;
    if end==0 {
        return Err("malformed shader key table; fix: rebuild the game's shader bundle".to_string());
    }
    let mut map=ShaderKeys::default();
    let mut pos=12;
    while pos<end {
        let offsets=k::rc_bundle_row(bundle,pos as u32).unwrap();
        let key=(offsets>>32) as usize;
        let words=offsets as u32 as usize;
        let selection=Selection{
            name:std::str::from_utf8(&bundle[pos+4..words-4]).unwrap().to_owned(),
            words:bundle[words..key].chunks_exact(4).map(|w|u32::from_le_bytes(w.try_into().unwrap())).collect()
        };
        let row=Row{
            key:ShaderKey(bundle[key..key+32].try_into().unwrap()),
            text:u64::from_le_bytes(bundle[key+32..key+40].try_into().unwrap())
        };
        map.0.insert(selection,row);
        pos=key+40;
    }
    Ok((map,&bundle[end..]))
}
