use exact_game_math::Vec3 as V;
use exact_game_physics_core::wide::Point;
use super::wide::{v,f};
fn array(v:V)->[f32;3]{[v.x,v.y,v.z]}
fn wide_vector(v:V)->Point{v.into()}
#[derive(Clone,Copy,Default)]
struct Flight{clamped:bool,projected:bool,carrier:Option<()>,at:f32,plane_count:usize,planes:[(V,usize);3]}
#[derive(Clone)]
struct Plane{ends:[usize;2],normal:Point}
#[derive(Default)]
struct Drift{sweeps:Vec<()>,flight:Vec<Flight>,loads:Loads,result:Vec<(Vec<usize>,Vec<Plane>)>}
struct Row{ids:[usize;2],n:V}
struct Body(u32);
impl Body{
    fn moving_prescription(&self)->bool{self.0&16!=0}
    fn dynamic(&self)->bool{self.0&1!=0}
}
include!(concat!(env!("S"),"/held.rs"));
pub fn cases(){
    for (a,b,c,d,e) in [(0.,0.,0.,0.,1.),(2097152.,134217728.,8388608.,1.,1.),(3e6,1e10,1e10,2.,1e-9),(1.,1e9,1e10,2.,1e-9),(1.,1.,7e6,2.,0.),(1.,1.,1.,1.,1e-12)]{
        let (code,value)=domain(a,b,c,d,e);
        println!("pc_count_test(coordinate: {}, support: {}, speed: {}, h: {}, radius: {}, code: {code}, value: {value})",f(a),f(b),f(c),f(d),f(e));
    }
    let mut flights=[Flight::default();2];
    flights[0].clamped=true;
    flights[1].plane_count=1;
    flights[1].planes[0]=(V::Y,0);
    release_cluster(&mut flights,0,0.125);
    let (axis,peer)=flights[0].planes[0];
    println!("pc_release_test(axis: {}, peer: {peer}, count: {})",v(axis),flights[0].plane_count);
    for (a,b,n) in [(V::X,-V::X,V::X),(V::X*1.5,V::Y,V::ZERO),(V::Y+V::X,V::Y-V::X,V::X),(V::X*f32::MAX+V::Y,-V::X*f32::MAX-V::Y,V::Y)]{
        for inv in [[0.,0.],[1.,0.],[1.,1.],[1.,3.],[f32::MAX;2],[f32::from_bits(1);2]]{
            let (status,[x,y])=fast(n,[a,b],inv);
            println!("pc_fast_test(a: {}, b: {}, n: {}, x: {}, y: {}, status: {status}, first: {}, second: {})",v(a),v(b),v(n),f(inv[0]),f(inv[1]),v(x),v(y));
        }
    }
    for flags in [[0,7,1,1,1],[0,7,1,7,1],[0,7,9,7,1],[0,7,16,7,0],[1,1,7,1,1]]{
        for mask in [0,1,3,11,15,31]{
            let mut drift=Drift::default();
            drift.sweeps.push(());
            let mut bodies=flags.map(Body);
            drift.flight=flags.map(|k|Flight{clamped:k&2!=0,projected:k&4!=0,carrier:(k&8!=0).then_some(()),..Default::default()}).into();
            let rows=[[0,1],[1,2],[2,3],[3,4],[1,4]].map(|ids|Row{ids,n:V::Y});
            drift.relax_held_supports(&mut bodies,&rows,|k|k,|k|mask&(1<<k)!=0);
            let mut answer=vec![];
            for (roots,planes) in drift.result{
                answer.extend([roots.len() as u32,planes.len() as u32]);
                answer.extend(roots.into_iter().map(|i|i as u32));
                for p in planes{answer.extend(p.ends.map(|i|i as u32));}
            }
            println!("pc_component_test(flags: b\"{}\", mask: {mask}, expected: b\"{}\")",super::bytes(&flags),super::bytes(&answer));
        }
    }
}
