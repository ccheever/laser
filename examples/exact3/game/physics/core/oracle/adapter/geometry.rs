pub use crate::wide::{Point,turn};
use crate::ffi::*;
pub struct Convex{
    pub vertices:Vec<Point>,
    pub radius:f64,
    pub(super) raw:Vec<u64>,
}
#[derive(Default)]
pub struct Work{
    #[cfg(debug_assertions)]
    pub counts:super::QueryWork,
}
impl Work{
    pub fn feature(&mut self){
        self.update(pc_query_work().unwrap(),true)
    }
    pub(super) fn add(&mut self,_w:PcQueryWork){
        self.update(_w,false)
    }
    fn update(&mut self,w:PcQueryWork,single:bool){
        #[cfg(debug_assertions)]
        let prior=PcQueryWork{parts:self.counts.parts,feature_tests:self.counts.feature_tests,..Default::default()};
        #[cfg(not(debug_assertions))]
        let prior=pc_query_work().unwrap();
        let _r=pc_feature_count(cfg!(debug_assertions),&prior,&w,single).unwrap();
        #[cfg(debug_assertions)]
        {self.counts.feature_tests=_r.feature_tests;self.counts.parts=_r.parts;}
    }
}
#[derive(Clone,Copy)]
pub struct Witness{pub travel:f64,pub point:Point,pub normal:Point}
pub(super) fn p(a:Point)->PcPoint{let [x,y,z]=a.0;PcPoint{x,y,z}}
pub(super) fn point(a:PcPoint)->Point{Point([a.x,a.y,a.z])}
pub(super) fn witness(w:PcWitness)->Witness{
    Witness{travel:w.travel,point:point(w.point),normal:point(w.normal)}
}
impl Convex{
    fn make(kind:u32,vertices:Vec<Point>,radius:f64,edges:u32,topology:&[u32],solid:bool)->Self{
        let v=vertices.iter().flat_map(|p|p.0.map(f64::to_bits)).collect::<Vec<_>>();
        let size=pc_hull_size(kind,vertices.len().try_into().unwrap(),topology.len().try_into().unwrap()).unwrap();
        let mut raw=vec![0;u32::try_from(size).unwrap() as usize];
        let n=pc_convex(kind,&v,radius,edges,topology,solid,&mut raw).unwrap();
        assert_ne!(n,0);
        raw.truncate(n as usize);
        Self{vertices,radius:f64::from_bits(raw[0]),raw}
    }
    pub fn rounded(v:Vec<Point>,r:f64)->Self{Self::make(0,v,r,0,&[],false)}
    pub fn planar(v:Vec<Point>,r:f64)->Self{Self::make(1,v,r,0,&[],false)}
    pub fn spatial(v:Vec<Point>,faces:impl IntoIterator<Item=Vec<usize>>,edges:Vec<[usize;2]>,solid:bool)->Self{
        let n=edges.len().try_into().unwrap();
        let mut topology=edges.into_iter().flatten().map(|i|u32::try_from(i).unwrap()).collect::<Vec<_>>();
        for face in faces{
            topology.push(face.len().try_into().unwrap());
            topology.extend(face.into_iter().map(|i|u32::try_from(i).unwrap()));
        }
        Self::make(2,v,0.,n,&topology,solid)
    }
    pub fn nearest(&self,x:Point,work:&mut Work)->Witness{
        let mut w=pc_query_work().unwrap();
        let r=pc_nearest(&self.raw,&p(x),&mut w).unwrap();
        work.add(w);
        witness(r)
    }
}
pub fn sweep(a:&Convex,b:&Convex,delta:Point,work:&mut Work)->Option<Witness>{
    let mut w=pc_query_work().unwrap();
    let r=pc_sweep(&a.raw,&b.raw,&p(delta),&mut w).unwrap();
    work.add(w);
    r.found.then(||witness(r))
}
