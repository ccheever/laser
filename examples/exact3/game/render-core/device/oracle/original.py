"""Compile render-core decisions from the pin against a recording command sink."""
from pathlib import Path

def prepare(work,src):
    def read(name):return (src/(name+'.rs')).read_text()
    def cut(s,a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    g=read('gpu')
    e=read('gpu/emit')
    n=read('gpu/named')
    p=read('gpu/pipelines')
    m=read('gpu/msaa')
    z=read('zero_base')
    b=read('buffers')
    original='''
use exact_gpu_device::{Stages,Format,SampleCount};
use exact_game_render_core::{Role,Blend};
struct Image;
'''
    original+=cut(g,'impl Image {','/// One producer')
    original+='''
struct Row {users:[usize;2]}
fn release(row:&mut Row,named:Option<u32>,shared:bool)->(bool,bool){
'''
    original+=cut(g,'        row.users[usize::from','        if let Some((texture, view)) = row.depth')
    original+='(unused,release_depth)}\n'
    original+='''
struct Declaration {rows:Vec<(u32,u64,Stages)>}
impl Declaration{
fn declare(&mut self,binding:u32,bytes:u64,stage:Stages)->bool{
 let d=self;
'''
    original+=cut(b,'        let mut counts','        self.registered.admit').replace('crate::refusal::frame_buffer();','return false;')
    original+='true}\nfn find(&self,binding:u32,offset:u64,bytes:&[u8])->usize{\n'
    original+=cut(b,'        let row = self.rows','        self.writer.write').replace('crate::refusal::frame_write();','return 0;')
    original+='n+1}}\n'
    original+='''
#[derive(Clone,Copy)]
struct Span{start:u32,end:u32}
enum Command{Draw(Span,Span),DrawIndexed(Span,i32,Span),SetBindGroup(u32,u32)}
#[derive(Default)]struct Writer{commands:Vec<Command>}
impl Writer{fn push(&mut self,cmd:Command){self.commands.push(cmd)}}
struct Zero(bool);
impl Zero{fn find(&self,_:usize,_:u32,_:u32)->Option<u32>{self.0.then_some(7)}}
struct Emit{bound_zero:bool,now:usize,producer:usize,zero_base:Zero,w:Writer}
impl Emit{
'''
    original+=cut(e,'    fn draw_span(','    /// Draws `range`').replace('Handle<BindGroup>','u32')
    original+='}\n'
    original+='''
struct Batch{spans:Vec<(u32,u32)>}
struct Plan{producer:usize,batches:Vec<Batch>}
fn distinct(planned:&[Vec<Plan>])->Vec<(usize,u32,u32)>{
'''
    original+=cut(z,'        let mut needed:','        if needed.is_empty()')
    original+='''
 needed
}
const ALIGN:usize=256;
fn scratch(n:usize)->(usize,u64){
'''
    original+=cut(z,'            let offset =','            data.resize').replace('data.len()','n')
    original+=cut(z,'        let want_bytes =','        let scratch =').replace('data.len()','n')
    original+='(offset,want_bytes)}\n'
    original+='''
struct Pipeline{role:Role,linear:bool}
struct Registered{name:&'static str}
struct Gpu<const OFF:bool>{has_lit_post:bool}
impl<const OFF:bool> Gpu<OFF>{
 const NO_POST:bool=OFF;
 fn samples(&self)->SampleCount{SampleCount::Four}
'''
    original+=cut(p,'    fn pipeline_samples','\n    }')+'\n}}\n'
    original+='''
struct Named{size:[u32;2],format:Format,attachment:Option<()>}
fn plan(old:Option<Named>,size:[u32;2],format:Format,needs_depth:bool)->u32{
'''
    original+=cut(n,'        let colour =','        let (view, mut attachment)').replace('self\n            .named_target(view_id, name)','old')
    original+='''let attachment=prior.as_ref().and_then(|x|x.attachment);
 let mut action=if prior.is_some(){1}else if colour{4}else{0};
'''
    original+=cut(n,'        if needs_attachment','            let made =')+'action+=2;}action}\n'
    original+='''
fn targeted(drawing:Option<([u32;2],Format)>,size:[u32;2],format:Format,target:Format,present:bool,matching:bool)->bool{
let presented=|_|present;
'''
    original+=cut(m,'        Some((size, format)) == drawing','            || named.is_some_and').replace('gpu.target_format','target')
    original+=' || matching}\n'
    frame=read('frame')
    whole=cut(frame,'pub(crate) fn whole(', 'pub(crate) fn extent(')
    (work/'zero_body.rs').write_text(whole+z[z.index('const ALIGN:'):])
    for file,unit,symbol in [('pose','poses','POSE_BYTES'),('record','records','RECORD_BYTES')]:
        line,=[s for s in read(unit).splitlines() if f'const {symbol}:' in s]
        (work/(file+'_stride.rs')).write_text(line)
    (work/'zero_reference.rs').write_bytes((Path(__file__).with_name('zero_reference.rs')).read_bytes())
    original+='mod zero_trace { include!(concat!(env!("OUT_DIR"),"/zero_reference.rs")); }\n'
    (work/'emission_body.rs').write_text(e[e.index('impl Gpu {'):].replace('Handle<BindGroup>', 'u32'))
    (work/'emission_reference.rs').write_bytes(Path(__file__).with_name('emission_reference.rs').read_bytes())
    original+='mod emission_trace { include!(concat!(env!("OUT_DIR"),"/emission_reference.rs")); }\n'
    pair=cut(b,'#[derive(Default)]\npub struct FramePosePair', "/// A producer's view-local")
    (work/'pinned_pair.rs').write_text(pair.replace('crate::poses::','poses::'))
    (work/'pair_reference.rs').write_bytes(Path(__file__).with_name('pair_reference.rs').read_bytes())
    original+='mod cache_trace { include!(concat!(env!("OUT_DIR"),"/pair_reference.rs")); }\n'
    (work/'release_body.rs').write_text(cut(m,'fn release(', '/// Lets go of the colour'))
    (work/'release_reference.rs').write_bytes(Path(__file__).with_name('release_reference.rs').read_bytes())
    original+='mod retire_trace { include!(concat!(env!("OUT_DIR"),"/release_reference.rs")); }\n'
    lazy=cut(p,'    pub fn ensure_pipeline(', '    fn write_pipeline(')+cut(p,'    fn scan_lazy(', '\n}\n\nimpl crate::Renderer')
    # Keep the original visit counter observable in optimized oracle builds.
    lazy=lazy.replace('#[cfg(debug_assertions)]','')
    (work/'lazy_body.rs').write_text('impl Gpu {\n'+lazy+'\n}\n')
    (work/'original.rs').write_text(original)
    # Capture the immutable texture loop verbatim. Replace only the writer,
    # keeping the pin's mip traversal and the arena offsets in its output.
    mip=cut(read('producer'),'pub(crate) fn next_mip(', '\n}')+'\n}'
    cap=cut(read('mirror'),'pub(crate) fn capacity(', '\n}')+'\n}'
    pose=cut(g,'        let want = (','        let pose = if regrown')
    uploads=cut(g,'        for mip in 0..levels {','        (texture, view)\n    }')
    (work/'allocation_body.rs').write_text(
        'pub(crate) mod producer { '+mip+' }\nmod mirror { '+cap+' }\n'
        +'fn upload<const MIPS:bool>(mut width:u32,mut height:u32,levels:u32,mut bytes:Span,w:&mut Sink){let texture=();\n'
        +uploads+'}\nfn growth(base:Base,entities:u32,instances:u32,old:Option<()>)->Vec<u32>{\n'
        +pose+'vec![mirror::capacity(entities),mirror::capacity(instances),want.0,want.1,pose_bytes as u32,regrown as u32]}\n')
