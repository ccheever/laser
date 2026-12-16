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
    marks=cut(w,'                    let mut bits = if dense', '                        visit(')
    marks+='                        dst.push(row as u32 | (((presence>>row)&1) as u32)<<6);\n'
    marks+=cut(w,'                        bits &= bits - 1;', '\n                }\n                if dense')
    split=cut(w,'                            while break_at < breaks.len()', '                            let run = &values')
    with (work/'original.rs').open('a') as out:
        out.write('fn marks(word:u64,presence:u64,dense:bool)->Vec<u32>{let mut dst=vec![];'+marks+'dst}\n')
        out.write('fn split(breaks:&[u32],mut break_at:usize,index:u32,end:u32,over:bool)->[u32;3]{'+split+
                  '[break_at as u32,next,broken as u32]}\n')
        # Preserve the expressions evaluated at the Rust host boundaries.
        turn=cut(w,'        let over = !same || looks.starts_over(self.serial);','            self.poses.turn();')
        turn=turn.replace('looks.starts_over(self.serial)','reset').replace('sim.tick() != self.tick','new_tick').replace('self.fault(RenderFault::CountsPresents)','presents')
        skip=cut(s,'            let skipped = sim.tick().0','            for view in views.iter_mut().filter')
        skip=skip.replace('sim.tick().0 != last','new_tick').replace('self.fault(RenderFault::ViewsRunOnce)','once')
        visits=cut(p,'1 + u64::from(scan)',';\n            }').replace('s[p].store.drawn(sc).count() as u64','drawn')
        out.write('fn phase(same:bool,reset:bool,new_tick:bool,presents:bool,once:bool,scan:bool,drawn:u64)->[u32;3]{'+
                  skip+turn+'1+(over as u32)*2+(!same as u32)*4}else{0};'.replace('!same as u32','(!same) as u32')+
                  '[phase,(!skipped) as u32,('+visits+') as u32]}\n')
        path=work/'original.rs'
    path.write_text(path.read_text().replace('if over || new_tick || presents {','let phase=if over || new_tick || presents {'))
