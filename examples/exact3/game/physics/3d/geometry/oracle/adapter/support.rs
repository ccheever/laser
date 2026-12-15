fn wp(wide::Point([x,y,z]):wide::Point)->kg::PcPoint{kg::PcPoint{x,y,z}}
fn rw(p:kg::PcPoint)->wide::Point{wide::Point([p.x,p.y,p.z])}
impl Proxy {
    pub(crate) fn local_plane(&self,body:&Body,origin:V,n:impl Into<wide::Point>)->wide::SupportAxis{
        let a=kg::p3_local_plane(&k_pose(body.pose),&k_pose(self.inputs.relative),
            kv(self.collider.unwrap().offset),kv(origin),&wp(n.into())).unwrap();
        wide::SupportAxis{direction:rw(a.direction),offset:a.offset,length:a.length}
    }
    pub(crate) fn support_plane(&self,part:usize,body:&Body,origin:V,n:V)->f64{
        self.authored_support(part,body,origin,n.into())
    }
    pub(crate) fn authored_support(&self,part:usize,body:&Body,origin:V,n:wide::Point)->f64{
        let a=self.local_plane(body,origin,n);
        let axis=kg::PcSupportAxis{direction:wp(a.direction),offset:a.offset,length:a.length};
        kg::p3_authored_support(&k_frame(&self.parts),k_store(&self.parts),part as _,&axis).unwrap()
    }
}
impl Part<'_>{
    pub(crate) fn canonical(&self,feature:u32)->u32{
        kg::p3_geo_canonical(&k_frame(self.0),k_store(self.0),self.1 as _,feature).unwrap()
    }
    pub(crate) fn face_height(&self,other:&Self)->f32{
        kg::p3_geo_height(&k_frame(self.0),k_store(self.0),self.1 as _,kv(other.interior())).unwrap()
    }
    pub(crate) fn front(&self)->Option<V>{
        self.is_mesh().then(||rv(kg::p3_geo_front(&k_frame(self.0),k_store(self.0),self.1 as _).unwrap()))
    }
}
impl Part<'_>{
    pub(crate) fn covers(&self,other:&Self)->bool{
        kg::p3_geo_covers(&k_frame(self.0),k_store(self.0),self.1 as _,&k_frame(other.0),k_store(other.0)).unwrap()
    }
}
