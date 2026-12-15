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
    (work/'original.rs').write_text(original)
