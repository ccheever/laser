include!(concat!(env!("S"),"/sweep.rs"));
use wide::Point;
use super::wide::f;
fn words(v:impl IntoIterator<Item=u64>)->String{
    v.into_iter().flat_map(u64::to_le_bytes).map(|b|format!("\\x{b:02x}")).collect()
}
fn points(src:&[Point])->String{words(src.iter().flat_map(|p|p.0.map(f64::to_bits)))}
fn capture(origin:&[Point],planes:&[Plane],inv:&[f64]){
    let answer=nearest(origin,planes,inv);
    let edges=words(planes.iter().flat_map(|p|p.ends.map(|i|i as u64).into_iter().chain(p.normal.0.map(f64::to_bits))));
    println!("pc_project_test(src: b\"{}\", planes: b\"{edges}\", inv: b\"{}\", ok: {}, expected: b\"{}\")",points(origin),words(inv.iter().map(|n|n.to_bits())),answer.is_some(),points(&answer.unwrap_or_default()));
}
pub fn cases(){more();clocks();
    let x=Point([1.,0.,0.]);
    let y=Point([0.,1.,0.]);
    let z=Point::ZERO;
    let pair=|a,b,n|Plane{ends:[a,b],normal:n};
    capture(&[y*3.,y*2.,y],&[pair(0,1,y),pair(0,2,y)],&[1.,0.,0.]);
    capture(&[x,z],&[pair(0,1,x)],&[0.,0.]);
    for w in [f32::MAX,f32::from_bits(1),1.]{
        capture(&[x+y,-x+y],&[pair(0,1,x)],&[w.into(),w.into()]);
    }
    capture(&[x*(f32::MAX as f64)+y,-x*(f32::MAX as f64)-y],&[pair(0,1,y)],&[1.,1.]);
    let n=Point([0.6f32.into(),0.8f32.into(),0.]);
    for speed in [1f32,18.,1048576.]{
        for ulps in -16..=16{
            let a=-x*speed.into()+y*f64::from(f32::from_bits(((speed*0.75).to_bits() as i32+ulps) as u32));
            capture(&[a,z,z,z],&[pair(0,3,-n),pair(0,1,n),pair(0,2,-n)],&[1.,0.,0.,0.]);
        }
    }
    let mut seed=43u32;
    let mut rand=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);f64::from(seed>>20)/128.-16.};
    for _ in 0..45{
        let origin:[_;4]=std::array::from_fn(|_|Point([rand(),rand(),rand()]));
        let planes=[(0,1),(1,2),(2,3),(0,3),(1,3),(0,2)].map(|(a,b)|pair(a,b,Point([rand(),rand(),rand()]).unit()));
        capture(&origin,&planes,&[0.,1.,2.,4.]);
    }
    for _ in 0..100{
        let origin=[Point([rand(),rand(),0.]),z,x,y];
        let planes=[1,2,3,1,2,3].map(|b|pair(0,b,Point([rand(),rand(),0.]).unit()));
        capture(&origin,&planes,&[1.,0.,0.,0.]);
    }
    for (a,b,c) in [(0.,0.5,0.53125),(0.,0.5,0.5625),(0.,0.,f32::from_bits(1)),(0.5,0.5,0.5),(f32::from_bits(0x3100004d),f32::from_bits(0x31818e8e),f32::from_bits(0x31c18eb5))]{
        println!("pc_clock_test(a: {}, b: {}, c: {}, recheck: {}, grant: {})",f(a),f(b),f(c),can_recheck(a,b,c),grant(a,b,c).to_bits());
    }
    let cfg=PhysicsConfig::default();
    for gap in [0.,1.]{
        for speed in [-0.,-1e-6,-0.1,-2.,-100.]{
            let mut s=Support::at_gap(gap,0.);
            for hit in [false,true,false]{
                let strike=strikes(s,speed,cfg);
                let owe=owes_impact(speed,hit,1.,cfg);
                let old=s as u32;
                s.respond(hit);
                println!("pc_support_test(gap: {}, initial: {}, old: {old}, speed: {}, hit: {hit}, sleep: {}, threshold: {}, strike: {strike}, owe: {owe}, new: {}, responded: {}, unstruck: {})",f(gap),Support::at_gap(gap,0.) as u32,f(speed),f(cfg.linear_sleep_speed),f(cfg.restitution_threshold),s as u32,s.responded(),s.unstruck());
            }
        }
    }
}

