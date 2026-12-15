from pathlib import Path

def patch(src):
    p=src/'pictures.rs'
    s=p.read_text()
    s=s[:s.index('        for (filter, count)')]+'''
        let plan=crate::g2::g2_shelf_plan(pools[0],pools[1],WAIT,false).unwrap();
        if plan&1!=0 {self=self.layers(Filter::Nearest,pools[0],[side,side]);}
        if plan&2!=0 {self=self.layers(Filter::Linear,pools[1],[side,side]);}
        if plan&4!=0 {self.arrays().shelve(shelf.clone());}
        if plan&8!=0 {
''' + s[s.index('            self.arrays()\n                .waiting'):]
    s=s.replace('''        arrays.shelve(shelf.clone());
        arrays.keep_atlas(texture.0, size);
        if WAIT {''','''        let plan=crate::g2::g2_shelf_plan(0,0,WAIT,true).unwrap();
        if plan&4!=0 {arrays.shelve(shelf.clone());}
        if plan&16!=0 {arrays.keep_atlas(texture.0,size);}
        if plan&8!=0 {''')
    s=s[:s.index('    let own = entry.filter')]+'''
    let grid=entry.as_ref().and_then(|e|match e.cells{Cells::Grid(grid)=>Some(grid),_=>None});
    let [w,h]=grid.unwrap_or_default();
    let tag=crate::g2::g2_kept_grid(entry.is_some(),entry.as_ref().is_some_and(|e|e.place==Place::Own),grid.is_some(),w,h).unwrap();
    if tag==0 {
''' +s[s.index('        panic!("a producer keeps'):]
    s=s[:s.index('    let grid = match e.cells')]+'''
    (entry.unwrap().size,[tag as u32,(tag>>32) as u32])
}
''' +s[s.index('struct PictureSets'):]
    s=s[:s.index('            let found = |p: &PreparedSet|')]+'''
            let existing:Vec<_>=self.prepared.iter().map(|s|u32::from(s.id.get())).collect();
            let computed=self.computed.first().and_then(|c|c.find(set.id));
            let past=crate::g2::g2_picture_past(size[0],set.at,set.id.get().into(),computed.is_some(),&existing).unwrap();
            if past==u64::MAX {refusal::glyph_set_id(set.id.get());}
            let past=past.try_into().unwrap();
''' +s[s.index('            let n = self.prepared.len();'):]
    s=s[:s.index('fn prepared(set:')]+Path(__file__).with_name('picture_set.rs').read_text()+s[s.index('impl crate::SyncState'): ]
    s=s[:s.index('        match (region, self.layers)')]+'''
        let tag=match region{crate::Region::Cell(_)=>0,crate::Region::Rect{..}=>1,
            crate::Region::Layer{..}=>2,crate::Region::Picture{..}=>3};
        match crate::g2::g2_region_source(tag,self.layers.is_some()).unwrap(){
            2=>self.layers.unwrap().place(region,flip,pivot),
''' +s[s.index('            _ => {\n                let (uv, sample)'):]
    s=s[:s.index('        Some(crate::encode_payload(')]+'''
        let mut dst=[0;48];
        assert!(crate::g2::g2_picture_payload(pivot.x.to_bits(),pivot.y.to_bits(),
            u32::from_le_bytes(sample),kind,&uv.map(f32::to_bits),&mut dst).unwrap());
        Some(dst)
    }
}
''' +s[s.index('pub(crate) fn pending_particle()'):]
    p.write_text(s)
