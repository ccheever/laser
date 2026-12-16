"""Harvest the inactive and selected Rust branches at their original precision."""
def prepare(work,src):
    p=(src/'producer.rs').read_text()
    r=(src/'producer/registrar.rs').read_text()
    t=(src/'time.rs').read_text()
    gpu=(src/'gpu.rs').read_text()
    def cut(s,a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    original='''
use exact_gpu_device::{Format,Cull,VertexFormat,SampleCount};
use exact_game_render_core::{Role,Sampled,Blend};
use std::borrow::Cow;
'''
    original+=cut(p,'pub(crate) fn variant_index','/// A producer\'s one view')
    original+=cut(p,'pub struct Pipeline {','/// Geometry a producer registered')
    original+=cut(p,'pub(crate) fn next_mip','impl Registered {')
    original+=cut(t,'pub(crate) fn splice_time','impl Registrar')
    original+='''
fn tail(tick:exact_game_core::Tick,phase:f32)->[u8;16]{
    let mut buf=[0u8;16];
    let out=&mut buf;
'''
    original+=cut(t,'                let displayed =','                gpu.globals(')
    original+='buf}\nstruct Image;\n'
    original+=cut(gpu,'impl Image {','\n}')+'\n}\n'
    original+='''
fn mip_ok(size:[u32;2],levels:&[Vec<u8>])->usize{
    let refuse=||->!{panic!("mip_texture")};
'''
    original+=cut(r,'        let max_levels =','        let count = levels.len()').replace("super::next_mip","next_mip")
    original=original.replace('levels:&[Vec<u8>]','levels:Vec<Vec<u8>>')
    original+='total}\n'
    original+='''
fn array_ok<const MIPS:bool>(size:[u32;2],layers:u32,format:Format,levels:u32)->bool{
'''
    original+=cut(r,'        let (bw, bh) = format.block_size();','            crate::refusal::layer_array(name')
    original+='return false;}true}\n'
    original+='''
struct Registered{selection:Option<Vec<u32>>,record:bool}
struct Registrar{registered:Registered}
impl Registrar{
'''
    original+=cut(r,'    pub fn shader_part(&','    /// Records a part as')
    original+='}\n'
    original+=cut(p,'impl Registered {','\n}')+'\n}\n'
    original+="""
struct ScheduledPass{post:Option<()>,name:&'static str,role:Role}
"""
    original=original.replace('struct Registered{','struct Registered{post:Option<()>,passes:Vec<&\'static str>,pipelines:Vec<Pipeline>,')
    (work/'original.rs').write_text(original)
    sync=(src/'producer/sync.rs').read_text()
    rows=(src/'rows.rs').read_text()
    # The containers are small stand-ins. The routing and refusal branches
    # come from the pinned methods, including their ordering.
    with (work/'original.rs').open('a') as f:
        f.write("""
struct Rows {by:Vec<Vec<()>>,placed:Vec<u32>}
fn route(producer:Option<&u32>,held:usize)->(usize,usize){
    let mut rows=Rows{by:vec![vec![];held],placed:vec![]};
    let row=();
""")
        f.write(cut(rows,'        match producer_of','\n    }').replace('producer_of.get(row.key().1)','producer').replace('self.','rows.').replace('row.key().0.clone()','1'))
        f.write("""
    (rows.by.len(),rows.placed.len())
}
fn source(entity:bool,alive:bool,stale:bool,cached:bool,used:bool,gone:bool)->u32{
""")
        guard=cut(sync,'if !self.stale_owner',' =>').replace('self.stale_owner','stale').replace('self.world.is_some_and(|world| world.alive(*e))','alive')
        read=cut(sync,'if self.cached',' {').replace('self.cached','cached').replace('self.state.used(e.index)','used')
        f.write(f'if entity{{{guard}{{return 0}} {read}{{1}}else{{2}}}}else if gone{{0}}else{{3}}}}\n')
        f.write("""
struct Id {slot:u16}
struct Draw {clip_id:Option<Id>,clip:u32,sort:u64,ordered_by_pose:bool}
fn refusal(supported:bool,draw:Draw,registered:bool)->u32{
""")
        import re
        check=cut(sync,'        if let Some(clips) = self.store.clips','        let key = (self.scope')
        check=check.replace('if let Some(clips) = self.store.clips.as_deref()', 'if supported').replace('clips.validate(id, self.producer, self.owner, self.renderer);','')
        check=check.replace('self.store.has_pose_order','registered').replace('if self.faults[0] {\n            draw.sort = 0;\n        }','')
        for n,name in enumerate(['clip_invalid','clip_unsupported','sort_max','pose_rule'],1):
            check=re.sub('crate::refusal::'+name+r'\(.*?\);','return '+str(n)+';',check)
        f.write(check+'0}\n')

        f.write("""
struct Buckets {by: Vec<Vec<u32>>, placed: Vec<u32>}
fn push(rows: &mut Buckets, producer:Option<&u32>, row:u32) {
""")
        f.write(cut(rows,'        match producer_of','\n    }').replace('producer_of.get(row.key().1)','producer').replace('self.','rows.').replace('row.key().0.clone()','row'))
        f.write("}\n")
