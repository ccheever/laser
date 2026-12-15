use exact_game_core::data::{decimal,Replaced};
mod text;
include!("definitions.rs");
include!("fit.rs");
fn main(){
    scenes();
    let l=exact_game_3d::local_shadow_list();
    let mut listing=Vec::new();
    listing.extend(l.id.0.to_le_bytes());
    listing.extend(l.looks[0].id.to_le_bytes());
    listing.extend(MAX_SPOT_OUTER.to_le_bytes());
    std::fs::write("listing.bin",listing).unwrap();
    let mut cases=vec![];
    std::panic::set_hook(Box::new(|_|{}));
    for i in 0..64 {
        let d=LocalShadows::default();
        let c=match i {
            0..=15=>d.tile_size([0,1,7,8,9,16,31,32,64,128,256,512,1024,2048,4096,u32::MAX][i]).atlas_size(8192),
            16..=31=>d.atlas_size([0,1,7,8,64,128,255,256,512,1024,2048,4096,8192,8193,16384,u32::MAX][i-16]).tile_size(if i==19 {8}else{256}).max_tiles(1),
            32..=43=>d.atlas_size(if i<38 {1024}else{4096}).max_tiles([0,1,2,15,16,17,63,64,65,256,257,u32::MAX][i-32]),
            _=>{
                let v=[0.0,-0.0,0.0015,-0.1,f32::from_bits(1),f32::MAX,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(0x80000001)][(i-44)%10];
                if i<54 {d.bias(v)}else{d.normal_bias(v)}
            }
        };
        let code=match std::panic::catch_unwind(||c.validate()){
            Ok(())=>0,Err(e)=>{
                let msg=e.downcast_ref::<&str>().copied().or_else(||e.downcast_ref::<String>().map(String::as_str)).unwrap();
                1+["tile:","atlas:","max-tiles:","bias:"].iter().position(|x|msg.contains(x)).unwrap() as u32
            }
        };
        for x in [c.atlas_size,c.tile_size,c.max_tiles,c.bias.to_bits(),c.normal_bias.to_bits(),code] {cases.extend(x.to_le_bytes());}
    }
    std::fs::write("config.bin",cases).unwrap();
    let mut bytes=vec![];
    for cascades in 0..4 {
        for seed in [None,Some(LocalShadowFault::SkipSampling),Some(LocalShadowFault::SkipInset)] {
            let mut s="part(weight, base, metallic, alpha);\n".to_string();
            let shader=crate::text::shader!("local_shadows.wgsl");
            let mut state=State::new(LocalShadows::default());state.seed=seed;emit(&state,cascades,&mut s);
            for b in [shader.as_bytes(),s.as_bytes()] {
                bytes.extend((b.len() as u32).to_le_bytes());bytes.extend(b);
            }
        }
    }
    std::fs::write("text.bin",bytes).unwrap();
}
use exact_game_core::math::{Lerp,Pose,Vec3,Quat,tan};
use exact_game_asset::skeleton::Matrix;
type Owner=u32;
type ViewId=u32;
type Tick=u64;
type RowKey=(Option<ViewId>,Owner,u32);
struct Lamps {shadow_tiles:Vec<(RowKey,[f32;2])>}
struct Camera {pose:Pose}
struct FrameAt {camera:Camera,view:u32,phase:f32}
struct Shadows {cascades:u32}
struct Fitted<'a>(&'a mut Vec<([f32;16],[u32;4])>);
impl Fitted<'_>{
    fn push_tile(&mut self,i:usize,m:[f32;16],r:[u32;4]){assert_eq!(i,2);self.0.push((m,r));}
}
struct FrameData<'a>(bool,&'a mut Vec<u8>);
impl FrameData<'_>{
    fn fresh(&self)->bool{self.0}
    fn write(&mut self,b:u32,offset:u64,bytes:&[u8]){assert_eq!((b,offset),(16,0));self.1.extend(bytes);}
}
fn socket(i:u32,j:u32)->Option<Option<Matrix>>{
    match (i+3*j)%9{
        1=>Some(None),
        2|4=>Some(Some(Matrix([[0.4,0.1,0.0,1.0],[0.1,1.3,0.2,-1.0],[0.2,0.1,1.5,2.0]]))),
        _=>None
    }
}
fn words(p:Pose)->[u32;10]{
    let (t,q,s)=(p.translation,p.rotation,p.scale);
    [t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z].map(f32::to_bits)
}
fn scenes(){
    let mut bytes=vec![];
    for i in 0u32..24 {
        let cap=[1,5,6,7,8,12,13,16][i as usize%8];
        let mut state=State::new(LocalShadows::new().max_tiles(cap));
        let mut lamps=Lamps{shadow_tiles:vec![]};
        let at=FrameAt{camera:Camera{pose:Pose{translation:Vec3::new((i%4) as f32,0.0,-0.73),..Pose::IDENTITY}},view:1+i%2,phase:(i%5) as f32/4.0};
        let mut buf=vec![cap,at.phase.to_bits(),at.view,at.camera.pose.translation.x.to_bits(),0,(-0.73f32).to_bits()];
        for j in 0u32..6 {
            let scope=match j {4=>Some(1),5=>Some(2),_=>None};
            let is_spot=(i+j)%3!=0;
            let range=[0.1,2.5,10.0,30.0,50.0,1.0][j as usize];
            let outer=if is_spot{[0.25,0.5,0.8,MAX_SPOT_OUTER][(i+j) as usize%4]}else{0.0};
            let t=if i%5==0{1.0}else{j as f32*0.72};
            let before=Pose{translation:Vec3::new(t,-t,t),rotation:Quat::from_axis_angle(Vec3::Y,t*0.2),..Pose::IDENTITY};
            let now=Pose{translation:Vec3::new(-t,t,0.0),rotation:Quat::from_axis_angle(Vec3::X,t*0.3),..Pose::IDENTITY};
            let active=(i+j)%7!=0;
            if active {state.shadowed.push((scope,j));}
            state.lights.push(TrackedLight{key:(scope,j,1+is_spot as u32),before,now,is_spot,range,outer});
            let mat=socket(i,j);
            buf.extend([j,1+is_spot as u32,range.to_bits(),outer.to_bits(),active as u32]);
            buf.extend(words(before));buf.extend(words(now));
            buf.extend([scope.unwrap_or(0),match mat{None=>0,Some(None)=>1,Some(Some(_))=>2}]);
            buf.extend(mat.flatten().unwrap_or(Matrix::IDENTITY).0.into_iter().flatten().map(f32::to_bits));
        }
        state.lights.reverse();
        let mut fitted=vec![];
        fit_local_shadows(&mut state,&mut lamps,&at,Some(Shadows{cascades:2}),Some(&mut |_,j|socket(i,*j)),&mut Fitted(&mut fitted));
        assert_eq!(buf.len(),240);
        buf.extend([state.work.tiles_allocated,state.work.dropped_shadowed_lights,lamps.shadow_tiles.len() as u32]);
        for (key,pair) in lamps.shadow_tiles {buf.extend([key.1,pair[0].to_bits(),pair[1].to_bits()]);}
        buf.resize(261,0);
        for (m,rect) in fitted {
            let start=(buf.len()-261)/4*96;
            for (q,b) in m.into_iter().zip(state.views[0].pending[start..].chunks_exact(4)){assert_eq!(q.to_le_bytes(),b);}
            buf.extend(rect);
        }
        buf.resize(325,0);
        for w in buf {bytes.extend(w.to_le_bytes());}
        let mut mask=0u32;
        for (j,fresh) in [false,false,true].into_iter().enumerate() {
            let mut out=vec![];
            frame_local_shadows(&mut state,&at,&mut FrameData(fresh,&mut out));
            if !out.is_empty(){mask|=1<<j;assert_eq!(out,state.views[0].pending);}
        }
        let mut data=state.views[0].pending.clone();data.resize(1536,0);bytes.extend(data);
        bytes.extend(mask.to_le_bytes());
    }
    std::fs::write("fit.bin",bytes).unwrap();
}
