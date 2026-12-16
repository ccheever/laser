"""Compile original private types and their methods without the renderer facade."""
import re
def prepare(work,src):
    producer=(src/'producer.rs').read_text()
    records=(src/'records.rs').read_text()
    poses=(src/'poses.rs').read_text()
    clip=(src/'clip.rs').read_text()
    counted=(src/'counted.rs').read_text()
    sync=(src/'renderer/sync.rs').read_text()
    original=f'''
use exact_game_core::{{data::{{PackKey,KeyMap,KeySet}},ViewId}};
use exact_gpu_device::Rect;
#[path="{src}/refusal.rs"] mod refusal;
'''
    for name in ['Role','Sampled']:
        original+=re.search('pub enum '+name+r' \{[^}]*\}',producer)[0]+'\n'
    for name in ['PayloadId','PoseRange']:
        original+='#[derive(Clone,Copy,Debug,PartialEq,Eq)]\n'+re.search('pub struct '+name+r' \{[^}]*\}',producer)[0]+'\n'
    original+=poses[poses.index('pub(crate) type Scope ='):poses.index('pub(crate) struct ViewKey')].rsplit('#[derive',1)[0]
    original+=records[records.index('pub struct Record {'):records.index('/// A producer\'s payload records:')]
    original+=clip[clip.index('pub const MAX_CLIPS'):clip.index('pub(crate) type SpanList')]
    original+="""
struct Store { clips: Option<Box<ClipTable>>, order: Vec<u32> }
impl Store {
    fn order_clip(&self, at:u32) -> u32 { self.order[at as usize] }
}
"""
    original+=clip[clip.index('fn split_spans('):clip.index('impl crate::Records')]
    original+=counted[counted.index('struct Counts {'):counted.index('#[cfg(all(test, debug_assertions))]\nmod tests')]
    original+=sync[sync.index('pub(super) fn break_search'):].replace('pub(super) fn break_search','fn break_search')
    seams=(src/'records/seams.rs').read_text()
    a=seams.index('        if draw.told_pose !=')
    original+='''
struct Row{told_pose:bool,record:Draw}
struct Draw{told_pose:bool,count:Option<u32>}
enum PoseUse{Break}
struct Seams{counted:Vec<u32>}
impl Seams{
    fn edit(&mut self,index:u32,draw:Draw,before:Option<&Row>)->bool{
        let mut changes=Vec::new();
        let key=(0,1);
        let pose=7;
'''
    original+=seams[a:seams.index('    }\n    fn remove(',a)]
    original+='!changes.is_empty()}}\n'
    (work/'original.rs').write_text(original)
    # Preserve the private loop and push body. Only the producer and
    # ordinary-pass callbacks are replaced by their captured answers.
    plan=counted[counted.index('    for normal in plain'):counted.index('    #[cfg(debug_assertions)]\n    pass.store')]
    push=counted[counted.index('fn push('):counted.index('// The ordered tree')]
    with (work/'original.rs').open('a') as f:
        f.write('''
mod planning {
use super::Counts;
pub struct CheckedBatch {
    pub pipeline:u32, pub geometry:u32, pub range:(u32,u32,i32), pub spans:Vec<(u32,u32)>,
    pub clips:Vec<u16>, pub scope:u32, pub indexed:bool, pub deferred:bool,
}
struct Pipeline { back_to_front:bool }
struct Registered { pipelines:Vec<Pipeline> }
struct Pass<'a> {
    store: Work, draws:&'a mut u64, collected:Option<&'a mut Vec<CheckedBatch>>, registered:Registered,
}
struct Work;
impl Work { fn planning_step(&self){} }
pub fn draw(items:Vec<(u32,u32)>, accepted:bool, vertices:u32, out:&mut Vec<CheckedBatch>) {
    let counts=Counts::new(items);
    let pipeline=(1u32,);
    let selected=accepted.then_some(1u32);
    let plain=[CheckedBatch { pipeline:0,geometry:8,range:(9,7,-3),spans:vec![(0,3),(4,9)],
        clips:vec![1,2],scope:5,indexed:true,deferred:false }];
    let pass=&mut Pass{store:Work,draws:&mut 0,collected:Some(out),registered:Registered{
        pipelines:vec![Pipeline{back_to_front:false},Pipeline{back_to_front:true}]}};
''' + plan + '}\n' + push + '}\n')
