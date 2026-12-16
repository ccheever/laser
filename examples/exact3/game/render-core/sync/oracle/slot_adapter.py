"""Link the native route arena to the shared slot contract."""
from pathlib import Path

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
        f.write((Path(__file__).parent/'adapter/routes.rs').read_text())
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
    import runpy, sys
    sys.path.insert(0,str(Path(__file__).parent))
    runpy.run_path(str(Path(__file__).parent/'state.py'))['install'](src)
    runpy.run_path(str(Path(__file__).parent/'adapter/session.py'))['install'](src)
    runpy.run_path(str(Path(__file__).parent/'adapter/registration.py'))['install'](src)
