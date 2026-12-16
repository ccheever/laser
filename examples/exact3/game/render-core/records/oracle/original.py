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
        original+='# [derive(Clone,Copy,PartialEq,Eq)]\n'+re.search('pub enum '+name+r' \{[^}]*\}',producer)[0]+'\n'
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
    # Isolate the pinned chain methods with their original key types.
    with (work/'original.rs').open('a') as f:
        f.write('''
mod chains {
use exact_game_core::{Owner,Entity,data::OrderedMap};
type Key=(super::Scope,Owner,u32);
type Index=(Option<u32>,u32);
const NONE:u32=u32::MAX;
struct Row {part:u32, owner:Owner, next:u32}
struct Store {steps:std::cell::Cell<u64>,by_entity:Vec<u32>, rows:Vec<Option<Row>>, keys:OrderedMap<Key,u32>}
enum RenderFault {RecordKeySearch}
impl Store {
    fn seeded(&self,_:RenderFault)->bool { false }
'''+records[records.index('    fn chained('):records.index('    /// Whether a fault')]+
            records[records.index('    pub(crate) fn find('):records.index("    /// How many records a scope")]+'''
}
pub fn run()->Vec<u32>{
    let mut store=Store{steps:Default::default(),by_entity:vec![],rows:vec![],keys:OrderedMap::new()};
    let mut trace=vec![];
    for (op,index,generation,part) in [
        (1,3,0,0),(1,1,0,1),(1,1,1,0),(1,1,0,0),(0,1,1,0),(0,1,2,0),
        (2,1,1,0),(0,1,1,0),(0,1,0,1),(2,1,0,0),(1,1,u32::MAX,7),
        (2,1,0,1),(2,3,0,0),(2,1,u32::MAX,7),(0,7,0,0)
    ] {
        let key=(None,Owner::Entity(Entity{index,generation}),part);
        let result=match op {
            1=>{
                let i=store.rows.len() as u32;
                let next=Store::link(&mut store.keys,&mut store.by_entity,&key,(Some(index),i));
                store.rows.push(Some(Row{part,owner:key.1.clone(),next}));
                i
            }
            2=>store.unlink(&key).unwrap_or(NONE),
            _=>store.find(&key).unwrap_or(NONE),
        };
        trace.extend([op,index,generation,part,result,store.by_entity.get(index as usize).copied().unwrap_or(NONE)]);
    }
    trace
}
}
''')
    import shutil
    from pathlib import Path
    shutil.copyfile(Path(__file__).parent/'adapter/directory.rs',work/'directory.rs')
    shutil.copyfile(Path(__file__).parent/'adapter/arithmetic.rs',work/'arithmetic.rs')
    # Supply the allocator's chosen offset and discard the mirror write.
    # Keep the original allocate, named and give methods byte for byte.
    with (work/'original.rs').open('a') as f:
        f.write('''
mod leases {
use super::{Users,PayloadId};
pub struct Run(pub u32);
impl Run {
    fn run(&self,_:u32)->u32 { self.0 }
    fn high(&self)->u32 { self.0 }
    fn give(&mut self,_:u32,_:u32) {}
}
pub struct Mirror;
impl Mirror { fn truncate(&mut self,_:u32){} }
pub struct Payloads {pub held:Vec<(u32,u32,Users)>,pub runs:Run,pub mirror:Mirror}
impl Payloads {
''' + records[records.index('    pub fn named(&mut self, id: PayloadId'):records.index('    pub fn take(&mut self, bytes:')]
    + records[records.index('    pub fn give(&mut self, id: PayloadId'):records.index('pub(crate) struct Row {')] + '}\n')
    # Execute the unchanged counted validation body. Capture its refusal
    # at the typed boundary, including the name of the first missing read.
    with (work/'original.rs').open('a') as f:
        f.write('''
mod admission {
    #[derive(Clone,Copy)]
    struct Id(u32);
    struct Pipeline {
        layout:Vec<u8>,procedural:bool,role:crate::Role,samples:Vec<(u32,&'static str,u32)>,
    }
    struct Registered { pipelines:Vec<Pipeline>, name:&'static str }
    struct Target { reads:Vec<&'static str>,role:crate::Role,name:&'static str }
    struct Store(bool);
    impl Store { fn seeded(&self,_:crate::RenderFault)->bool { self.0 } }
    struct Pass {registered:Registered,pass:Target,store:Store,validate_reads:bool}
    pub fn validate(samples:&[&'static str],reads:&[&'static str],role:u32,expected:u32,
        selected:Option<u32>,force:bool,validate_reads:bool,vertices:u32,empty:bool,procedural:bool)->u64 {
        let role_of=|r|if r==0{crate::Role::Color}else{crate::Role::DepthOnly};
        let (role,expected)=(role_of(role),role_of(expected));
        let p=Pipeline{layout:if empty{vec![]}else{vec![1]},procedural,role,samples:samples.iter().map(|&s|(0,s,0)).collect()};
        let pass=Pass{registered:Registered{pipelines:vec![p],name:"demo"},pass:Target{reads:reads.to_vec(),role:expected,name:"demo"},store:Store(force),validate_reads};
        let mut pipeline=Id(0);
        let result=std::panic::catch_unwind(move ||{
''' + counted[counted.index('    if let Some(selected) = selected'):counted.index('    let counts = Counts::new')] + '''
        });
        match result {
            Ok(())=>0,
            Err(e)=>{let text=e.downcast_ref::<String>().map(String::as_str).or_else(|| e.downcast_ref::<&str>().copied()).unwrap();
                if text.contains("drew a pipeline that samples"){let i=samples.iter().position(|s|text.contains(&format!("samples `{s}` in the pass"))).unwrap();return 247|((i as u64)<<32)}
                if text.contains("drew a pipeline of role"){return 244}
                if text.contains("counted vertices must be positive"){return 2}
                if text.contains("counted pipeline"){return 1}
                panic!("unknown refusal {text}")
            }
        }
    }
}
enum RenderFault {ValidateDeclinedCount}
''')
