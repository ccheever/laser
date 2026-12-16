def patch(src):
    path=src/'lib.rs'
    s=path.read_text()
    a=s.index('impl Extras for KindList')
    b=s.index('pub(crate) fn has_fault',a)
    body=s[a:b].replace('impl Extras for KindList', '''impl KindList {
    fn mask(&self)->u32{
        self.0.iter().enumerate().fold(0,|m,(i,v)|m|((v.is_some() as u32)<<i))
    }
    fn plan(&self,sync:bool)->impl Iterator<Item=usize> + 'static {
        crate::g2::g2_kinds(self.mask(),sync).unwrap().to_le_bytes().into_iter()
            .take_while(|&tag|tag!=0).map(|tag|usize::from(tag-1))
    }
}
impl Extras for KindList''')
    body=body.replace('for kind in self.0.iter_mut().flatten() {','for i in self.plan(false) { let kind=self.0[i].as_mut().unwrap();')
    body=body.replace('for kind in self.0.iter().flatten() {','for i in self.plan(false) { let kind=self.0[i].as_ref().unwrap();')
    body=body.replace('let (first, rest)','let plan=self.plan(true); let (first, rest)').replace('for kind in rest.iter_mut().flatten() {','for i in plan {let kind=rest[i-1].as_mut().unwrap();')
    body=body.replace('self.0[tag as usize].get_or_insert_with(make)', '''let slot=crate::g2::g2_kind_slot(self.mask(),tag as u32,false).unwrap();
        self.0[slot as usize-1].get_or_insert_with(make)''')
    body=body[:body.index('let slot = &mut self.0')] + '''let slot=crate::g2::g2_kind_slot(self.mask(),KindTag::Pixel as u32,true).unwrap();
        if slot==0 {return false;}
        self.0[slot as usize-1]=Some(kind);
        true
    }
''' + body[body.index('    #[cfg(debug_assertions)]',body.index('fn set_pixel')):]
    s=s[:a]+body+s[b:]
    s=s.replace('let pipe = if key < sort::ALPHA_KEYS.start {','let pipe = if crate::g2::g2_draw(true,key).unwrap()==1 {')
    start=s.index('        if self.fault(Fault2d::FullResort)')
    s=s[:start]+'''
        let mut quad=vec![0;48];
        let mode=crate::g2::g2_registration(cfg!(debug_assertions),self.faults(),&mut quad).unwrap();
        match mode&3 {
            1=>r.poses(),
            2=>r.pose_order(|sort,_|sort),
            0=>r.pose_order_y(|sort,pose|sort::rekey_y(sort,pose.translation.y)),
            _=>unreachable!(),
        }
''' +s[s.index('        let mut parts = shader::Parts',start):]
    s=s.replace('if self.fault(Fault2d::BilinearPlacement) {','if mode&4!=0 {')
    s=s[:s.index('        let mut quad = Vec::with_capacity(QUAD.len()')] + s[s.index('        let quad = r.geometry'):]
    path.write_text(s[:s.index('        pass.draw(Batch::new(opaque, quad)')]+'''
        for tag in crate::g2::g2_draw(false,0).unwrap().to_le_bytes() {
            match tag {
                0=>break,
                1=>pass.draw(Batch::new(opaque,quad).keys(sort::OPAQUE_KEYS)),
                2=>pass.draw(self.particle_batch(Batch::new(alpha,quad).keys(sort::ALPHA_KEYS),Blend::Alpha)),
                3=>pass.draw(self.particle_batch(Batch::new(add,quad).keys(sort::ADD_KEYS),Blend::Add)),
                _=>unreachable!(),
            }
        }
    }
''' +s[s.index('    fn layer(&mut self, binding:'):])
