"""Connect the provider and consumer in disposable Rust only."""
from .install import read,replace
from pathlib import Path as P

def visits(src):
    path=src/'routing.rs'
    text=path.read_text()
    if 'visits: Vec<' not in text:
        # Use the routes group's inspector adapter with the same seven
        # control words. Its row mirror is removed below in both builds.
        entries=P('../routes/oracle/adapter/entries.rs').read_text()
        entries=entries[entries.index('#[derive(Default)]'):]
        text=text.replace('use exact_scene::{Entry, Presentation, Rows};','use exact_scene::{Entry, Rows};')
        text=replace(text,'#[derive(Default)]','/// The location table',entries.replace('k::','ce_bindings::')+'\n')
        text=replace(text,'fn scene_presentation','/// A committed router','')
        text=replace(text,'    #[cfg(exact_native)]\n    let mut modal_group_counts','    Some((url, entries))',read('route_input'))
        text=replace(text,'        if let Some(held) = entries.inspector','        (*url, *entries)', '''
        if let Some(held)=entries.inspector(){
            let live=session.reader().get(held.slot).map(|_|0);
            next.place(1,held,0,live,true);
        }
''')
        text=text.replace('self.view.entries.inspector','self.view.entries.inspector()')
        text=text.replace('self.view.entries.detach(held.visit);','self.view.entries.place(2,held,0,None,false);')
        text=replace(text,'        let Some((detail, top))','        self.view.covered.clear();','''
        let shown=self.view.scene.snapshot().rows::<Entry>().get(&visit).map(|p|p.0.node);
        let entries=&mut self.view.entries;
        let report=Inspector{visit,detail:entries.state[2],slot};
        if !entries.place(0,report,owner.node,shown,attached){return Verdict::Idle}
''')
    else:
        text=replace(text,'    for v in &entries.visits {','    Some((url?,entries))','''
    for url in urls {
        entries.lengths.push(url.len() as u32);
        entries.pool.extend_from_slice(url.as_bytes());
    }
''')
    text=replace(text,'    pub rows: Rows<Entry>,','    visits: Vec<','''    lengths: Vec<u32>,
    pool: Vec<u8>,
    pub(super) ''').replace('pub(super)     visits:', 'pub(super) visits:')
    text=replace(text,'        let row = self.visits[at as usize - 1];','        true\n','')
    path.write_text(text+'\n'+read('visit_output'))
    path=src/'native.rs'
    text=path.read_text().replace('pushed: &BTreeSet<u64>', 'pushed: &crate::routing::Entries')
    text=text.replace('pushed.iter().copied().collect()', 'pushed.visits.iter().filter(|r|r.pushed!=0).map(|r|r.id).collect()')
    path.write_text(text)

def epoch(src):
    path=src/'state.rs'
    text=path.read_text().replace('    pub(super) last: Option<publication::Projection>,', '''    pub(super) epoch: publication::Epoch,
    pub(super) last: Option<publication::Projection>,''')
    text=text.replace('            last: None,','            epoch: Default::default(),\n            last: None,')
    text=text.replace('if let Some((e, _)) = self.entries.rows.get(&visit) {\n                        if e.modal_group',
                      'if let Some(e) = self.entries.at(visit) {\n                        if e.group')
    text=text.replace('self.entries.rows.is_empty()', 'self.entries.visits.is_empty()')
    text=text.replace('in &self.entries.rows {','in &self.entries.projected(&[]) {')
    path.write_text(text)
    path=src/'publish.rs'
    text=path.read_text().replace('&self.view.entries.pushed','&self.view.entries').replace('&self.view.entries.rows','&self.view.entries')
    # The structural install callback runs only after scene acceptance.
    text=text.replace('                            self.view.numbers = numbers;', """
                            let token=self.view.epoch.offer(self.view.generation,self.view.last.as_ref().unwrap())?;
                            self.view.epoch.finish(token,self.view.generation,true)?;
                            self.view.numbers=numbers;""")
    text=text.replace('            built.install(core, &mut self.view.numbers, last)?;',"""
            built.install(core, &mut self.view.numbers, last)?;
            let token=self.view.epoch.offer(self.view.generation,last)?;
            self.view.epoch.finish(token,self.view.generation,true)?;""")
    for call in ['self.view.scene.walked_from(base, tables)', 'self.view.scene.make(held, &projection.tables)']:
        marker='        #[allow(unused_mut)]\n        let mut next = '+call+'?;'
        assert text.count(marker)==1,call
        text=text.replace(marker,'''        let token=self.view.epoch.offer(self.view.generation,&projection)?;
        let encoded='''+call+''';
        self.view.epoch.finish(token,self.view.generation,encoded.is_ok())?;
        #[allow(unused_mut)]
        let mut next=encoded?;''')
    text=text.replace('        self.view.numbers = numbers;\n        self.view.last = Some(projection);',
                      '        (self.view.numbers,self.view.last)=(numbers,Some(projection));')
    path.write_text(text)

def integrated_owners(src):
    """The lead's aggregate archive exports only the stateless ABI."""
    import os,runpy
    package=src.parent
    if not (package/'ce-bindings').is_dir():
        return
    import providers
    abi=P(os.environ['CE_ABI'])
    link=runpy.run_path('../oracle/adapter/landed.py')['link']
    for name,source,owner in [('ledger',providers.ledger(),'CeProjectionEpoch'),
                              ('dimensions',read_k('intrinsics'),'CeProjectionSizes')]:
        path=abi/(name+'.lsrk')
        path.write_text(source)
        link(abi,package,name,path,'ce_projection_'+name+'_',owner)
    path=src/'image_sizes.rs'
    path.write_text(path.read_text().replace('ce_bindings::host::Session','ce_bindings::dimensions::host::Session'))

def read_k(name):
    return P(name+'.lsrk').read_text()
