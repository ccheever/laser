"""Exercise the pinned marked page scan, inline branch and seat drop."""
def prepare(work,src):
    p=(src/'renderer/pose_map.rs').read_text()
    s=(src/'renderer/sync.rs').read_text()
    w=(src/'renderer/world.rs').read_text()
    def cut(text,a,b):
        i=text.index(a)
        return text[i:text.index(b,i)]
    original='''
fn runs(words:&[u64],mut copy:impl FnMut(std::ops::Range<usize>)){
let per=words.len()*64;
'''
    original+=cut(w,'                            let mut run = 0..0;', '\n                        }\n                    }\n                }')
    original+='}\nfn dense(words:&[u64],whole:bool,slot_by_slot:bool)->bool{'
    original+=cut(w,'                let dense = !slot_by_slot','                let mut visit =')+'dense}\n'
    original+='''
#[derive(Default)]struct Seat{presentation:Option<()>,known:Vec<()>,schedule:Vec<()>,serial:Option<u64>}
struct Seats(Option<Seat>);
fn ViewKey(n:u32)->u32{n}
impl Seats{fn set(&mut self,_:u32,seat:Seat){self.0=Some(seat)}}
struct Renderer{seats:Seats}
type ViewId=u32;
type Lifetime=();
'''
    original+=cut(s,"struct Seated<'r>",'impl Renderer {')
    original+='''
fn settle(index:u32,start:usize,per:usize,words:&[u64])->u32{
'''
    original+=cut(s,'                if index as usize >= start + per','\n            }').replace('break;','return 0;').replace('*pending = rest;','').replace('continue;','return 2;')+'1}\n'
    original+='''
fn read(same:bool,current:u64,prior:u64,restored:bool,replay:bool)->u32{
'''
    original+=cut(s,'        if same && looks.serial()','            crate::refusal::missed_present').replace('looks.serial()','current').replace('self.serial','prior')+'return 2;}\n'
    original+=cut(s,'        if !same || looks.serial()','            self.read_world').replace('looks.serial()','current').replace('self.serial','prior')+'return 1;}0}\n'
    original+='''
struct PoseMap{world_sub:Vec<(u32,u32,u32)>,extra:[Vec<Vec<()>>;2],sub_count:usize}
impl PoseMap{
'''
    original+=cut(p,'    pub(crate) fn used','    pub(super) fn set')
    original+='''
fn update(&mut self,added:bool,producer:usize,rec:u32)->bool{
 let i=0;
'''
    original+=cut(p,'            let step =','            if let (0, None')
    original+=cut(p,'                let cur = self.world_sub','\n            }\n            self.extra').replace('continue;','return true;')+'false}}\n'
    (work/'original.rs').write_text(original)
