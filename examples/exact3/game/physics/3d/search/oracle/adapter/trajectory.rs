use super::*;
use group_bridge as ks;
use crate::body::{kv,rv,kp};
fn anchor_frame(a:wide::Anchor)->ks::PcAnchor{
    let point=|wide::Point([x,y,z])|ks::PcPoint{x,y,z};
    ks::PcAnchor{offset:point(a.offset),translating:a.translating,rotation:body::kq(a.rotation),
        owner_rotation:body::kq(a.owner_rotation),at:a.at,round:a.round,normal:point(a.normal),
        gap:a.gap,depth:a.depth}
}
fn accept(body:&mut Body,r:ks::P3Trajectory)->Result<(),StepError>{
    body.accept(ks::P3BodyReply{frame:r.body,status:r.status,..Default::default()})
}
pub(super) fn carry(body:&mut Body,carrier:&Body,anchor:wide::Anchor,t:f32,turn:tumble::Turn)->Result<(),StepError>{
    let r=ks::p3_carry_frame(&body.loan(),&carrier.loan(),&anchor_frame(anchor),t,&body::kt(turn.rate,turn.momentum)).unwrap();
    accept(body,r)
}
pub(super) fn at_time(_d:&Derived,b:&[Body],flight:&[Flight],(i,reach):(usize,f32),t:f32)->Result<(Body,V,f32),StepError>{
    let mut body=b[i];
    let f=flight[i];
    let mut request=ks::P3Flight{at:f.at,turn:body::kt(f.turn.rate,f.turn.momentum),clamped:f.clamped,
        carrier:u32::MAX,..Default::default()};
    let mut parent=ks::P3BodyFrame::default();
    let mut anchor=ks::PcAnchor::default();
    let mut parent_at=0.;
    if let Some((y,a))=f.carrier{
        request.carrier=y.try_into().unwrap();
        parent=b[y].loan();
        parent_at=flight[y].at;
        anchor=anchor_frame(a);
    }
    let r=ks::p3_at_time(&body.loan(),&parent,&request,&anchor,parent_at,reach,t).unwrap();
    accept(&mut body,r)?;
    Ok((body,rv(r.linear),r.reach))
}
pub(super) fn turning_advance(
    motion:[(Body,V,f32);2],(n,rates):(V,[V;2]),
    (times,eps,slop):(std::ops::RangeInclusive<f32>,f32,f32),
    shape:[(&Proxy,usize);2],end_at:impl Fn(f32)->Result<[Body;2],StepError>,
    #[cfg(test)] probes:&mut u64,
)->Result<f32,StepError>{
    let [a,b]=[0,1].map(|i|{
        let (proxy,k)=shape[i];
        let (body,linear,reach)=motion[i];
        ks::P3TurningPart{frame:geometry::k_frame(&proxy.parts),part:k.try_into().unwrap(),
            relative:kp(proxy.inputs.relative),offset:kv(proxy.collider.unwrap().offset),reach,
            rate:kv(rates[i]),linear:kv(linear),start:kp(body.pose),rot:body::kq(body.rot),
            p:kv(body.p),target:body.target.is_some(),dynamic:body.dynamic()}
    });
    let [x,y]=shape.map(|(proxy,_)|geometry::k_store(&proxy.parts));
    let mut state=ks::p3_turning_begin(&a,&b,x,y,kv(n),*times.start(),*times.end(),eps,slop).unwrap();
    #[cfg(test)]
    {*probes+=u64::from(state.probes);}
    while state.stage!=0{
        let [p,q]=end_at(state.trial)?.map(|b|ks::P3TurningEnd{pose:kp(b.pose),rot:body::kq(b.rot)});
        let next=ks::p3_turning_end(&a,&b,x,y,&p,&q,&state).unwrap();
        #[cfg(test)]
        {*probes+=u64::from(next.probes-state.probes);}
        state=next;
    }
    Ok(state.trial)
}

pub(super) struct SweepCache{state:[u32;192]}
impl SweepCache{
    pub(super) fn new()->Self{
        let mut c=Self{state:[0;192]};
        assert!(ks::p3_clear_init(&mut c.state).unwrap());
        c
    }
    pub(super) fn tag(&self,si:usize,ids:[usize;2],flight:&[Flight])->u32{
        ks::p3_clear_tag(&self.state,si as u64,ids[0] as u64,ids[1] as u64,
            flight.get(ids[0]).is_some_and(|f|f.carrier.is_some()),
            flight.get(ids[1]).is_some_and(|f|f.carrier.is_some())).unwrap()
    }
    pub(super) fn is_clear(&self,si:usize,tag:u32)->bool{
        ks::p3_is_clear(&self.state,si as u64,tag).unwrap()
    }
    pub(super) fn mark_clear(&mut self,si:usize,tag:u32){
        ks::p3_mark_clear(&mut self.state,si as u64,tag).unwrap();
    }
    pub(super) fn touch(&mut self,i:usize){ks::p3_clear_touch(&mut self.state,i as u64).unwrap();}
    pub(super) fn invalidate_all(&mut self){assert!(ks::p3_clear_invalidate(&mut self.state).unwrap());}
}
