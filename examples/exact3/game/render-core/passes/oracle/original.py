"""Keep the Rust expressions for geometry, depth, lighting, raster and filtering."""
def prepare(work,src):
    def cut(name,a,b):
        s=(src/(name+'.rs')).read_text()
        i=s.index(a)
        return s[i:s.index(b,i)]
    original='''
use exact_game_core::{ViewId,math::{Pose,Vec3,Lerp}};
use exact_game_render_core::Role;
use std::ops::Range;
#[derive(Default)]struct Renderer{lit:Lit}
'''
    original+=(src/'lit.rs').read_text().split('use crate::Renderer;')[1].replace('use exact_game_core::ViewId;','')
    original+='''
fn depth_key(matrix:&[f32;16],before:Pose,after:Pose,phase:f32)->(u32,bool){
let mut moving=false;
'''
    original+=cut('phases','                moving |= before.translation','                drawn.push((key')
    original+='(key,moving)}\n'
    original+='''
struct CheckedBatch{deferred:bool,spans:Vec<(u32,u32)>}
'''
    original+=cut('batch','impl CheckedBatch {','/// One pass, as one producer')
    original+='''
fn fits(first:u32,count:u32,elements:u32,lowest:u32,highest:u32,base:i64,vertices:i64)->(bool,bool){
'''
    original+=cut('batch','        let end = first.checked_add(count);','        let (lowest, highest)')
    original+=cut('batch','        if !(inside && lowest','            crate::refusal::batch_range')
    original+='return (inside,false)}(inside,true)}\n'
    original+='''
#[derive(Clone,Copy)]struct PixelView{virtual_size:[u32;2],integer_scale:bool}
mod refusal{
 pub fn pixel_fit(_:u32,_:u32,_:u32,_:u32)->super::Fragment{super::lit_wide(64)}
 pub fn raise_pixel_fit(_:super::Fragment)->!{panic!()}
}
'''
    original+=cut('pixel','impl PixelView {','\n}')+'\n}\n'
    original+='''
struct Pipe{role:Role,linear:bool}
mod producer{pub struct Registered{pub variants:Vec<(u32,u32)>,pub pipelines:Vec<super::Pipe>}}
enum PassTarget{View,Linear(u32)}
struct ScheduledPass{target:PassTarget,encoded_only:bool}
'''
    original+=cut('post','fn matches_target(','fn check(')
    original+='''
mod plans {
use exact_game_render_core::{PassTarget, ScheduledPass};
struct Depth { names:&'static [&'static str], tiled:[bool;4], sizes:[[u32;2];4] }
struct Tile { target:usize, camera:[f32;16], rect:[u32;4] }
pub fn merge(count:usize,ordinary:usize,fit:bool,inputs:&[u32],clear_every_tile:bool)->Option<Vec<ScheduledPass>>{
let depth=Depth{names:&["a","b","c","d"][..count],tiled:std::array::from_fn(|i|i>=ordinary),sizes:[[256,256];4]};
let cameras=[fit.then_some([1.;16]);4];
let tiles:Vec<_>=inputs.iter().enumerate().map(|(i,&target)|Tile{target:target as usize,camera:[1.;16],rect:[i as u32,0,1,1]}).collect();
let scene=0;
let passes=[ScheduledPass::color()];
'''
    original+=cut('phases','    let non_tiled = depth.tiled','    let clear_every_tile =')
    original+=cut('phases','    let mut merged = passes[..scene]','impl Renderer {')+'}\n'
    original+='''
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct GeometryId(u32,u32,u64);
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct PipelineId(u32);
pub struct Pass<'a>(&'a ());
mod counted { pub fn draw(_: &mut super::Pass<'_>,_:super::Batch) {unreachable!()} }
'''
    original+=cut('batch','#[derive(Clone, Debug)]','pub(crate) type TargetFilter')
    original+='''
mod pixel_trials {
use super::{ViewId,Fragment};
#[derive(Clone,Copy,PartialEq,Eq)]
pub struct PixelView{pub virtual_size:[u32;2],pub integer_scale:bool,pub bars:[u8;4],pub snapping:bool}
mod refusal{
 pub fn pixel_fit(_:u32,_:u32,_:u32,_:u32)->super::Fragment{crate::lit_wide(64)}
 pub fn pixel_virtual(_:u32,_:u32)->!{panic!("virtual")}
 pub fn raise_pixel_fit(_:super::Fragment)->!{panic!("fit")}
}
struct PixelKey;
impl PixelKey {fn new(id:ViewId)->u32{id.0}}
#[derive(Default)]
pub struct Runtime { pub views:std::collections::HashMap<u32,PixelView>,pub allow_integer_scale:bool,pub allow_snapping:bool }
'''
    original+=cut('pixel','impl PixelView {','#[derive(Clone, Copy)]\npub(crate) struct PixelConfig').replace('crate::refusal','refusal')
    original+='impl Runtime {\n    pub '+cut('pixel','impl PixelHook for PixelRuntime {','    fn raster(').split('{',1)[1].lstrip().replace('crate::refusal','refusal')+'}\n}\n'
    original+='''
mod retire {
use exact_game_render_core::PassTarget;
pub struct Row {pub target:PassTarget, pub color_only:bool}
pub struct Seat {pub schedule:Vec<Row>}
pub fn check<const MULTI:bool>(seat:Seat,schedule:Vec<Row>)->bool{
'''
    original+=cut('post','    let had_post =','    if let Some(schedule)').replace('crate::PassTarget','PassTarget')
    original+=cut('post','        let has_named =','        seat.schedule =').replace('crate::PassTarget','PassTarget')+'retire}}\n'
    (work/'original.rs').write_text(original)
    # Preserve the original short circuit, stamp and iterator comparison.
    with (work/'original.rs').open('a') as f:
        f.write('''
mod order_trials {
struct Saved { matrix:[f32;16], moving:Option<(u64,f32)>, batches:[u64;1] }
struct Clock { tick:u64 }
pub fn matches(prior:[f32;16],current:[f32;16],moving:Option<(u64,f32)>,tick:u64,phase:f32,x:u64,y:u64)->bool{
    let order=Saved{matrix:prior,moving,batches:[x]};
    let matrix=&current;
    let r=Clock{tick};
    let now=[y].into_iter();
''' +cut('phases','        order.matrix == *matrix','\n    }')+'\n}}\n')
    with (work/'original.rs').open('a') as f:
        f.write('''
mod partition_trials {
struct Row { deferred:bool, index:u32 }
pub fn order(flags:&[bool])->(Vec<u32>,usize) {
    let rows:Vec<_>=flags.iter().enumerate().map(|(i,&deferred)|Row{deferred,index:i as u32}).collect();
    let mut ids:Vec<_>=rows.iter().'''+cut('phases','filter(|batch| !batch.deferred)',' {')+'''.map(|r|r.index).collect();
    let n=ids.len();
    ids.extend(rows.iter().enumerate().'''+cut('phases','filter(|(_, b)| b.deferred)',';')+'''.map(|(i,_)|i as u32));
    (ids,n)
}}
''')
    with (work/'original.rs').open('a') as f:
        f.write('''
pub fn pipeline_trial(keys:&[((u32,u32,bool),u32)],key:(u32,u32,bool))->Option<u32> {
    keys.iter().'''+cut('pixel','find(|p| p.0 == key)', ')\n            .unwrap_or_else')+'''
}
pub fn epoch_trial(epoch:u64,changed:bool,asleep:bool)->u64{
    struct Seat{epoch:u64}
    let mut seat=Seat{epoch};
'''+cut('pixel','            if changed && !asleep {','        } else {')+'''
    seat.epoch
}
''')
