use exact_game_math::Vec3;
use exact_game_spatial::Aabb;
use pc_bridge::ffi::*;
use std::hint::black_box;

fn xyz(v: Vec3) -> GMV3 { GMV3{x:v.x,y:v.y,z:v.z} }
fn scalar(a:f32,b:f32) {
    assert!((a.is_nan() && b.is_nan()) || a.to_bits()==b.to_bits(),"{a:?} {b:?}");
}
fn equal(a:Vec3,b:GMV3) {
    scalar(a.x,b.x);
    scalar(a.y,b.y);
    scalar(a.z,b.z);
}
struct Body { p:u32, rot:u32, radius:f32 }
struct Proxy { body:Body }

fn stage(same:bool,travel:Vec3,angle:f32,radius:f32,start:Aabb,outer:Aabb) {
    let p=Proxy{body:Body{p:0,rot:0,radius}};
    let body=Body{p:u32::from(!same),rot:0,radius};
    let mut out=[17.];
    let mode=pc_path_stage(same,xyz(travel),angle,radius,&mut out).unwrap();
    if /* stationary */ {
        assert_eq!(mode,0);
        assert_eq!(out,[17.]);
    } else {
        /* margin */
        assert_eq!(mode,if same{1}else{2});
        scalar(margin,out[0]);
    }
    /* bound */
    let (mut lo,mut hi)=(xyz(start.min),xyz(start.max));
    let publish=pc_path_bounds(xyz(travel),xyz(outer.min),xyz(outer.max),&mut lo,&mut hi).unwrap();
    equal(path.min,lo);
    equal(path.max,hi);
    assert_eq!(publish,!outer.contains(&path));
}

mod wide {
    pub struct Anchor;
    // Ordinals identify the three host support samples.
    impl Anchor { pub fn principal(_:usize)->usize{1} }
}
#[derive(Default)]
struct Pick { normal:usize, gap:f64, depth:f32 }
fn attach(h:[f64;6],slop:f32,points:[PcPoint;3]) {
    let mut anchor=Pick::default();
    let gap=|i:usize|h[2*i]+h[2*i+1];
    let (dir,axis)=(0,2);
    /* select */
    let mut actual=PcAnchor::default();
    let which=pc_attachment(&mut actual,&points[0],&points[1],&points[2],&h,slop).unwrap();
    assert_eq!(which as usize,anchor.normal);
    let same=|x:f64,y:f64|assert!(x.to_bits()==y.to_bits() || (x.is_nan() && y.is_nan()));
    same(anchor.gap,actual.gap);
    let n=points[anchor.normal];
    same(n.x,actual.normal.x);
    same(n.y,actual.normal.y);
    same(n.z,actual.normal.z);
    scalar(anchor.depth,actual.depth);
}

#[test]
fn path_words() {
    let edges=[0.,-0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),-f32::from_bits(1),1.,-1.,2.,3.];
    let mut seed=0x6b556bb6u32;
    for i in 0..COUNT {
        let mut j=0;
        let mut word=||{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            j+=1;
            black_box(if i<256 {edges[(i+j)%edges.len()]} else {f32::from_bits(seed)})
        };
        let mut vec=||Vec3::new(word(),word(),word());
        let travel=vec();
        let start=Aabb{min:vec(),max:vec()};
        let other=Aabb{min:vec(),max:vec()};
        let (angle,radius)=(word(),word());
        stage(i%2==0,travel,angle,radius,start,other);
        let edges64=[0.,-0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),-f64::from_bits(1),1.,-1.];
        let mut k=0;
        let mut wide=||{k+=1;if i<256{edges64[(i+k)%edges64.len()]}else{f64::from(word())}};
        let h=std::array::from_fn(|_|wide());
        let points=std::array::from_fn(|_|PcPoint{x:wide(),y:wide(),z:wide()});
        attach(h,word(),points);
        let (on,accept,second,mask)=((i&3)as u32,((i>>2)&3)as u32,((i>>4)&3)as u32,((i>>6)&3)as u32);
        let (a,b)=(((i>>8)&3)as u32,((i>>10)&3)as u32);
        let same=i%7==0;
        let q=if i%3==0{Aabb{min:start.max,max:start.max}}else{other};
        let expected=if q.min.x>start.max.x{2}else{
            u32::from(!same && start.intersects(&q) && on&mask!=0 && second&accept!=0
                && (a|b)&127==u32::from(exact_game_physics_core::CcdMode::SWEPT))
        };
        assert_eq!(pc_path_pair(xyz(start.min),xyz(start.max),xyz(q.min),xyz(q.max),
            same,on,accept,second,mask,a,b).unwrap(),expected);
    }
}
