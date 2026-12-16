"""Supply route storage. K owns membership, the dense slot cursor and the lookup order."""

def install(src):
    def change(p,old,new):
        s=p.read_text()
        assert s.count(old)==1,(p,old)
        p.write_text(s.replace(old,new))

    file=src/'renderer.rs'
    change(file, 'pub(crate) producer_of: KeyMap<u64, u32>,','pub(crate) producer_of: SlotRoutes,')
    change(file,'    arrival: bool,\n','')
    change(file,'            arrival: false,\n','')
    change(file, 'producer_of: KeyMap::new(),', 'producer_of: SlotRoutes::new(identity),')
    change(file, 'self.slots.len() as u32,self.identity', 'self.producer_of.next(),self.identity')
    change(file, 'self.post = Some((self.slots.len(), hooks))', 'self.post = Some((registered.header.owner as usize, hooks))')
    change(file, 'if let Some(&taken) = self.producer_of.get(*id) {',
           'if let Some(taken) = self.producer_of.bind(registered.header,*id) {')
    change(file, '            self.producer_of.set(*id, self.slots.len() as u32);\n','')
    change(file, 'self.arrival |= crate::rc_native::rc_registration_has(registered.header,1).unwrap();',
           'assert!(crate::rc_native::rc_slot_commit(&mut self.producer_of.header,registered.header).unwrap());')
    with file.open('a') as f:
        f.write('''
pub(crate) struct SlotRoutes {
    header: crate::rc_native::RcSlotTable,
    rows: Vec<crate::rc_native::RcSlotRoute>,
}
impl SlotRoutes {
    fn new(identity: u64) -> Self {
        Self { header: crate::rc_native::rc_slots_new(identity).unwrap(), rows: Vec::new() }
    }
    pub(crate) fn next(&self) -> u32 {
        self.header.slots.try_into().expect("producer slots fit u32")
    }
    pub(crate) fn get(&self, id: u64) -> Option<u32> {
        crate::rc_native::rc_slot_find(&self.header,&self.rows,id).unwrap().try_into().ok()
    }
    pub(crate) fn contains_key(&self, id:u64) -> bool { self.get(id).is_some() }
    fn bind(&mut self, producer: crate::rc_native::RcRegistrationState, id: u64) -> Option<u32> {
        self.rows.resize(self.header.used as usize + 1, Default::default());
        let answer=crate::rc_native::rc_slot_bind(&mut self.header,&mut self.rows,producer,id).unwrap();
        assert!(answer<=1u64<<32, "foreign or stale producer");
        answer.try_into().ok()
    }
}
''')
    file=src/'adding.rs'
    change(file,'renderer.slots.len() as u32','renderer.producer_of.next()')
    change(file,'self.0.slots.len() as u64','self.0.producer_of.next() as u64')
    change(file,'self.0.slots.len() as u32','self.0.producer_of.next()')
    file=src/'renderer/sync.rs'
    change(file,'self.gpu.external = self.arrival;', 'self.gpu.external = self.producer_of.header.external != 0;')
    file=src/'rows.rs'
    change(file,'use exact_game_core::data::KeyMap;','')
    change(file,'&KeyMap<u64, u32>','&crate::renderer::SlotRoutes')
    change(file,'producer_of.get(row.key().1).copied()','producer_of.get(row.key().1)')
    from pathlib import Path
    import runpy
    runpy.run_path(str(Path(__file__).parent/'adapter/session.py'))['install'](src)
