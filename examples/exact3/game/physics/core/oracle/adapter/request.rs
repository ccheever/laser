use super::{geometry::*,Query,QueryHit};
use crate::{ffi::*,EntityKey,ShapeSource,StepError};
use exact_game_math::{Pose,Vec3};
use exact_game_spatial::Aabb;
fn v(a:Vec3)->GMV3{GMV3{x:a.x,y:a.y,z:a.z}}
fn vec3(a:GMV3)->Vec3{Vec3::new(a.x,a.y,a.z)}
fn key(e:EntityKey)->u64{u64::from(e.index)<<32|u64::from(e.generation)}
pub struct Request{pub bounds:Aabb,r:PcRequest,hull:Vec<u64>}
impl Request{
    pub fn new(q:Query,planar:bool,mut shape:impl FnMut(ShapeSource,Pose)->Result<Convex,StepError>)->Result<Self,StepError>{
        use Query::*;
        let z=Vec3::ZERO;
        let mut slot=None;
        let (k,a,b,d,pose)=match q{
            Ray{origin,direction,max_distance}=>(0,origin,direction,max_distance,Pose::IDENTITY),
            Sweep{shape:s,pose,delta}=>{slot=Some(s);(1,delta,z,0.,pose)},
            OverlapPoint(p)=>(2,p,z,0.,Pose::IDENTITY),
            OverlapShape{shape:s,pose}=>{slot=Some(s);(3,z,z,0.,pose)},
            OverlapRegion{min,max}=>(4,min,max,0.,Pose::IDENTITY),
            Nearest{point,max_distance}=>(5,point,z,max_distance,Pose::IDENTITY),
        };
        let rot=pose.rotation;
        let p=GMPose{t:v(pose.translation),s:v(pose.scale),q:GMQuat{x:rot.x,y:rot.y,z:rot.z,w:rot.w}};
        let query=PcQuery{kind:k,a:v(a),b:v(b),max_distance:d,shape:0,pose:p};
        let index=pc_query_shape(&query).unwrap();
        let completion=if index==u32::MAX{Ok(vec![])}else{shape([slot][index as usize].unwrap(),pose).map(|c|c.raw)};
        let raw=completion.as_deref().unwrap_or(&[]);
        let size=pc_request_space(&query,raw.len().try_into().unwrap()).unwrap();
        let mut hull=vec![0;size as usize];
        let r=pc_request_finish(&query,planar,completion.is_err(),raw,&mut hull).unwrap();
        if r.status==8{return Err(completion.unwrap_err());}
        if r.status!=0{return Err(StepError::Invalid(["","query coordinates","query maximum distance","ray direction","query region","query segment length","query bounds"][r.status as usize]));}
        hull.truncate(r.words as usize);
        Ok(Self{bounds:Aabb{min:vec3(r.lo),max:vec3(r.hi)},r,hull})
    }
    pub fn against(&self,other:&Convex,work:&mut Work)->Option<Witness>{
        let mut w=pc_query_work().unwrap();
        let h=pc_request_against(&self.r,&self.hull,&other.raw,&mut w).unwrap();
        work.add(w);
        h.found.then(||witness(h))
    }
    pub fn hit(&self,collider:EntityKey,body:EntityKey,w:Witness)->QueryHit{
        let h=pc_request_hit(&self.r,key(collider),key(body),&PcWitness{found:true,travel:w.travel,point:p(w.point),normal:p(w.normal)}).unwrap();
        QueryHit{collider,body,distance:h.distance,fraction:h.fraction,point:vec3(h.point),normal:vec3(h.normal)}
    }
}
pub fn retain(hits:&mut Vec<QueryHit>,hit:QueryHit,budget:usize){
    let keys=hits.iter().flat_map(|h|[u64::from(h.distance.to_bits()),key(h.collider)]).collect::<Vec<_>>();
    let mut order=vec![0;hits.len()+1];
    let plan=pc_hit_order(&keys,hit.distance.to_bits(),key(hit.collider),budget.try_into().unwrap_or(u32::MAX),&mut order).unwrap();
    let view=order[..plan as u32 as usize].iter().map(|&i|hits.get(i as usize).copied().unwrap_or(hit)).collect::<Vec<_>>();
    hits.clear();
    hits.extend(view);
}
