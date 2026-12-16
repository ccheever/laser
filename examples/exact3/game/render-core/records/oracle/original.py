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
