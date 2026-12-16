impl Part<'_> {
    pub(crate) fn capsule_travel(&self,body:&Body,dt:f32)->Option<[V;2]>{
        let m=kg::p3_capsule_travel(&k_frame(self.0),kv(body.p),kv(body.v),kv(body.spin),dt).unwrap();
        m.present.then(||[rv(m.a),rv(m.b)])
    }
    pub(crate) fn arm(&self,at:V,p:V,out:V)->V{
        rv(kg::p3_part_arm(&k_frame(self.0),kv(at),kv(p),kv(out)).unwrap())
    }
    pub(crate) fn clamp_normal(&self,other:&Part,original:V)->V{
        rv(kg::p3_clamp_normal(&k_frame(self.0),&k_frame(other.0),kv(original)).unwrap())
    }
    pub(crate) fn separating_axis(&self,other:&Part,first:V)->V{
        rv(kg::p3_separating_axis(&k_frame(self.0),k_store(self.0),&k_frame(other.0),k_store(other.0),kv(first)).unwrap())
    }
}
impl Patch {
    pub fn nearest(&self)->Option<(f32,Witness)>{
        let row=kg::p3_patch_capture(&rounded::incoming_ref(self),0,1,0,0).unwrap();
        let m=kg::p3_patch_nearest(&row).unwrap();
        let h=m.hit;
        m.found.then(||(m.gap,Witness{a:rv(h.a),b:rv(h.b),feature:[h.i,h.j]}))
    }
}
pub(crate) fn contact(a:&Part,b:&Part,last:V,slop:f32,s:&mut GeoScratch)->Patch{
    #[cfg(test)]
    let (cap,handicap,single)=(s.iteration_limit.unwrap_or(32) as u32,s.handicap_separating,s.single_capsule_seed);
    #[cfg(not(test))]
    let (cap,handicap,single)=(32,false,false);
    let request=pair_request(last,slop,s);
    let mut scratch=kg::p3_scratch_create(0,536870911).unwrap();
    #[cfg(test)]
    {
        scratch.nodes=s.node_visits;
        scratch.triangles=s.triangle_tests;
    }
    let result=kg::p3_part_contact(
        &k_frame(a.0),k_store(a.0),a.1 as u64,
        &k_frame(b.0),k_store(b.0),b.1 as u64,
        &request,cap,handicap,single,&mut scratch).unwrap();
    assert_eq!(result.status,0);
    #[cfg(test)]
    {
        s.node_visits=scratch.nodes;
        s.triangle_tests=scratch.triangles;
    }
    poly::patch(result.patch)
}
