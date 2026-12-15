"""Overlay only the paths implemented in K. Each edit names its exact old boundary."""
def apply(src):
    def region(module,start,end,replacement):
        file=src/(module+'.rs')
        code=file.read_text()
        i=code.index(start)
        j=code.index(end,i+len(start))
        file.write_text(code[:i]+replacement+code[j:])
    region('capsule','        self.tick.encode(&mut w);','        for frame in &self.frames','')
    region('capsule','        let mut h = Hasher::new();','\n    }','''        grbindings::ffi::gr_chain(previous,self.tick.0,w.as_bytes(),
            self.hash.is_some(),self.hash.unwrap_or_default(),
            self.emitted.is_some(),self.emitted.unwrap_or_default()).unwrap()''')
    region('events','    match e.kind {','\n}', '''    let kind = match e.kind {
        InputKind::Arguments(_) => 4,
        InputKind::Message(_) => 5,
        _ => 0,
    };
    grbindings::ffi::gr_category(kind,e.player.0).unwrap() as u16''')
    search=src/'search.rs'
    search.write_text(search.read_text().split('pub(crate) fn search(')[0]+
                      (type(src)('oracle/adapter/search.rs')).read_text())
    region('codec','    if count > 0 && least == 0','    Ok(count)', '''    match grbindings::ffi::gr_count(count as u32,left as u64,least as u64).unwrap(){
        956=>return Err(refusal::nothing_held(count,at)),
        929=>return Err(refusal::count(count,at,left)),
        _=>{}
    }
''')
    region('codec','        let mut w = Writer::new();\n        w.raw(MAGIC);','\n    }','''        let mut w=Writer::new();
        for p in self.parts(){p.write(&mut w);}
        let mut bytes=vec![0;w.as_bytes().len()+23];
        let n=grbindings::ffi::gr_encode(&mut bytes,w.as_bytes()).unwrap();
        assert_eq!(n as usize,bytes.len());
        bytes''')
    region('codec','        let mut chain_seen = true;','            match tag {','''        let mut state=grbindings::ffi::gr_parts().unwrap();
        for p in all {
            state=grbindings::ffi::gr_part(&state,p.tag as u32,p.required,p.bytes.len() as u32).unwrap();
            match state.code {
                906=>return Err(refusal::header_fact()),
                908=>return Err(refusal::tick_fact()),
                911=>return Err(refusal::unknown_part(p.tag)),
                _=>{}
            }
            let tag=state.action as u16;
''')
    region('codec','                1..=11 | 13 if','                    records.push', '''                1..=11 | 13 => headers[tag as usize]=Some(p.bytes),
                12=>starting_save=Some(p.bytes),
                20=>{
''')
    region('codec','                    chain_seen = false;','                    let r = records.last_mut()', '''                }
                21..=25 | 256..=511=>{
''')
    region('codec','                41 if p.required','        data::shared_sort_by', '''                41=>crashed=true,
                40=>pending=Some(frame_data(&p.bytes,&_options)?.1),
                255|0=>{},
                _=>unreachable!()
            }
        }
''')
    region('capsule','            let valid = crate::events','                return Err(refusal::invalid_frame', '''            if grbindings::ffi::gr_frame_validate(self.tick().0,self.tag() as u32,e.at.0,
                crate::events::category(e) as u32).unwrap()!=0 {
''')
    region('capsule','        if h.hash_every == 0','        if self.records.windows', '''        match grbindings::ffi::gr_tick_range(h.start_tick.0,h.end_tick.0,h.hash_every).unwrap(){
            915=>return Err(refusal::tick_range()),
            916 if !crate::fault!(_options,IgnoreFoldBound)=>return Err(refusal::hash_ceiling()),
            _=>{}
        }
''')
    region('capsule','            let interval = (r.tick','        if self.pending.iter()', '''            if grbindings::ffi::gr_interval_facts(h.start_tick.0,r.tick.0,h.hash_every,
                !r.frames.is_empty(),r.hash.is_some(),r.emitted.is_some(),r.chain).unwrap()!=0 {
                return Err(refusal::interval_facts());
            }
            anchors+=u64::from(r.hash.is_some());
        }
''')
    region('codec','                        23 if r.hash.is_none()', '                        256..=511 =>', '''                        23=>r.hash=Some(data::decode(&p.bytes).map_err(malformed)?),
                        24=>r.emitted=Some(data::decode(&p.bytes).map_err(malformed)?),
                        25=>r.chain=data::decode(&p.bytes).map_err(malformed)?,
''')
