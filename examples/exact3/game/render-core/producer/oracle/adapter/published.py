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
    # The registration owns no Rust hook table. Only a consumer that
    # invokes the foreign implementation resolves a tag to its function.
    edit(src,'producer',"    pub layers: Option<&'static crate::layers::LayerHooks>,\n",'')
    edit(src,'producer',"    pub post: Option<&'static crate::post::PostHooks>,\n",'')
    edit(src,'producer','pass.post.is_some(),self.post.is_some(),all,',
        'pass.post.is_some(),k::rc_post_actions(self.hooks).unwrap()&4!=0,all,')
    p=src/'producer.rs'
    p.write_text(p.read_text()+'''
impl Registered {
    pub(crate) fn post_hooks(&self)->Option<&'static crate::post::PostHooks> {
        match k::rc_post_actions(self.hooks).unwrap() {
            0=>None,4=>Some(&crate::post::HOOKS),5=>Some(&crate::post::LIT),
            6=>Some(&crate::post::MULTI),7=>Some(&crate::post::MULTI_LIT),
            _=>unreachable!(),
        }
    }
    pub(crate) fn layer_hooks(&self)->Option<&'static crate::layers::LayerHooks> {
        match self.hooks.layers {
            0=>None,1=>Some(&crate::layers::LAYERS),2=>Some(&crate::layers::MIPS),
            _=>unreachable!(),
        }
    }
}
''')
    for name in ('renderer/world','renderer/sync'):
        edit(src,name,'slot.registered.post.is_some()','slot.registered.post_hooks().is_some()')
    edit(src,'renderer','if let Some(hooks) = registered.post {','if let Some(hooks) = registered.post_hooks() {')
    for name in ('renderer','gpu/pipelines'):
        edit(src,name,'if let Some(hooks) = registered.layers {','if let Some(hooks) = registered.layer_hooks() {')
    # Keep mirrors and the instrumented game-core reach map with assets.
    # The single live element count belongs to the shared descriptor.
    edit(src,'records/geometry','pub elements: u32,','pub shape: k::RcGeometry,')
    edit(src,'records/geometry','let elements=indices.as_ref().map_or(count,|v|v.len() as u32);',
        '''let shape=k::rc_geometry_shape(count,indices.is_some(),indices.as_ref().map_or(0,|v|v.len() as u32)).unwrap();
        let elements=shape.elements;''')
    edit(src,'records/geometry','            elements,\n','            shape,\n')
    for file,field in [('records/geometry','self'),('gpu','g'),('gpu/pipelines','registered'),
                       ('arrival','g'),('batch','geometry')]:
        p=src/(file+'.rs')
        key=field+'.elements'
        assert key in p.read_text()
        p.write_text(p.read_text().replace(key,field+'.shape.elements'))
    edit(src,'producer/registrar','''let geometry = Geometry::new(self.registered.name, layout, vertices, indices);
        self.registered.geometry.push(geometry);
        GeometryId(
            self.registered.geometry.len() as u32 - 1,
            self.registered.header.owner,
            self.registered.header.renderer,
        )''','''let r=&mut self.registered;
        let mut geometry=Geometry::new(r.name,layout,vertices,indices);
        let id=k::rc_geometry_issue(&mut geometry.shape,r.book.owner,r.geometry.len().try_into().unwrap()).unwrap();
        r.geometry.push(geometry);
        GeometryId(id.index,id.owner,id.renderer)''')
    # Only the current uniform command and its tail are on loan. Keep
    # Writer::arena's offset limit, including a last write across 4 GiB.
    edit(src,'gpu','w.write(globals, 0, bytes);','''use crate::rc_native as k;
        let mut tail=k::rc_writer_new(0,0).unwrap();
        tail.written=w.written;
        let n=u32::try_from(bytes.len()).unwrap();
        let at=k::rc_writer_buffer(&mut tail,1,n,n).unwrap();
        assert_eq!(at,0,"uniform reservation");
        if tail.count==0 {return;}
        let range=w.arena(&bytes[..tail.length as usize]);
        w.written=tail.written;
        w.push(Command::WriteBuffer{buffer:globals,offset:0,bytes:range});''')
