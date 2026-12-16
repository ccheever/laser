use group_bridge as kp;
fn k_proxy(p:&Proxy,b:Aabb)->kp::P3ProxyRow {
    let (on,touches)=p.collider.map(|c|(c.on,c.touches)).unwrap_or_default();
    kp::P3ProxyRow {
        key:pack_key(p.id),root:pack_key(p.body.id),
        present:p.collider.is_some() as u32,on,touches,
        friction:p.material.friction,restitution:p.material.restitution,
        rolling:p.rolling,core_reach:p.core_reach,
        lo_x:b.min.x,lo_y:b.min.y,lo_z:b.min.z,
        hi_x:b.max.x,hi_y:b.max.y,hi_z:b.max.z,
    }
}
fn proxy_status(code:u32)->Result<(),StepError>{
    let why=["","nonfinite scalar","material","rolling resistance on a root with no collider","rolling resistance"];
    if code==0 {Ok(())} else {Err(StepError::Invalid(why[code as usize]))}
}
fn from_box(b:kp::P3Box)->Aabb{Aabb{min:body::rv(b.lo),max:body::rv(b.hi)}}
fn to_box(b:Aabb)->kp::P3Box{kp::P3Box{lo:body::kv(b.min),hi:body::kv(b.max)}}
fn pack_key(k:EntityKey)->u64{u64::from(k.index)|(u64::from(k.generation)<<32)}
pub(crate) fn minv(a:V,b:V)->V{
    let x=kp::P3Box{lo:body::kv(a),hi:body::kv(a)};
    let y=kp::P3Box{lo:body::kv(b),hi:body::kv(b)};
    body::rv(kp::p3_tree_union(&x,&y).unwrap().lo)
}
pub(crate) fn maxv(a:V,b:V)->V{
    let x=kp::P3Box{lo:body::kv(a),hi:body::kv(a)};
    let y=kp::P3Box{lo:body::kv(b),hi:body::kv(b)};
    body::rv(kp::p3_tree_union(&x,&y).unwrap().hi)
}
pub(crate) fn bounds(points:&[V],radius:f32)->Aabb{
    let words:Vec<u32>=points.iter().flat_map(|v|[v.x,v.y,v.z].map(f32::to_bits)).collect();
    from_box(kp::p3_broad_bounds(&words,radius).unwrap())
}
impl Proxy{
    pub fn allows(&self,q:&Self)->bool{
        kp::p3_proxy_allows(&k_proxy(self,self.bound),&k_proxy(q,q.bound)).unwrap()
    }
    pub(super) fn endpoint_bound(&self,pose:Pose,slop:f32)->Aabb{
        from_box(kp::p3_endpoint_bound(&geometry::k_frame(&self.parts),geometry::k_store(&self.parts),
            &body::kp(pose),slop).unwrap())
    }
    pub fn resting_bound(&self,slop:f32)->Aabb{
        from_box(kp::p3_resting_bound(&geometry::k_frame(&self.placed),geometry::k_store(&self.placed),
            self.collider.is_some(),body::kv(self.body.p),slop).unwrap())
    }
    pub(super) fn predict(&self,c:PhysicsConfig,g:V)->Result<Aabb,StepError>{
        let r=kp::p3_predict(&self.body.loan(),&geometry::k_frame(&self.parts),
            &geometry::k_frame(&self.placed),geometry::k_store(&self.parts),
            self.collider.is_some(),c.dt,c.slop,body::kv(g)).unwrap();
        body::status(r.status)?;
        Ok(from_box(r.area))
    }
}
