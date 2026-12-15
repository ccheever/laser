// Capture order and arguments at the registrar boundary. The loops, slot
// table and sampler calls in registration.rs come from model_draw.rs.
use exact_game_3d::Shape;
use exact_game_asset::model_picture::Encoding;
use exact_game_core::math::Vec3;
use exact_gpu_device::{Filter, AddressMode, Format};
use exact_game_render_core::Blend;
mod cascade { pub const BIAS:(i32,i32)=(1,1); }
struct Pipeline { vertex:String, layout:Vec<u32>, kind:usize, entry:&'static str, flags:u32 }
impl Pipeline {
    fn blend(mut self,_:Blend)->Self { self.flags|=4; self }
    fn depth_write(mut self,b:bool)->Self {assert!(!b);self.flags|=8; self}
    fn back_to_front(mut self)->Self {self.flags|=16; self}
    fn depth_bias(mut self,_:i32,_:i32)->Self {self.flags|=2; self}
}
#[derive(Clone,Copy)]
struct Parts { read:fn(Pipeline,&())->Pipeline }
struct Config { shadows:Option<((),Parts)> }
impl Config {
    fn colour(&self,kind:usize,entry:&'static str)->Pipeline {
        Pipeline{vertex:"lit_vertex".into(),layout:vec![],kind,entry,flags:0}
    }
    fn depth(&self,kind:usize)->Pipeline {self.colour(kind,"depth")}
}
#[derive(Default)]
struct Table { pipelines:Vec<Pipeline>, missing:Vec<Pipeline>, at:[[usize;3];2] }
const LAYOUT:[u32;1]=[1];
struct Registrar<'a>(&'a mut Vec<u32>);
impl Registrar<'_> {
    fn mip_array(&mut self,b:u32,n:&str,s:[u32;2],l:u32,f:Format,m:u32){
        assert_eq!(n,POOLS[b as usize-2]);assert_eq!(s[0],s[1]);
        self.0.extend([b,m,f as u32,s[0],l]);
    }
    fn sampler_anisotropic(&mut self,b:u32,_:Filter,a:AddressMode,_:Filter,n:u8){
        self.0.extend([b,n as u32,u32::from(a==AddressMode::ClampToEdge),0,0]);
    }
}
include!("registration.rs");
fn write(file:&str,data:Vec<u32>){
    std::fs::write(file,data.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>()).unwrap();
}
fn main(){
    let mut out=vec![];
    for i in 0..4 {
        let mut a=Table::default();
        dispatch(&mut a,&Config{shadows:(i&1!=0).then_some(((),Parts{read:|mut p,_|{p.flags|=1;p}}))},i&2!=0);
        out.extend(a.at.into_iter().flatten().map(|x|x as u32));
        let n=a.pipelines.len()+a.missing.len();
        out.push(n as u32);
        for p in a.pipelines.iter().chain(&a.missing){
            let entry=["depth","lit_opaque","lit_cutout","lit_blended","lit_opaque_sun","lit_cutout_sun","lit_blended_sun"].iter().position(|&t|t==p.entry).unwrap();
            let op=match &p.vertex[..] {"model_vertex"=>1,"model_missing_vertex"=>2,"lit_vertex"=>3,_=>unreachable!()};
            assert_eq!(p.layout.is_empty(),op==3);
            out.extend([op,p.kind as u32,entry as u32,p.flags]);
        }
        out.extend(vec![0;4*(48-n)]);
    }
    write("register.bin",out);
    let cube=Shape::cuboid(Vec3::splat(0.5));
    let mut out=vec![];
    for v in cube.vertices {
        let (p,n)=(v.position,v.normal);
        out.extend([p.x,p.y,p.z,n.x,n.y,n.z].map(f32::to_bits));
        out.extend([u32::from_le_bytes(v.colour),0,0]);
    }
    out.extend(&cube.indices);
    for t in cube.indices.chunks_exact(3){out.extend([t[0],t[2],t[1]])}
    write("cube.bin",out);
    let mut out=vec![];
    for enc in [Encoding::Rgba8,Encoding::Astc4x4,Encoding::Astc8x8,Encoding::Bc7] {
        for count in [0,1] {
            let mut pixels=Default::default();
            register_pools(&[count;6],&[enc;6],&mut pixels,7,&mut Registrar(&mut out));
            for p in pixels {out.extend([p[0].len() as u32,p[0][0] as u32])}
        }
    }
    write("pools.bin",out);
}
