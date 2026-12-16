"""The host holds Rc values and calls producers. K schedules the scope drain."""
def install(src):
    p=src/'arrival.rs'
    s=p.read_text()
    def splice(a,b,v):
        nonlocal s
        i=s.index(a)
        s=s[:i]+v+s[s.index(b,i):]
    s=s.replace('bytes.len() != r.payload || r.payload == 0','!k::rc_arrival_payload(&mut r.header,r.payload as u64,bytes.len() as u64).unwrap()')
    s=s.replace('        r.arrival = true;','')
    # The producer overlay installs the event and changes the previous_tick
    # field to Some(previous) after this local transformation.
    s=s.replace('    let looks = exact_game_core::Looks::default();','''    let plan=k::rc_arrival_changes(tick.0,previous.0).unwrap();
    let previous=exact_game_core::Tick(plan.previous_tick);
    let looks = exact_game_core::Looks::default();''')
    s=s.replace('            rows: &[],','            rows: &[][..plan.count as usize],')
    s=s.replace('            moved: &[],','            moved: &[][..plan.placed_count as usize],')
    s=s.replace('            tick,','            tick: exact_game_core::Tick(plan.tick),')
    s=s.replace('            starts_over: false,','            starts_over: plan.starts_over!=0,')
    splice('        let stride: u64 = layout','            crate::refusal::geometry_empty_indices','''        let mut stride=[0u64];
        for chunk in layout.chunks(64) {
            let mut widths=[0u64;64];
            for (out,fmt) in widths.iter_mut().zip(chunk) { *out=crate::records::bytes_of(*fmt); }
            add_widths(&mut stride,&widths[..chunk.len()]);
        }
        let plan=asset_capacity(stride[0],vertices,indices);
        let size=plan.vertices;
        if size>u32::MAX as u64{
''')
    s=s.replace("indices as usize * 4","plan.indices as usize")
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
        publish_counters(&mut self.counters.bytes_uploaded,&mut self.counters.payloads_written,
                         &mut self.epoch,&mut self.gpu.external,n,write,payload);
    }
}
'''+(adapter/'publish.rs').read_text())
