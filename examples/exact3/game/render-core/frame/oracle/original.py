"""Compile private expressions in the pinned Rust sources with small input records."""
def prepare(work,src):
    def cut(unit,start,stop):
        s=(src/(unit+'.rs')).read_text()
        at=s.index(start)
        return s[at:s.index(stop,at)]
    s='''
use exact_game_render_core::Draw;
#[derive(Clone,Copy,PartialEq,Eq)]enum PassTarget{View,Depth(u32,[u32;2]),Linear(u32,[u32;2])}
impl PassTarget{fn extent(self,p:[u32;2])->[u32;2]{match self{Self::View=>p,Self::Depth(_,s)|Self::Linear(_,s)=>s}}}
#[derive(Clone,Copy)]struct ScheduledPass{
 target:PassTarget,name:&'static str,depth_from:Option<PassTarget>,clear_depth:bool,color_only:bool,encoded_only:bool,post:Option<()>
}
fn pass(flag:u32,target:PassTarget)->ScheduledPass{
 ScheduledPass{target,name:"p",depth_from:None,clear_depth:flag==2,color_only:flag==0,encoded_only:false,post:None}
}
use exact_gpu_device::{DepthLoad,Scalar,Store as Keep,SampleCount};
'''
    s+=cut('frame/plan','pub(super) fn depth_ops','fn check_depth').replace('pub(super) fn','fn')
    s+='mod refusal{pub fn shared_depth(_: &str)->!{panic!()}}\n'
    s+=cut('frame/plan','fn check_depth','pub(crate) struct Plan')
    s+='struct LookReport{pixel_grid:Option<([u32;2],[u32;4])>}\n'
    s+=cut('frame/report','impl LookReport {','/// The totals')
    s+='''
struct Gpu {has_lit_post:bool}
struct Judge {gpu:Gpu}
impl Judge {
fn samples(&self,configured_samples:SampleCount,depth_only:bool,pass:&ScheduledPass,
clear:Option<()>,depth_ops:Option<(DepthLoad,Keep)>)->bool {
'''
    s+=cut('frame','            let pass_msaa = ','            let samples = if pass_msaa')
    s+='pass_msaa}}\n'
    s+='fn settled(producer_moving:bool,phase:f32,moving:bool)->bool{'
    s+=cut('frame','!producer_moving && (phase',',\n            target: key')
    s+='}\n'
    s+='fn report_tick(tick:u64)->u64{'+cut('report','self.tick.0.saturating_sub(1)',')\n').replace('self.tick.0','tick')+'}\n'
    s+='struct CheckedBatch{range:(u32,u32),spans:Vec<u32>}\n'
    s+=cut('frame/plan','impl CheckedBatch {','pub(super) fn has_draws')
    s+='struct Writer{bytes:Vec<u8>} use exact_gpu_device::ByteRange; impl Writer{\n'
    s+=cut('frame','    pub(crate) fn arena','    /// Writes bytes into a buffer')
    s+='}\n'
    (work/'original.rs').write_text(s)
