use exact_game_physics_core::query::geometry::*;
use super::wide::p;

struct Capture{v:Vec<Point>,kind:u32,radius:f64,topology:Vec<usize>,edges:usize,solid:bool,core:Convex}
impl Capture{
    fn rounded(v:Vec<Point>,radius:f64)->Self{
        Self{core:Convex::rounded(v.clone(),radius),v,kind:0,radius,topology:vec![],edges:0,solid:false}
    }
    fn planar(v:Vec<Point>,radius:f64)->Self{
        Self{core:Convex::planar(v.clone(),radius),v,kind:1,radius,topology:vec![],edges:0,solid:false}
    }
    fn spatial(v:Vec<Point>,faces:impl IntoIterator<Item=Vec<usize>>,edges:Vec<[usize;2]>,solid:bool)->Self{
        let faces=faces.into_iter().collect::<Vec<_>>();
        let mut topology=edges.iter().flatten().copied().collect::<Vec<_>>();
        for face in &faces{topology.push(face.len());topology.extend(face);}
        Self{core:Convex::spatial(v.clone(),faces,edges.clone(),solid),v,kind:2,radius:0.,topology,edges:edges.len(),solid}
    }
}
pub fn shape(i:u32)->Convex{fixture(i).core}
fn fixture(i:u32)->Capture{
    let x=Point([1.,0.,0.]);
    let y=Point([0.,1.,0.]);
    let z=Point([0.,0.,1.]);
    let corners=vec![-x-y,x-y,x+y,-x+y];
    match i {
        0=>Capture::rounded(vec![Point::ZERO],0.),
        1=>Capture::rounded(vec![x*4.],0.75),
        2=>Capture::rounded(vec![x*2.-y,x*2.+y],0.25),
        3=>Capture::planar(corners,0.125),
        4=>Capture::planar(vec![x*3.-y,x*3.+y],0.),
        5=>Capture::spatial(corners,[vec![0,1,2,3]],vec![[0,1],[1,2],[2,3],[3,0]],false),
        6=>Capture::spatial(vec![Point::ZERO,x,y,z],[vec![0,2,1],vec![0,1,3],vec![0,3,2],vec![1,2,3]],
              vec![[0,1],[1,2],[2,0],[0,3],[1,3],[2,3]],true),
        7=>Capture::rounded(vec![-z+x*4.,z+x*4.],0.125),
        9=>Capture::rounded(vec![y*0.75],0.),
        _=>Capture::planar(vec![x,x],0.5),
    }
}
fn emit(a:u32,b:u32,d:Point,w:&Work,hit:Option<Witness>){
    let found=hit.is_some();
    let r=hit.unwrap_or(Witness{travel:0.,point:Point::ZERO,normal:Point::ZERO});
    println!("pc_geo_test(a: {a}, b: {b}, d: {}, found: {found}, t: {}, pos: {}, normal: {}, features: {})",
             p(d),r.travel.to_bits(),p(r.point),p(r.normal),w.counts.feature_tests);
}
pub fn cases(){
    // Exact tangent of two rounded points at the end of a cast.
    let mut w=Work::default();
    let d=Point([4.,0.,0.]);
    let hit=sweep(&shape(9),&shape(1),d,&mut w);
    emit(9,1,d,&w,hit);
    for a in 0..9{
        for d in [Point::ZERO,Point([0.25,0.25,0.25]),Point([3.,-4.,5.]),Point([1.25,1.25,-1.])]{
            let mut work=Work::default();
            let r=shape(a).nearest(d,&mut work);
            emit(a,99,d,&work,Some(r));
        }
        for b in 0..9{
            for d in [Point::ZERO,Point([5.,0.,0.]),Point([-5.,0.5,0.]),Point([1.,1.,-3.])]{
                let mut work=Work::default();
                let r=sweep(&shape(a),&shape(b),d,&mut work);
                emit(a,b,d,&work,r);
            }
        }
    }
    let mut code=String::from("fn pc_geo_make(i: u32, edit dst: Slice[u64]) -> u32:\n\tfacets no_gc, fuel\n\tvar v: FixedArray[u64, 12]=fixed_new()\n\tvar t: FixedArray[u32, 32]=fixed_new()\n");
    for i in 0..10{
        code+=&format!("\tif i=={i}:\n");
        let c=fixture(i);
        for (j,x) in c.v.iter().flat_map(|p|p.0).enumerate(){
            code+=&format!("\t\tv[{j}]={}\n",x.to_bits());
        }
        for (j,x) in c.topology.iter().enumerate(){code+=&format!("\t\tt[{j}]={x}\n");}
        code+=&format!("\t\tlet vs=v.as_slice()\n\t\tlet ts=t.as_slice()\n\t\treturn pc_convex(kind: {}, vertices: vs.take({}), radius: f64_from_bits({}), edges: {}, topology: ts.take({}), solid: {}, edit dst:)\n",
          c.kind,c.v.len()*3,c.radius.to_bits(),c.edges,c.topology.len(),c.solid);
    }
    code+="\treturn 0\n";
    std::fs::write(concat!(env!("S"),"/shapes.lsrk"),code).unwrap();
}
