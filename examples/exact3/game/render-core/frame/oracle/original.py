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
    s+=colours(cut)
    s+=walk(cut)
    s+=admission(cut)
    s+=globals_encoder(cut)
    (work/'original.rs').write_text(s)

def colours(cut):
    # Execute both private scans against small value loans. Catch the
    # original refusal at the boundary, keeping both arguments.
    return '''
mod colour {
    use super::{CheckedBatch, row};
    enum PassTarget { View, Color(u32, ()), Linear(u32, ()) }
    struct Plan { batches: Vec<CheckedBatch> }
    struct ScheduledPass<'a> {
        target: PassTarget, clear_color: Option<()>, reads: &'a [u32], name: u32
    }
    mod refusal {
        pub fn pass_reads_missing(pass: u32, read: &u32) -> ! {
            std::panic::panic_any((pass, *read))
        }
    }
''' + cut('frame/plan','pub(super) fn has_draws','impl Renderer {').replace(
        'pub(super) fn','fn').replace('crate::refusal::','refusal::') + '''
    pub fn exercise() {
        let mut seed = 0x1234fedcu32;
        for _ in 0..384 {
            let mut rows = Vec::new();
            let mut reads = Vec::new();
            let mut plan = Vec::new();
            for _ in 0..5 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let name = (seed >> 15) % 4;
                let clear = (seed >> 8) & 1;
                let draws = (seed >> 21) & 1;
                let n = (seed >> 12) % 3;
                rows.extend([name, clear, draws, n]);
                let first = 1 + (seed >> 10) % 3;
                reads.extend([first, 1 + first % 3].into_iter().take(n as usize));
                plan.push(vec![Plan { batches: vec![CheckedBatch {
                    range:(0,2+draws), spans:vec![0] }] }]);
            }
            let mut cursor = 0;
            let passes: Vec<_> = rows.chunks(4).enumerate().map(|(i,r)| {
                let start=cursor;
                cursor += r[3] as usize;
                ScheduledPass {target:match r[0] {
                    0=>PassTarget::View, 1=>PassTarget::Color(1,()),
                    n=>PassTarget::Linear(n,()),
                },clear_color:(r[1]!=0).then_some(()),name:i as u32,reads:&reads[start..cursor]}
            }).collect();
            let (completed, detail) = match std::panic::catch_unwind(||check_colour_reads(&passes,&plan)) {
                Ok(()) => (5,0),
                Err(e) => {
                    let (at, id) = *e.downcast::<(u32,u32)>().unwrap();
                    let before: usize = passes[..at as usize].iter().map(|p|p.reads.len()).sum();
                    (at, (before+passes[at as usize].reads.iter().position(|&i| i==id).unwrap()) as u32)
                }
            };
            let mut data = vec![completed,detail,reads.len() as u32];
            data.extend(rows);
            data.extend(reads);
            row("colours", data);
        }
    }
}
'''

def walk(cut):
    # Wrap the scope loop with stores that expose chosen length and
    # producer flags. Replace the callback bodies with an ordered trace.
    body=cut('frame/report','        for slot in &self.slots {','                    let mut counted = Pass')
    return '''
struct Registration { report_empty:bool }
struct Slot { store:Store, registered:Registration }
struct Store([u32;2]);
impl Store { fn len(&self,scope:u32)->u32 { self.0[scope as usize] } }
struct Visit { clear_only:bool, id:u32 }
impl Registration { fn draws(&self,_:&Visit,all:bool)->bool {all} }
struct Machine { slots: Vec<Slot> }
struct Totals { records:u64, draws:u64 }
struct Report { totals:Totals }
impl Machine {
    fn walk(&self, passes:&[Visit])->(Vec<u32>,Totals) {
        let scopes = [0,1];
        let all=true;
        let mut events=Vec::new();
        let mut report = Report {totals:Totals{records:0,draws:0}};
''' + body + '''
                    events.push(1+*scope*16+pass.id);
                    report.totals.draws+=u64::from(records+pass.id);
                }
                events.push(64+*scope+records*16);
            }
        }
        (events,report.totals)
    }
}
fn walks() {
    for mode in 0..256 {
        let slots=(0..2).map(|p|Slot{
            registered:Registration{report_empty:mode&(16<<p)!=0},
            store:Store(std::array::from_fn(|s|((mode>>(p*2+s))&1)*(p as u32+1)))
        }).collect();
        let passes:Vec<_>=(0..mode/64).map(|id|Visit{clear_only:id==1,id}).collect();
        let (events,t)=Machine{slots}.walk(&passes);
        let mut data=vec![mode,t.records as u32,t.draws as u32];
        data.extend(events);
        row("walk",data);
    }
}
'''

