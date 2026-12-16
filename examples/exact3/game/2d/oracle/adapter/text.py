from pathlib import Path

def patch(src):
    p=src/'text.rs'
    s=p.read_text()
    def sub(a,b,t):
        nonlocal s
        i=s.index(a)
        s=s[:i]+t+'\n'+s[s.index(b,i):]
    sub('pub(crate) struct PreparedSet {','pub(crate) struct Prepared {',"""
pub(crate) struct PreparedSet {
    pub id: GlyphSetId,
    pub line_height: f32,
    pub baseline: f32,
    pub replacement: u32,
    pub glyphs: Box<[u32]>,
    pub kerning: Box<[u32]>,
}
""".lstrip())
    sub('impl Text {','#[derive(Clone)]\npub(crate) struct PreparedSet',Path(__file__).with_name('text_edit.rs').read_text())
    sub('        let found = parts','impl Kind2d for TextState','''
        let (action,at)=crate::sync::seek(parts,&meta,2);
        let found=if matches!(action,6|7){parts.remove(at).1}else{Vec::new()};
        if matches!(action,7|8){parts.shrink_to_fit();}
        found
    }

    fn store_parts(&mut self,meta:PayloadId,parts:Vec<u32>){
        match crate::sync::seek(&self.parts,&meta,1){
            (5,i)=>self.parts[i]=(meta,parts),
            (4,i)=>self.parts.insert(i,(meta,parts)),
            _=>unreachable!()
        }
    }
}
''')
    s=s.replace('if !self.active {','if crate::g2::g2_text_source(self.active,0).unwrap()==0 {')
    s=s.replace('if value.set == GlyphSetId::BUILTIN {','if crate::g2::g2_text_source(self.active,value.set.get().into()).unwrap()==1 {')
    sub('            let scale = value.size / source.line_height();','            let style = sprites.glyph_style','')
    sub('                let [x, y, w, h] = laid.glyph.cell;','                sprites.put_glyph(','''
                let mut data=[0;7];
                assert!(crate::g2::g2_text_record(value.size.to_bits(),source.line_height().to_bits(),
                    self.atlas_size[0],self.atlas_size[1],laid.replacement,&laid.glyph.cell,&mut data).unwrap());
                let f=data.map(f32::from_bits);''')
    sub('                        aux: u8::from(laid.replacement)','                        offset: [laid.at.x','''
                        aux:data[6] as u8,word0:value.colour,size_pivot:[f[4],f[5],0.0,0.0],
                        uv:[f[0],f[1],f[2],f[3]],''')
    s=s.replace('let [x0, y0, x1, y1] = summary.rect;','''let mut info=[0;5];
            assert!(crate::g2::g2_text_meta(summary.characters.into(),summary.lines.into(),summary.replaced.into(),
                &summary.rect.map(f32::to_bits),&mut info).unwrap());
            let [_,w,h,x0,y0]=info.map(f32::from_bits);''')
    s=s.replace('[summary.characters, summary.lines, summary.replaced, 0]','info[0].to_le_bytes()').replace('[x1 - x0, y1 - y0, 0.0, 0.0]','[w,h,0.0,0.0]')
    s=s.replace('if !parts.contains(&part) {','if crate::g2::g2_old_part(part,&parts).unwrap() {')
    s=s.replace('pub(crate) struct Prepared {','pub(crate) struct Prepared { directory:Vec<u32>,')
    s=s.replace('struct CustomSetsState {','struct CustomSetsState { directory:Vec<u32>,')
    s=s.replace('prepared: Vec::new(),','prepared: Vec::new(),directory:Vec::new(),')
    s=s.replace('self.prepared = prepared.sets;', 'self.directory=prepared.directory; self.prepared=prepared.sets;')
    sub('        self.prepared\n            .iter()', '            .map(|s| s as &dyn GlyphSource)', """
        let at=crate::g2::g2_set_lookup(&self.directory,id.get().into()).unwrap();
        self.prepared.get(at as usize)""")
    p.write_text(s[:s.rindex('        self.parts\n            .binary_search_by_key')]+'''
        match crate::sync::seek(&self.parts,&meta,0){
            (3,i)=>Some(self.parts[i].1.clone()),
            (2,_)=>None,
            _=>unreachable!()
        }
    }
}
''')
