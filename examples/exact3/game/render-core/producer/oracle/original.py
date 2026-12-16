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
        f.write(cut(p,'#[derive(Clone, Copy, Default)]\npub struct StepPipeline','/// Something that draws looks'))
        f.write(cut(p,'pub struct PipelineId',';')+';\n')
        f.write("""
mod post {
    pub struct PostHooks {pub filter:Option<()>,pub id:u32}
    pub static HOOKS:PostHooks=PostHooks{filter:None,id:1};
    pub static LIT:PostHooks=PostHooks{filter:Some(()),id:2};
    pub static MULTI:PostHooks=PostHooks{filter:None,id:3};
    pub static MULTI_LIT:PostHooks=PostHooks{filter:Some(()),id:4};
}
struct HookRow {post:Option<&'static post::PostHooks>}
struct Hooks {registered: HookRow}
impl Hooks {
""")
        f.write(cut(r,'    pub fn multi_post','    /// Registers a pipeline for a declared target'))
        f.write(cut(r,'    pub fn lit(&mut','    /// Enables producer-owned clip'))
        f.write(cut(r,'    pub fn post(&mut','\n}').replace('self.passes(&["post"]);',''))
        f.write('}\n')
        f.write("""
use exact_game_core::{Restart,Tick};
struct Lens<'a> {trace: &'a std::cell::Cell<u32>, answer: Option<Restart>}
impl Lens<'_> {
    fn restart(&self,_:Option<u64>)->Option<Restart> {
        self.trace.set(self.trace.get()*10+1); self.answer
    }
    fn read(&self)->Option<Restart> {
        self.trace.set(self.trace.get()*10+2); self.answer
    }
}
struct History<'a> {world:Option<Lens<'a>>,since:Option<u64>}
struct Loan<'a> {looks:Lens<'a>,restart:History<'a>,gone:bool}
impl Loan<'_> {
""")
        f.write(cut(sync,'    pub fn restart(&self)', '\n    }').replace('self.restart.world.and_then','self.restart.world.as_ref().and_then')+'\n    }\n}\n')
        payload=cut(sync,'        if len == 0 || self.payload','            crate::refusal::payload_run').replace('self.payload','stride')
        poses=cut(sync[sync.index('    pub fn poses(&mut'):],'        if len == 0','            crate::refusal::empty_poses')
        f.write('fn valid_payload(len:u32,stride:u64)->bool{'+payload+'false}else{true}}\n')
        f.write('fn valid_poses(len:u32)->bool{'+poses+'false}else{true}}\n')
        f.write("""
mod stock_draw {
    pub struct Store;
    pub struct Draw {pub told_pose:bool,pub count:Option<u32>,pub install:Option<fn(&mut Store)>}
    impl Draw {
        pub fn new(_:u64)->Self{Self{told_pose:false, count:None, install:None}}
""")
        f.write(cut(sync,'    pub fn told_pose(mut self)','    /// Subscribes this record alone'))
        f.write("}}\nmod records {pub fn install_seams(_: &mut super::stock_draw::Store){}}\n")
        post=(src/'post.rs').read_text()
        find=cut(post,'registered\n        .variants','\n    {').replace('registered\n        .variants','pairs')
        f.write("fn stock_variant(pairs:&[(u32,u32)],id:u32)->Option<u32>{"+find+".map(|pair|pair.1)}\n")
        f.write("""
type UniformWrite=();
struct PixelConfig {allow_integer_scale:bool,allow_snapping:bool,uniform:Option<(u32,usize,UniformWrite)>}
struct PixelSettings {pixel:Option<(fn(),PixelConfig)>}
fn install_pixel(){}
struct PixelRegistration {registered:PixelSettings}
impl PixelRegistration {
""")
        pixel=cut(r,'    pub fn pixel_view(', '\n    }')
        f.write(pixel.replace('crate::refusal::pixel_virtual(virtual_size[0], virtual_size[1]);','return;')+'\n}}\n')
        f.write("""
struct LoanImage {binding:u32,size:[u32;2],levels:u32,rgba:(),make:fn()->bool}
struct Gpu;
impl Gpu {fn immutable<const M:bool>()->bool{M}}
fn stock_image(binding:u32,size:[u32;2],count:u32,mip:bool)->LoanImage {
    let rgba=();
""")
        plain,chain=r.split('self.registered.textures.push(Image {')[1:]
        f.write("if mip {LoanImage {"+chain.split('});')[0]+"}} else {LoanImage {"+plain.split('});')[0]+"}}}\n")
        f.write('fn array_size<const MIPS:bool>()->fn(&Array)->usize{'+cut(r,'length: if MIPS {','\n        });')[8:].rstrip(',')+'}\n')
        records=(src/'records.rs').read_text()
        live=cut(records,'(held.0 == id.generation','.then_some(&mut held.2)')
        f.write('fn live(held:(u32,u32),id:Lease)->bool{'+live[1:-1]+'}\nstruct Lease{generation:u32,len:u32}\n')
        payload_sum=cut(sync,'named.values().sum()',');')
        f.write('fn user_total(named:&std::collections::BTreeMap<u32,u32>)->u32{'+payload_sum+'}\n')
        geo=(src/'records/geometry.rs').read_text()
        shape=cut(geo,'        let elements = indices.as_ref()', '        let indices = indices.map')
        stamp=cut(r,'        GeometryId(\n','\n    }').replace('self.registered.geometry.len()','size').replace('self.registered.owner','owner').replace('self.registered.renderer','renderer')
        f.write('struct GeometryId(u32,u32,u64);\nfn issued(size:usize,count:u32,indices:Option<Vec<u32>>,owner:u32,renderer:u64)->(u32,GeometryId){\n'+shape+'(elements,'+stamp+')}\n')
