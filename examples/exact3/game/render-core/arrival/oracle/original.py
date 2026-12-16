"""Keep the Rust wait decisions, set and update order, replacing the callback sink."""
from pathlib import Path

def prepare(work,src):
    s=(src/'arrival.rs').read_text()
    def cut(a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    original='''
use std::{rc::Rc,any::Any};
struct Waiting {owner:u32,shelf:Rc<dyn Any>,ready:Box<dyn Fn()->bool>}
fn overlaps(w:&Waiting,owner:Option<u32>,shelf:Option<&Rc<dyn Any>>)->bool{
'''
    original+=cut('                owner.is_some_and','\n            });')
    original+='''
}
fn capacity(stride:u64, vertices:u32,indices:u32)->u64{
'''
    original+=cut('        let size = stride','            crate::refusal::geometry_empty_indices')
    original+='''
 return 1<<32;}size}
struct Renderer{last_picture_writer:Option<u32>,own:bool,retain:bool}
fn drain(renderer:&Renderer,waits:&mut Vec<Waiting>)->Vec<u32>{
'''
    block=cut('            let mut ready =','                let scope = key.0;')
    block=block[:block.index('                #[cfg')]+block[block.index('                if !(wait.ready)'):]
    block=block.replace('#[cfg(debug_assertions)]','').replace('renderer.fault(crate::RenderFault::ArrivalOwnProducerOnly)','renderer.own').replace('renderer.fault(crate::RenderFault::ArrivalWaitRetained)','renderer.retain')
    original+='let mut called=Vec::new();\n'+block+'called.push(owner);}\ncalled}\n'
    original+='''
struct Counters{bytes_uploaded:u64,payloads_written:u64}
struct Gpu{external:bool}
struct State{counters:Counters,gpu:Gpu,epoch:u64}
impl State{fn publish(&mut self,marked:u64,payload:bool){
'''
    original+=cut('        self.counters.bytes_uploaded += marked;','\n    }').replace('        self.gpu.external','        if payload{self.counters.payloads_written += 1;}\n        self.gpu.external')
    original+='}}\n'
    (work/'original.rs').write_text(original)
    # Exercise the private contains/push/forget bodies verbatim. The
    # renderer and the closure's result are immaterial to these operations.
    first=s.index('impl Waits for Shelves')
    methods=s[s.index('    fn contains(',first):s.index('    #[cfg(debug_assertions)]\n    fn ready(',first)]
    declarations=cut('pub(crate) struct Waiting {',"impl crate::Records<'_>")
    poses=(src/'poses.rs').read_text()
    scope=poses[poses.index('pub(crate) type Scope ='):poses.index('#[derive',poses.index('impl PackKey for ScopeKey'))]
    module='''mod poses {
    use exact_game_core::{ViewId,data::PackKey};
    '''+scope+'''}
mod queue {
    use std::{rc::Rc,any::Any};
    use crate::poses::{Scope,ScopeKey};
    use exact_game_core::data::KeyMap;
    '''+declarations+'impl Shelves {\n'+methods+'}\n'+(Path(__file__).parent/'queue.rs').read_text()+'}\n'
    (work/'queue_oracle.rs').write_text(module)

    fixture=(src.parent/'tests/shelf_waits.rs').read_text()
    (work/'fixture.rs').write_text(fixture.replace('//!','//',1))
