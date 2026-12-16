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
    s=s.replace('held: Vec<(u32, u32, Users)>,','held: Vec<k::RcPayloadLease>, users: Vec<Users>,')
    s=s.replace('held: Vec::new(),','held: Vec::new(),users: Vec::new(),')
    i=s.index('        let held = self.held.get_mut(id.index')
    j=s.index('    /// One more than the highest payload',i)
    s=s[:i]+'''        let raw=k::RcPayloadId{index:id.index,len:id.len,generation:id.generation,owner:id.owner,renderer:id.renderer};
        if !k::rc_lease_named(&self.held,&raw).unwrap(){return None}
        self.users.get_mut(id.index as usize)
    }

'''+s[j:]
    i=s.index('    pub fn allocate(&mut self, len:')
    j=s.index('        self.runs.give(id.index, id.len);',i)
    s=s[:i]+'''    fn issue(&mut self, index:u32, len:u32, owner:u32, renderer:u64) -> PayloadId {
        let held=self.held.len() as u32;
        let extent=k::rc_payload_extent(held,index,len).unwrap() as usize;
        self.held.resize(extent,Default::default());
        self.users.resize_with(extent,Users::new);
        let store=k::RcRecords{producer:owner,scope:0,epoch:renderer};
        let id=k::rc_lease_issue(&mut self.held,held,index,len,store).unwrap();
        PayloadId{index:id.index,len:id.len,generation:id.generation,owner:id.owner,renderer:id.renderer}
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
        if !k::rc_lease_give(&mut self.held,id.index).unwrap(){crate::refusal::payload_generations();}
'''+s[j:]
    assert 'self.free.pop_first()' not in s and 'KeySet' not in s
    p.write_text(s.replace('KeyMap, OrderedMap','KeyMap')+'\n#[cfg(all(test, not(debug_assertions)))] use exact_game_core::data::{KeySet,OrderedMap};\n')