use exact_game_math::Vec3 as V;
use exact_game_physics_core::{NO_SLEEP,CcdMode,RigidBody3D};
fn array(v:V)->[f32;3]{[v.x,v.y,v.z]}
fn wide_vector(v:V)->Point{v.into()}
fn narrow_vector(v:Point)->V{v.to_vec()}
#[derive(Default)]
struct Body{p:V,offset:V,origin:V,target:Option<()>,rigid:RigidBody3D}
impl Body{fn centre_offset(&self)->V{self.offset} fn origin(&self)->V{self.origin}}
#[derive(Default)]
struct Flight{at:f32,clamped:bool}
fn more(){
    let row=|index|Binding{index,axis:vec![],previous:vec![0.;index],norm:1.,shift:0.};
    let mut impulses=[1.,3.,0.];
    let k=transfer(&[row(0),row(1)],vec![1.,2.],&mut impulses,2).unwrap();
    println!("pc_transfer_test(k: {k}, a: {}, b: {}, c: {})",impulses[0].to_bits(),impulses[1].to_bits(),impulses[2].to_bits());
    let f0=Flight::default();
    let x=V::X;
    for (a,b,v,offset,sigma,terminal) in [(524288.,524288.375,0.125,0.,0.005,0.),(524288.,524288.375,0.125,0.,0.005,0.0625),(1.875,0.,0.,4194304.,0.0625,0.)]{
        let body=Body{p:x*(a+offset),origin:x*a,offset:x*offset,..Body::default()};
        let other=Body{p:x*b,origin:x*b,..Body::default()};
        let t=straight::straight_advance([(&body,&f0,x*v,x*a,None),(&other,&f0,x*v,x*b,None)],x,(sigma,terminal),(0.,0.,1.));
        println!("pc_straight_test(a: {}, b: {}, v: {}, offset: {}, sigma: {}, terminal: {}, expected: {})",f(a),f(b),f(v),f(offset),f(sigma),f(terminal),t.to_bits());
    }
    for touching in [true,false]{for share in [true,false]{for tolerance in [0.,1.,4.]{
        let mut c=ClosingFace::new();
        c.add(-2.,[V::X,V::Y],touching,share);
        c.add(-1.,[V::Y,V::Z],false,share);
        let h=c.witness(tolerance);
        let (speed,[a,b])=h.unwrap_or_default();
        println!("pc_face_test(touching: {touching}, share: {share}, tolerance: {}, found: {}, speed: {}, a: {}, b: {})",f(tolerance),h.is_some(),speed.to_bits(),super::wide::v(a),super::wide::v(b));
    }}}
}

include!(concat!(env!("S"),"/turning.rs"));
fn clocks(){
    for limit in [0.,0.0001,0.015625,0.25,0.75,0.99,1.]{
        for room in [0.,1.]{
            let t=cells(0.,0.,1.,0.01,limit,room).unwrap();
            println!("pc_cells_test(limit: {}, room: {}, expected: {})",f(limit),room.to_bits(),t.to_bits());
        }
    }
    for distance in [0,1,2,12,31,65536,80000]{
        for offset in [0,1,3,18,99999]{
            let from=f32::from_bits(1f32.to_bits()-distance);
            let limit=f32::from_bits(1f32.to_bits()-offset);
            let mut work=0;
            let ok=terminal(from,1.,1.,limit,&mut work).unwrap();
            println!("pc_terminal_test(start: {}, limit: {}, work: {work}, ok: {ok})",f(from),f(limit));
        }
    }
}
