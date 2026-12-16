use group_bridge as kd;
use crate::body::{kv,rv,ks};
fn kd_end(body:&Body)->kd::P3RowEnd{
    kd::P3RowEnd{p:kv(body.p),q:body::kq(body.rot),mass:body.mass.inv_mass,inertia:ks(body.inertia),
        vel:kd::P3BodyVel{v:kv(body.v),spin:kv(body.spin)}}
}
fn kd_endpoint(b:&Body,f:Flight,other:usize,key:ManifoldKey)->kd::P3SweepEnd{
    kd::P3SweepEnd{dynamic:b.dynamic(),clamped:f.clamped,moving:b.moving_prescription(),
        anchor:f.anchor==Some(key),carried:f.carrier.is_some(),attached:f.carrier.is_some_and(|c|c.0==other),
        advances:f.advances,at:f.at}
}
fn kd_strike(support:&mut Support,vn:f32,k:f32,rest:f32,c:PhysicsConfig,force:bool)->Result<kd::P3Strike,StepError>{
    let r=kd::p3_strike(*support as u32,vn,k,rest,c.linear_sleep_speed,c.restitution_threshold,force).unwrap();
    *support=[Support::Open,Support::Responded,Support::Impact,Support::Manifold][r.support as usize];
    body::status(r.status)?;
    Ok(r)
}
fn kd_push(x:&Body,y:&Body,f:[V;2],n:V,impulse:f32,friction:[f32;2],slow:bool)->Result<V,StepError>{
    let r=kd::p3_impact_push(&kd_end(x),&kd_end(y),kv(f[0]),kv(f[1]),kv(n),impulse,friction[0],friction[1],slow).unwrap();
    body::status(r.status)?;
    Ok(rv(r.push))
}
fn kd_apply(body:&mut Body,arm:V,push:V,low:bool,clamped:bool){
    let b=kd_end(body);
    let r=kd::p3_kick(&b.vel,b.mass,&b.inertia,kv(arm),kv(push),low,clamped).unwrap();
    body.v=rv(r.v);body.spin=rv(r.spin);
}
fn kd_choose(a:&kd::P3SweepEnd,b:&kd::P3SweepEnd,refused:bool,budget:u32,first:Option<f32>)->kd::P3SweepChoice{
    kd::p3_sweep_choice(*a,*b,refused,budget,first.is_some(),first.unwrap_or_default()).unwrap()
}
fn kd_earlier(writable:bool,first:Option<f32>,t:f32,remaining:f32)->bool{
    kd::p3_earlier(writable,first.is_some(),t,remaining,first.unwrap_or_default()).unwrap()
}
fn kd_recheck(a:&kd::P3SweepEnd,b:&kd::P3SweepEnd,clock:f32,dt:f32,h:f32,count:u32,budget:u32,clamp:bool)->kd::P3Recheck{
    kd::p3_recheck(*a,*b,clock,dt,h,count,budget,clamp).unwrap()
}
