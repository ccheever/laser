def patch(src):
    path=src/'layers.rs'
    s=path.read_text()
    def sub(a,b,t):
        nonlocal s
        i=s.index(a)
        s=s[:i]+t+'\n'+s[s.index(b,i):]
    sub('        if self.pending.is_none() &&','    fn shelf(&self) -> Option<(&Shelf','''
        let waiting=self.pending.is_some();
        let unready=!waiting && self.shelf.as_ref().is_some_and(|s|!s.ready());
        if crate::g2::g2_picture_word(waiting,unready,false,0,0).unwrap()>>32!=0 {refusal::picture_wait();}
        let entry=self.shelf.as_ref().and_then(|s|s.entry(picture.0));
        let (place,layer)=entry.map_or((0,0),|e|(match e.place{
            Place::Own=>1,Place::Nearest=>2,Place::Linear=>3,_=>0,
        },e.layer));
        let kept=self.atlas.as_ref().is_some_and(|k|k.handle==picture.0);
        crate::g2::g2_picture_word(waiting,unready,kept,place,layer).unwrap() as u32
    }
''')
    sub('        let at = match self.glyphs.iter().position','            None => panic!(','''
        let handles:Vec<_>=self.glyphs.iter().map(|g|g.handle).collect();
        let slot=crate::g2::g2_glyph_slot(handle,&handles).unwrap();
        let at=match slot {
            u32::MAX=>None,
            _=>{if slot&256!=0 {self.glyphs.push(Kept::new(handle,size));} Some(slot&255)}
        };
        let at=match at{
            Some(i)=>i,''')
    sub('                if frame & NAMED','                let rect = [r.x','''
                let old=u64::from(pivot.x.to_bits())|(u64::from(pivot.y.to_bits())<<32);
                let xy=crate::g2::g2_picture_pivot(frame,shelf.seeded(ReadSeed::PivotEveryPicture),
                    r.pivot[0] as u32,r.pivot[1] as u32,r.w,r.h,flip[0] as u32|((flip[1] as u32)<<1),old).unwrap();
                *pivot=Vec2::new(f32::from_bits(xy as u32),f32::from_bits((xy>>32) as u32));''')
    sub('        let kept = match binding','\n}\n\nimpl Arrays', '''
        let l=match crate::g2::g2_binding(binding).unwrap(){
            3=>return self.atlas.as_mut().map_or(&mut [],|k|k.pixels.as_mut_slice()),
            idx @ 4..=7=>return self.glyphs.get_mut((idx-4) as usize).map_or(&mut [],|k|k.pixels.as_mut_slice()),
            idx @ 1..=2=>self.layers[(idx-1) as usize].as_mut(),
            _=>None,
        };
        let Some(l)=l else{return &mut [];};
        let mut span=[0;2];
        assert!(crate::g2::g2_layer_window(layer,l.count,l.size[0],l.size[1],&mut span).unwrap());
        &mut l.pixels[span[0] as usize..span[1] as usize]
    }''')
    sub('        let p: &[u8; 48] = posed.payload','        Some(bounds)', '''
        let [colour,meta]=posed.record.words;
        let action=crate::g2::g2_layer_visibility(meta,colour,cfg!(debug_assertions),posed.payload).unwrap();
        if action==0 {return None;}
        let mut bounds=crate::report::local_bounds(posed,self)?;
        if action as u32==2 {bounds.2=((action>>32) as u32).to_le_bytes();}''')
    sub('    renderer.write_layer(NAMES[of(filter)]','\n}', '''
    let plan=crate::g2::g2_layer_write(false,filter==Filter::Linear,layer).unwrap();
    renderer.write_layer(NAMES[plan as u32 as usize],(plan>>32) as u32,rect,rgba);''')
    sub('    match target {','\n}', '''
    let (own,linear,layer,name)=match target{
        Target::Array(s,l)=>(false,s==Sampling::Linear,l,""),
        Target::Own(n)=>(true,false,0,n),
    };
    let plan=crate::g2::g2_layer_write(own,linear,layer).unwrap();
    renderer.write_layer([NAMES[0],NAMES[1],name][plan as u32 as usize],(plan>>32) as u32,rect,rows);''')
    path.write_text(s)
