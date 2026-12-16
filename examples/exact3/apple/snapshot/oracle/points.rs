// Feed raw IEEE-754 inputs directly to the stock probing and hit routines.
// The macro keeps both coordinates as bits before serde can erase NaNs.
mod shot;
mod exact_scene {
    pub mod flag { pub const PRESSABLE:u32=1; pub const EDITABLE:u32=2; pub const SCROLLS:u32=8; pub const DISABLED:u32=16; }
    #[derive(Default,Clone,Copy)]
    pub struct ClipRect { pub x:f32,pub y:f32,pub width:f32,pub height:f32 }
}
use exact_scene::{ClipRect,flag};
#[derive(Default,Clone,Copy)]
struct Slop { left:f32,top:f32,right:f32,bottom:f32 }
#[derive(Default,Clone,Copy)]
struct Node { node:u32,x:f32,y:f32,width:f32,height:f32,flags:u32 }
#[derive(Default,Clone,Copy)]
struct Item { node: Node }
#[derive(Default)]
struct Scene {
    items:[Item;2], clip:(ClipRect,String), slop:(Slop,String),
    authored_inert:usize, modals:Vec<u32>,
}
trait Loan: Sized { fn get(s:&Scene,id:u32)->Option<&(Self,String)>; }
impl Loan for ClipRect { fn get(s:&Scene,_:u32)->Option<&(Self,String)> {Some(&s.clip)} }
impl Loan for Slop { fn get(s:&Scene,id:u32)->Option<&(Self,String)> {(id==1).then_some(&s.slop)} }
type Offset<'a>=&'a dyn Fn(u32)->(f32,f32);
STOCK_TAKES
impl Scene {
    fn item(&self,id:u32)->Option<&Item>{self.items.get(id as usize)}
    fn parent(&self,id:u32)->Option<u32>{(id==1).then_some(0)}
    fn row<T:Loan>(&self,id:u32)->Option<&(T,String)>{T::get(self,id)}
    fn covered_at(&self,_:u32,_:Option<()>,_:Option<()>)->bool{false}
    fn authored_in_walk(&self,_:&Item,_:bool)->bool{false}
    fn ordered_children(&self,id:u32)->Vec<u32>{if id==0{vec![1]}else{vec![]}}
    STOCK_FRAME
    STOCK_HIT
}
macro_rules! json { ([$px:expr,$py:expr,$hit:expr]) => {[$px.to_bits(),$py.to_bits()]} }
fn main() {
    let mut scene=Scene::default();
    let mut rows=[0;24];
    rows[5]=2;
    rows[7]=1;
    rows[10]=8;
    rows[16]=1;
    rows[18]=1;
    rows[21]=1;
    let cases=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut seed=0x31213557u32;
    let special=[0,0x80000000,0x7f800000,0xff800000,0x7fc00000,1,0x80000001,0x3f800000];
    let mut points:Vec<[u32;2]>=Vec::new();
    let mut hits=0;
    for index in 0..cases {
        let mut bits=[0;18];
        for (j,v) in bits.iter_mut().enumerate(){
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *v=if index%16<8 {special[(index+j)%8]} else {((seed as i32 as f32)/268435456.).to_bits()};
        }
        if index%16==8 {
            // Exact half-open lower edge. Include the same origin on both
            // sides and exercise slop with a nonempty clip.
            let origin=f32::from_bits(bits[4]);
            let side=1.0+f32::from_bits(bits[2]).abs();
            bits=[0.,0.,side,side,origin,origin,0.,0.,0.,0.,side,side,1.,1.,0.,0.,origin,origin].map(f32::to_bits);
        }
        let [x,y,width,height,px,py,sx,sy,cx,cy,cw,ch,left,top,right,bottom,ax,ay]=bits.map(f32::from_bits);
        scene.items[0].node=Node{flags:8,x:px,y:py,..Default::default()};
        scene.items[1].node=Node{node:1,x,y,width,height,flags:1};
        scene.clip.0=ClipRect{x:cx,y:cy,width:cw,height:ch};
        scene.slop.0=Slop{left,top,right,bottom};
        let i=&scene.items[1];
        let offset=|_:u32|(sx,sy);
        points.clear();
        {
            STOCK_PROBES
        }
        let mut geom=[0;10];
        geom[..2].copy_from_slice(&bits[4..6]);
        geom[5..9].copy_from_slice(&bits[..4]);
        let offsets=[0,bits[6],bits[7]];
        let mut got=[0;82];
        let len=shot::ffi::apple_snapshot_observe(&rows,&geom,&offsets,1,&bits[8..12],&mut got).unwrap();
        assert_eq!(len,82);
        assert_eq!(points.as_flattened().len(),got.len());
        for (&expected,&word) in points.as_flattened().iter().zip(&got) {
            if !f32::from_bits(expected).is_nan() || !f32::from_bits(word).is_nan() {
                assert_eq!(word,expected,"{bits:x?}");
            }
        }
        let mut inputs=[0;20];
        inputs[1]=1;
        inputs[2..6].copy_from_slice(&bits[8..12]);
        inputs[16..].copy_from_slice(&bits[12..16]);
        let expected=scene.hit_in(0,(0.,0.),(ax,ay),&offset,false);
        hits+=expected.is_some() as usize;
        let actual=shot::ffi::apple_snapshot_hit(&rows,&geom,&offsets,&inputs,&[0,1],bits[16],bits[17],&mut [0;2]).unwrap();
        assert_eq!(expected.map_or(-1,i64::from),actual,"{bits:x?}");
    }
    println!("{cases} {hits}");
}
