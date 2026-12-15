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
        let m=kg::p3_geo_nearest(&rounded::incoming_ref(self)).unwrap();
        let h=m.hit;
        m.found.then(||(m.gap,Witness{a:rv(h.a),b:rv(h.b),feature:[h.i,h.j]}))
    }
}
pub(crate) fn contact(a:&Part,b:&Part,last:V,slop:f32,s:&mut GeoScratch)->Patch{
    #[cfg(test)]
    let (cap,handicap,single)=(s.iteration_limit.unwrap_or(32) as u32,s.handicap_separating,s.single_capsule_seed);
    #[cfg(not(test))]
    let (cap,handicap,single)=(32,false,false);
    let (fa,fb)=(k_frame(a.0),k_frame(b.0));
    let (sa,sb)=(k_store(a.0),k_store(b.0));
    let mut count=s.k_poly.len()/3;
    let patch=loop{
        let result=kg::p3_contact(&fa,sa,&fb,sb,kv(last),cap,handicap,single,
            &mut s.k_poly,&mut s.k_buffer,&mut s.k_hits).unwrap();
        match result.status{
            0=>return poly::patch(result.patch),
            1=>{
                let Kind::Mesh(_)=&a.0.kind else{unreachable!()};
                break cluster_patch(a.0,a.1,b.0,last,slop,s);
            }
            2=>{
                let Kind::Mesh(_)=&b.0.kind else{unreachable!()};
                break cluster_patch(b.0,b.1,a.0,-last,slop,s).flip();
            }
            8=>{
                count=(count*2).max(8);
                s.k_poly.resize(3*count,0);
                s.k_buffer.resize(3*count,0);
                s.k_hits.resize(8*count,0);
            }
            status=>panic!("geometry projection {status}")
        }
    };
    #[cfg(test)]
    let patch=if single && [a.0,b.0].iter().any(|g|matches!(g.kind, Kind::Round{half,..} if half>0.)){
        Patch{count:patch.count.min(1),..patch}
    }else{patch};
    patch
}
