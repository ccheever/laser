def install(src):
    p=src/'records.rs'
    s=p.read_text()
    # Slots already uses the K runs allocator. Let it choose the least
    # hole and the visible prefix instead of duplicating both in Rust.
    s=s.replace('KeyMap, KeySet, OrderedMap','KeyMap, OrderedMap')
    s=s.replace('free: KeySet<u32>,','free: crate::poses::Slots,')
    s=s.replace('free: KeySet::new(),','free: crate::poses::Slots::default(),')
    s=s.replace('self.free.pop_first().unwrap_or(self.rows.len() as u32)','self.free.single()')
    i=s.index('        self.free.insert(index);')
    j=s.index('        let sk = ScopeKey(key.0);',i)
    s=s[:i]+'''        self.free.give(index,1);
        self.rows.truncate(self.free.high() as usize);
'''+s[j:]
    s=s.replace('held: Vec<(u32, u32, Users)>,','held: Vec<(k::RcPayloadLease, Users)>,')
    s=s.replace('id.len,held.0,held.1','id.len,held.0.generation,held.0.length')
    s=s.replace('then_some(&mut held.2)','then_some(&mut held.1)')
    i=s.index('    pub fn allocate(&mut self, len:')
    j=s.index('        self.runs.give(id.index, id.len);',i)
    s=s[:i]+'''    fn issue(&mut self, index:u32, len:u32, owner:u32, renderer:u64) -> PayloadId {
        let extent=k::rc_payload_extent(self.held.len() as u32,index,len).unwrap();
        self.held.resize_with(extent as usize, || (k::rc_payload_vacant().unwrap(),Users::new()));
        let generation=k::rc_payload_issue(&mut self.held[index as usize].0,len).unwrap();
        PayloadId{index,len,generation,owner,renderer}
    }
    pub fn allocate(&mut self,len:u32,owner:u32,renderer:u64)->PayloadId {
        let index=self.runs.run(len);
        self.issue(index,len,owner,renderer)
    }
    pub fn take(&mut self,bytes:&[u8],owner:u32,renderer:u64)->(PayloadId,u64) {
        let index=self.runs.single();
        let id=self.issue(index,1,owner,renderer);
        (id,self.mirror.set(index,bytes))
    }
    pub fn give(&mut self,id:PayloadId){
        let held=&mut self.held[id.index as usize].0;
        let next=k::rc_next_generation(held.generation).unwrap();
        if !k::rc_payload_retire(held,next).unwrap(){crate::refusal::payload_generations();}
'''+s[j:]
    assert 'self.free.pop_first()' not in s and 'KeySet' not in s
    p.write_text(s.replace('KeyMap, OrderedMap','KeyMap')+'\n#[cfg(all(test, not(debug_assertions)))] use exact_game_core::data::{KeySet,OrderedMap};\n')
