impl ShaderKeys {
    pub fn encode(&self)->Vec<u8>{
        let mut bytes=vec![0;12];
        assert_eq!(k::rc_bundle_begin(self.0.len().try_into().unwrap(),&mut bytes).unwrap(),12);
        for (selection,row) in &self.0{
            let start=bytes.len();
            bytes.resize(wire_end(start,selection),0);
            let n=k::rc_bundle_append(k::RcSelection { name: 1, words: 0, count: selection.words.len().try_into().unwrap() },selection.name.as_bytes(),&selection.words,&row.key.0,row.text,&mut bytes[start..]).unwrap();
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
            let pair=k::rc_bundle_row(bytes,u32::try_from(pos).unwrap()).unwrap();
            let words_at=usize::try_from(u32::try_from(pair & u64::from(u32::MAX)).unwrap()).unwrap();
            let key_at=usize::try_from(pair >> 32).unwrap();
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
        let query=single(selection,Row{key:ShaderKey([0;32]),text:0});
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
        if code == 0 { return Ok(row.unwrap().key); }
        Err(diagnostic(code,selection))
    }
}

fn diagnostic(code: u32, selection: &Selection) -> String {
    let query = single(selection, Row{key: ShaderKey([0;32]), text:0});
    let n = k::rc_keys_diagnostic(code, &query, &mut []).unwrap();
    assert_ne!(n, 0);
    let mut bytes = vec![0; usize::try_from(n).unwrap()];
    assert_eq!(k::rc_keys_diagnostic(code, &query, &mut bytes).unwrap(), n);
    String::from_utf8(bytes).unwrap()
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn registration_diagnostic(code: u32, name: &str) -> String {
    diagnostic(code, &Selection {name: name.into(), words: Vec::new()})
}
