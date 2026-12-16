"""Apply the shared declarations at the boundary with the existing providers."""
def edit(src,file,before,after):
    p=src/(file+'.rs')
    s=p.read_text()
    assert s.count(before)==1,(file,before)
    p.write_text(s.replace(before,after))

def install(src):
    edit(src,'records','impl Payloads {','''impl Payloads {
    pub(crate) fn producer_loan(&self, index:u32) -> Option<&(k::RcPayloadLease,Users)> {
        self.held.get(index as usize)
    }
''')
    p=src/'producer/sync.rs'
    s=p.read_text()
    i=s.index('        let named = self\n            .store')
    j=s.index('        if k::rc_records_release',i)
    s=s[:i]+'''        let id=k::RcPayloadId{index:payload.index,len:payload.len,owner:payload.owner,
            renderer:payload.renderer,generation:payload.generation};
        let named=self.store.payloads.producer_loan(id.index)
            .filter(|(lease,_)|k::rc_sync_payload(&id,*lease).unwrap())
            .map(|(_,users)|Self::references(users));
'''+s[j:]
    s=s.replace('self.poses.named(range).map(|named| named.values().sum())',
        'self.poses.named(range).map(|users|Self::references(users))')
    i=s.index('        match k::rc_token_owner(self.renderer,geometry.2')
    j=s.index('        let vertices =',i)
    s=s[:i]+'''        let id=k::RcGeometryId{index:geometry.0,owner:geometry.1,renderer:geometry.2};
        let index=match k::rc_sync_geometry(id,self.renderer,self.owner,self.faults[3]).unwrap(){
            0x100000001=>crate::refusal::foreign_renderer(),
            0x100000002=>crate::refusal::foreign_geometry(),
            index=>u32::try_from(index).unwrap(),
        };
        let registered=&mut self.geometry[index as usize];
'''+s[j:]
    s=s.replace('(self.owner, geometry.0)','(self.owner, index)')
    p.write_text(s+'''
impl Records<'_> {
    fn references(users:&crate::records::Users)->u32 {
        let counts:Vec<_>=users.values().copied().collect();
        k::rc_sync_users(&counts).unwrap().try_into().expect("record count fits u32")
    }
}
''')
