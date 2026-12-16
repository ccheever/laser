impl ShaderKeys {
    pub fn encode(&self)->Vec<u8>{
        let mut bytes=vec![0;12];
        assert_eq!(k::rc_bundle_begin(self.0.len().try_into().unwrap(),&mut bytes).unwrap(),12);
        for (selection,row) in &self.0{
            let start=bytes.len();
            bytes.resize(start+48+selection.name.len()+4*selection.words.len(),0);
            let n=k::rc_bundle_append(selection.name.as_bytes(),&selection.words,&row.key.0,row.text,&mut bytes[start..]).unwrap();
            assert_eq!(n as usize,bytes.len()-start);
        }
        bytes
    }
    pub fn decode(bytes:&[u8])->Result<(Self,&[u8]),String>{
        let end=k::rc_bundle_end(bytes).unwrap() as usize;
        if end==0 {return Err("malformed shader key table; fix: rebuild the game's shader bundle".into())}
        let mut map=BTreeMap::new();
        let mut pos=12;
        while pos<end {
            let pair=k::rc_bundle_row(bytes,pos as u32).unwrap();
            let words_at=pair as u32 as usize;
            let key_at=(pair>>32) as usize;
            let name=String::from_utf8(bytes[pos+4..words_at-4].to_vec()).unwrap();
            let words=bytes[words_at..key_at].chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap())).collect();
            let key=ShaderKey(bytes[key_at..key_at+32].try_into().unwrap());
            let text=u64::from_le_bytes(bytes[key_at+32..key_at+40].try_into().unwrap());
            map.insert(Selection{name,words},Row{key,text});
            pos=key_at+40;
        }
        Ok((Self(map),&bytes[end..]))
    }
    pub(crate) fn find(&self,selection:&Selection)->Option<Row>{
        let table=self.encode();
        let mut query=vec![0;60+selection.name.len()+4*selection.words.len()];
        assert_eq!(k::rc_bundle_begin(1,&mut query).unwrap(),12);
        assert_ne!(k::rc_bundle_append(selection.name.as_bytes(),&selection.words,&[0;32],0,&mut query[12..]).unwrap(),0);
        let offset=k::rc_shader_keys_key(&table,&query).unwrap() as usize;
        (offset!=0).then(||Row{key:ShaderKey(table[offset..offset+32].try_into().unwrap()),
            text:u64::from_le_bytes(table[offset+32..offset+40].try_into().unwrap())})
    }
    pub fn key(&self,selection:&Selection,text:&str)->Result<ShaderKey,String>{
        let held=self.find(selection);
        let row=held.as_ref();
        let key=row.map_or(&[][..],|r|&r.key.0[..]);
        let code=k::rc_key_check(row.is_some(),cfg!(exact_baked_shaders),cfg!(debug_assertions),cfg!(not(target_arch="wasm32")),
            row.map_or(0,|r|r.text),key,text.as_bytes()).unwrap();
        match code {
            0=>Ok(row.unwrap().key),
            1=>Err(format!("{} is not in the game's shader bundle, and this executor runs only baked shaders; fix: rebuild the game's shader bundle (gpu/census README, \"A game's shader bundle\")",named(selection))),
            2=>Err(format!("{} was baked from other text than this build assembles: the game's shader bundle is stale; fix: rebuild it (gpu/census README, \"A game's shader bundle\")",selection.name)),
            3=>Err(format!("{} is keyed for another text than this build assembles: the game's shader bundle is stale or altered; fix: rebuild it (gpu/census README, \"A game's shader bundle\")",named(selection))),
            _=>unreachable!(),
        }
    }
}
