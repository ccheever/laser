"""Connect publication and projection in the disposable engine."""
from adapter.install import part, section
from projection.oracle.adapter.install import images, publication, structure, read
from projection.oracle.adapter.loans import epoch

def visits(engine, src):
    # Keep the publication controller as the route producer, but hand
    # projection its native visit slice, control words and URL pool.
    path=src/'routing.rs'
    entries=(engine/'routes/oracle/adapter/entries.rs').read_text()
    inspector=entries[entries.index('#[derive(Clone, Copy)]\nstruct Inspector'):]
    assert inspector.count('        at != 0')==1
    inspector=inspector.replace('        at != 0','''        #[cfg(test)]
        if at!=0 {self.rows=self.projected(&[]);}
        at != 0''')
    text=section(path.read_text(),'#[derive(Default)]','/// The location table','''
#[derive(Default)]
pub(super) struct Entries {
    // Unmodified engine fuzz tests inspect this field directly.
    #[cfg(test)]
    pub rows: Rows<Entry>,
    pub(super) visits: Vec<ce_bindings::CeRoutesVisit>,
    lengths: Vec<u32>,
    pool: Vec<u8>,
    state: [u64;7],
}
'''+inspector.replace('k::','ce_bindings::').replace('self.rows.visits','self.visits'))
    rows=part('route_rows').split('    for (v,span) in rows')[0]
    text=section(text,part('route_rows'),'    Some((url, entries))',rows+'''
    entries.lengths=lengths;
    entries.pool=bytes.into_bytes();
    entries.state=ctrl;
    rows.truncate(ctrl[0] as usize);
    entries.visits=rows;
    #[cfg(test)]
    {entries.rows=entries.projected(&[]);}
''')
    text=section(text,'        if let Some(held) = entries.inspector','        (*url, *entries)','''
        if let Some(held)=entries.inspector(){
            let live=session.reader().get(held.slot).map(|_|0);
            next.place(1,held,0,live,true);
        }''')
    text=text.replace('self.view.entries.inspector','self.view.entries.inspector()')
    text=text.replace('self.view.entries.detach(held.visit);','self.view.entries.place(2,held,0,None,false);')
    text=section(text,'        let Some((detail, top))','        self.view.covered.clear();','''
        let shown=self.view.scene.snapshot().rows::<Entry>().get(&visit).map(|p|p.0.node);
        let entries=&mut self.view.entries;
        let report=Inspector{visit,detail:entries.state[2],slot};
        if !entries.place(0,report,owner.node,shown,attached){return Verdict::Idle}''')
    path.write_text(text+'\n'+read('visit_output'))
    path=src/'native.rs'
    text=path.read_text().replace('pushed: &BTreeSet<u64>', 'pushed: &crate::routing::Entries')
    text=text.replace('pushed.iter().copied().collect()', 'pushed.visits.iter().filter(|r|r.pushed!=0).map(|r|r.id).collect()')
    path.write_text(text)

def project(engine,src,stock):
    for name in ['publication.rs','publication/structure.rs','image_sizes.rs','native.rs']:
        (src/name).write_bytes((stock/name).read_bytes())
    visits(engine,src)
    # Let the provider wrap the same encoder result as publication.
    # Unwrap only after both owners have seen the outcome.
    path=src/'publish.rs'
    text=path.read_text()
    wrapped={}
    for call in ['self.view.scene.walked_from(base, tables)','self.view.scene.make(held, &projection.tables)']:
        pos=text.index('let encoded='+call+';')
        start=text.rindex('let mut next = ',0,pos)+len('let mut next = ')
        end=text.index('};',pos)+1
        block=text[start:end]
        assert block.count('accept(id,encoded)?')==1
        wrapped[call]=block.replace('accept(id,encoded)?','accept(id,encoded)')
        text=text[:start]+call+'?'+text[end:]
    path.write_text(text)
    epoch(src)
    text=path.read_text()
    for call,block in wrapped.items():
        assert text.count('let encoded='+call+';')==1
        text=text.replace('let encoded='+call+';','let encoded='+block+';')
    path.write_text(text)
    images(src)
    publication(src)
    structure(src)
    for name in ['publication.rs','publication/structure.rs','image_sizes.rs','state.rs','native.rs','publish.rs','routing.rs']:
        path=src/name
        path.write_text(path.read_text().replace('ce_bindings::host::','publish_k::sizes::host::').replace('ce_bindings::','publish_k::'))