def admission(cut):
    phase=cut('frame','        if !(0.0..=1.0).contains(&phase)', '        view.check_scene(')
    scope=cut('frame','        let same = self.lifetime','        let facts = Facts')
    return '''
mod admission {
    mod refusal {
        pub fn sim_unsynced()->! { std::panic::panic_any(255u32) }
        pub fn view_unsynced(_:u32)->! { std::panic::panic_any(256u32) }
        pub fn view_no_camera()->! { std::panic::panic_any(257u32) }
        pub fn view_empty(_:u32,_:u32)->! { std::panic::panic_any(258u32) }
        pub fn frame_phase(_:f32)->! { std::panic::panic_any(266u32) }
    }
    struct ViewKey(u32);
    struct View;
    impl View {
        fn id(&self)->ViewKey { ViewKey(5) }
        fn looks(&self)->&Self { self }
        fn serial(&self)->u64 { 8 }
        fn tick(&self)->u64 { 7 }
        fn lifetime(&self)->&u64 { &3 }
    }
    struct Seat {tick:Option<u64>,serial:Option<u64>,pixels:[u32;2],camera:Option<()>}
    struct Renderer {lifetime:Option<u64>,serial:u64,seats:Vec<Seat>}
    impl Renderer {
        fn id(&self,_:&View)->usize { 0 }
        fn admit(&self,sim:&View,view:&View,phase:f32) {
''' + (phase+scope).replace('crate::refusal::','refusal::').replace('get(ViewKey(id))','get(id)') + '''
        }
    }
    pub fn exercise() {
        for mask in 0..256u32 {
            let yes = |n:u32| mask & (1<<n) != 0;
            let seat=Seat{tick:Some(6+u64::from(yes(3))),serial:Some(8+u64::from(!yes(4))),
                camera:yes(5).then_some(()),pixels:[yes(6) as u32,yes(7) as u32]};
            let r=Renderer{lifetime:yes(0).then_some(3),serial:7+u64::from(yes(1)),
                seats:if yes(2) {vec![seat]} else {vec![]}};
            let phase=[0,0x80000000,0x3f800000,0x3f800001,0x80000001,0x7f800000,0xff800000,0x7fc00001][(mask%8) as usize];
            let verdict=|bits|std::panic::catch_unwind(|| r.admit(&View,&View,f32::from_bits(bits)))
                .err().map_or(0, |e| *e.downcast::<u32>().unwrap());
            super::row("admit",vec![mask,phase,verdict(phase),verdict(0)]);
        }
    }
}
'''

def globals_encoder(cut):
    header = cut('frame','            let mut globals = [0u8;', '            let globals_size =')
    dims = cut('frame','            put_u32((globals_size[0]', '            let mut reads =')
    through = cut('frame','                    if reads.len() < 2', '                    reads.push(texture);')
    return '''
mod gpu { pub const GLOBALS_BYTES:u64=80+64*exact_game_render_core::MAX_READS as u64; }
fn pack(matrix:[f32;16], globals_size:[u32;2], phase:f32, base:u32, two:bool,
        matrices:&[[f32;16]])->[u8;336] {
''' + header + dims.replace('self.gpu.instance_base()', 'base') + '''
    for (n, through) in matrices.iter().enumerate() {
''' + through.replace('reads.len()', 'n').replace('self.fault(RenderFault::ReadsTwoMatrices)', 'two') + '''
    }
    globals
}
'''
