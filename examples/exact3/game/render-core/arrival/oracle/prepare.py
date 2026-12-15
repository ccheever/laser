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
    s=s.replace('w.owner == owner && Rc::ptr_eq(&w.shelf, shelf)','k::rc_wait_matches(owner,w.owner,false,false,Rc::ptr_eq(&w.shelf,shelf)).unwrap()')
    splice('                owner.is_some_and','\n            });','''                !k::rc_wait_matches(owner.unwrap_or_default(),w.owner,owner.is_none(),shelf.is_none(),
                    shelf.is_some_and(|s|Rc::ptr_eq(&w.shelf,s))).unwrap()''')
    s=s.replace('let mut ready = exact_game_core::data::KeySet::new();','let mut ready=Vec::new();')
    splice('                if !(wait.ready)()', '                let scope = key.0;', '''                let active=(wait.ready)();
                #[cfg(debug_assertions)]
                let (own,last)=(renderer.fault(crate::RenderFault::ArrivalOwnProducerOnly),renderer.last_picture_writer==Some(wait.owner));
                #[cfg(not(debug_assertions))]
                let (own,last)=(false,false);
                let code=k::rc_wait_action(active,own,last,renderer.fault(crate::RenderFault::ArrivalWaitRetained)).unwrap();
                if code&2!=0{ready.push(wait.owner);}
                code&1!=0
            });
            let mut nodes=vec![0;ready.len()*6];
            let n=k::rc_wait_drain(&mut ready,&mut nodes).unwrap() as usize;
            for &owner in &ready[..n]{
''')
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
