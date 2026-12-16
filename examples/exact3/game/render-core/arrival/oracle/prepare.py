"""The host holds Rc values and calls producers. K schedules the scope drain."""
def install(src):
    p=src/'arrival.rs'
    s=p.read_text()
    def splice(a,b,v):
        nonlocal s
        i=s.index(a)
        s=s[:i]+v+s[s.index(b,i):]
    s=s.replace('bytes.len() != r.payload || r.payload == 0','!k::rc_sized(r.payload as u64,bytes.len() as u64).unwrap()')
    splice('        let size = stride','            crate::refusal::geometry_empty_indices','''        let size=k::rc_asset_capacity(stride,vertices,indices).unwrap();
        if size>u32::MAX as u64{
''')
    from pathlib import Path
    adapter=Path(__file__).parent/'adapter'
    dispatch=s.split('                let scope = key.0;\n')[1].split('\n            }\n            !waits')[0]
    body=(adapter/'shelves.rs').read_text().replace('                // DISPATCH',dispatch)
    assert dispatch in body
    s=s.replace('use exact_game_core::data::KeyMap;', '')
    s=s.replace('fn scopes(&self) -> &KeyMap<ScopeKey, Vec<Waiting>>;', 'fn pending(&self,producer:u32) -> Vec<Scope>;')
    s=s.replace('scopes: KeyMap<ScopeKey, Vec<Waiting>>,','scopes: Scopes,')
    splice('impl Waits for Shelves', 'impl Renderer {',body+'\n')
    splice('        self.waiting.as_ref().map_or_else', '\n    }', '        self.waiting.as_ref().map_or_else(Vec::new,|w|w.pending(producer))')
    splice('            let Some((_, before, pair))', '                let mut draw =', '''            let Some(row)=saved_draw(saved,&key.1,pose) else { continue; };
            if row.pair!=u32::MAX {
                self.poses.write(record.pose,&saved[row.pair as usize].2.1,true);
            } else {
                let before=&saved[row.record as usize].1;
''')
    s+='\n'+(adapter/'snapshot.rs').read_text()
    s=s.replace('renderer.epoch += 1;','renderer.publish_asset(0,false,false);')
    s=s.replace('self.epoch += 1;', 'self.publish_asset(0,false,false);')
    s=s.replace('id.2 != self.identity','k::rc_token_owner(self.identity,id.2,0,0,false).unwrap()!=0')
    s=s.replace('id.renderer != self.identity','k::rc_token_owner(self.identity,id.renderer,0,0,false).unwrap()!=0')
    splice('        if !bytes.len().is_multiple_of(stride)','            crate::refusal::vertices_range','''        let count=k::rc_vertices_range(bytes.len() as u64,stride as u64,first,m.len()).unwrap();
        if count>u32::MAX as u64{
''')
    s=s.replace('g.remember(0, first, (bytes.len() / stride) as u32);','g.remember(0,first,count as u32);')
    s=s.replace('''self.counters.bytes_uploaded += marked;
        self.gpu.external = true;
        self.publish_asset(0,false,false);''','self.publish_asset(marked,true,false);')
    s=s.replace('bytes.len() != s.registered.payload','!k::rc_sized(s.registered.payload as u64, bytes.len() as u64).unwrap()')
    splice('        self.counters.bytes_uploaded += s.store.payloads','\n    }','''        let marked=s.store.payloads.mirror.set(id.index,bytes);
        self.publish_asset(marked,true,true);''')
    p.write_text(s+'''
use crate::rc_native as k;
impl Renderer{
    fn publish_asset(&mut self,n:u64,write:bool,payload:bool){
        let mut state=[self.counters.bytes_uploaded,self.counters.payloads_written,self.epoch,self.gpu.external as u64];
        assert!(k::rc_asset_publish(&mut state,n,write,payload).unwrap());
        self.counters.bytes_uploaded=state[0];
        self.counters.payloads_written=state[1];
        self.epoch=state[2];
        self.gpu.external=state[3]!=0;
    }
}
''')
