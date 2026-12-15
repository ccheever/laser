// Borrow the private frame scheduler verbatim. Hold the palette and
// graphics device at their call boundaries so both passes are observable.
use std::cell::RefCell;
use exact_game_core::{ViewId,Tick,math::Pose};
use exact_game_asset::skeleton::Matrix;
type Key=(Option<ViewId>,u32);
struct Row {key:Key}
struct Host {key:Key, children:Vec<Key>, tick:Tick}
struct SocketView {id:ViewId, dirty:Vec<Key>, reset:Vec<u32>}
struct FrameAt {view:ViewId, tick:Tick, phase:f32}
struct FrameData<'a>{fresh:bool, writes:&'a mut Vec<(u64,u8)>}
impl FrameData<'_>{
    fn fresh(&self)->bool{self.fresh}
    fn moving(&mut self){}
    fn write(&mut self,id:u32,pos:u64,b:&[u8]){assert_eq!(id,14); self.writes.push((pos,b[51]));}
    fn pair(&self,_:Option<ViewId>,_:&u32,_:u32)->Option<(Pose,Pose)>{None}
}
struct Palette{capacity:u32,playing:Vec<usize>}
impl Palette {
    fn find(&self,_:Option<ViewId>,owner:&u32)->Option<usize>{Some(*owner as usize)}
    fn frame(&mut self,_:&FrameAt,_:&mut FrameData<'_>){}
}
struct Sockets<const E:bool>{
    palettes:RefCell<Palette>,views:Vec<SocketView>,rows:Vec<Row>,hosts:Vec<Host>,fresh_hosts:Vec<Key>,
    pending:Vec<Key>,playing:Vec<Key>,moving:Vec<Key>,visited:Vec<Key>
}
impl<const E:bool> Sockets<E>{
    fn pose_pair(&mut self,_:&Key,_:Pose,_:Pose,_:Tick){unreachable!()}
    fn evaluate(&mut self,k:&Key,_:(Tick,f32))->Option<Option<Matrix>>{
        self.visited.push(*k);
        Some((k.1%2==0).then_some(Matrix::IDENTITY))
    }
}
include!("frame_body.rs");
fn mask(keys:&[Key])->u32{
    keys.iter().fold(0,|m,k|m|(1<<k.1))
}
pub fn harvest(){
    let mut out=Vec::new();
    for i in 0..96u32 {
        let v=ViewId(i%3);
        let at=FrameAt{view:v,tick:Tick((i/3%4) as u64),phase:0.5};
        let rows:Vec<Row>=(0..6).map(|j|Row{key:(if j<2{None}else{Some(ViewId((j-2)/2))},j)}).collect();
        let keys:Vec<_>=rows.iter().map(|r|r.key).collect();
        let a=(None,6);let b=(None,7);
        let mut state=Sockets::<true>{
            palettes:RefCell::new(Palette{capacity:8,playing:if i&16!=0{vec![6]}else{vec![]}}),
            views:vec![SocketView{id:v,dirty:vec![keys[0]],reset:vec![1,7,8]}],
            hosts:vec![Host{key:a,children:vec![keys[0],keys[3]],tick:Tick(1)},
                       Host{key:b,children:vec![keys[3],keys[4]],tick:Tick(2)}],
            rows,fresh_hosts:Vec::new(),pending:vec![keys[1],keys[2],keys[5]],playing:vec![a],
            moving:vec![a,b],visited:Vec::new(),
        };
        if i&32!=0{state.views.clear();}
        let mut writes=Vec::new();
        frame(&mut state,&at,&mut FrameData{fresh:i&8!=0,writes:&mut writes});
        let mut reset=0;
        let mut shown=0;
        let mut hidden=0;
        for (offset,flag) in writes{
            assert_eq!(offset%64,0);
            let bit=1u32<<(offset/64);
            match flag{0=>reset|=bit,63=>shown|=bit,191=>hidden|=bit,_=>unreachable!()}
        }
        for n in [mask(&state.pending),mask(&state.moving),mask(&state.playing),reset,shown,hidden,
            state.visited.len() as u32,mask(&state.visited)] {out.extend(n.to_le_bytes());}
    }
    std::fs::write("queue.bin",out).unwrap();
}
