use group_bridge as kg;
use poly::{kv, rv};
fn k_pose(p: Pose) -> kg::GMPose {
    let Quat{x,y,z,w}=p.rotation;
    kg::GMPose{t:kv(p.translation),q:kg::GMQuat{x,y,z,w},s:kv(p.scale)}
}
fn k_frame(g:&Geometry)->kg::P3ConvexFrame{
    let tag=match g.kind{Kind::Empty=>0,Kind::Mesh(_)=>4,_=>return poly::frame(g)};
    let [x,y,z]=g.axes.map(kv);
    kg::P3ConvexFrame{tag,radius:0.,half:kv(V::ZERO),centre:kv(g.centre),x,y,z}
}
fn k_store(g:&Geometry)->&[u32]{
    if let Kind::Mesh(m)=&g.kind{&m.store}else{poly::store(g)}
}
fn publish(g:&mut Geometry,f:kg::P3ConvexFrame){
    g.centre=rv(f.centre);
    g.axes=[f.x,f.y,f.z].map(rv);
}
impl Geometry {
    pub(super) fn from_shape(c:Collider,reference:Option<ShapeRef>,table:Option<&Shapes3D>,motion:u8)->Result<Self,StepError>{
        let (tag,radius,half)=match c.shape{
            Shape::Box{half}=>(2,0.,half),
            Shape::Sphere{radius}=>(1,radius,V::ZERO),
            Shape::Capsule{radius,half_height}=>(1,radius,V::new(0.,half_height,0.)),
            _=>unreachable!()
        };
        let input=kg::P3GeoInput{
            tag,radius,half:kv(half),offset:kv(c.offset),reference:reference.is_some(),table:table.is_some(),
            kind:reference.map_or(0,|r|r.table_kind),ordinal:reference.map_or(0,|r|r.ordinal),
            hulls:table.map_or(0,|t|t.hulls.len().try_into().unwrap()),
            meshes:table.map_or(0,|t|t.meshes.len().try_into().unwrap()),motion:motion.into()
        };
        let result=kg::p3_from_shape(&input).unwrap();
        if result.status!=0{
            let reason=["","shape reference","static terrain body","nonfinite scalar","box extents","rounded primitive"][result.status as usize];
            return Err(StepError::Invalid(reason));
        }
        let f=result.frame;
        let kind=match f.tag{
            1=>Kind::Round{radius:f.radius,half:f.half.y},
            2=>Kind::Box(rv(f.half)),
            3=>Kind::Hull(table.unwrap().hulls[result.ordinal as usize].clone()),
            4=>Kind::Mesh(table.unwrap().meshes[result.ordinal as usize].clone()),
            _=>unreachable!()
        };
        Ok(Self{kind,centre:rv(f.centre),axes:[f.x,f.y,f.z].map(rv)})
    }
    pub fn child_reach(&self, local:Pose,centre:V)->(f32,f32){
        let r=kg::p3_geo_child(&k_frame(self),k_store(self),&k_pose(local),kv(centre)).unwrap();
        (r.core,r.total)
    }
    pub fn attach(&mut self,local:Pose){
        publish(self,kg::p3_geo_attach(&k_frame(self),&k_pose(local)).unwrap());
    }
    fn vector(&self,v:V)->V{rv(kg::p3_geo_vector(&k_frame(self),kv(v)).unwrap())}
    fn inverse_rotate(&self,v:V)->V{rv(kg::p3_geo_inverse(&k_frame(self),kv(v)).unwrap())}
    fn vertex(&self,v:V)->V{rv(kg::p3_geo_vertex_at(&k_frame(self),kv(v)).unwrap())}
    pub fn place(&self,b:&Body,out:&mut Self){
        let Quat{x,y,z,w}=b.rot;
        publish(out,kg::p3_geo_place(&k_frame(self),kv(b.origin()),kg::GMQuat{x,y,z,w}).unwrap());
    }
    pub fn placed(&self,b:&Body)->Self{let mut g=self.clone();self.place(b,&mut g);g}
    pub fn solid_radius(&self)->f32{self.sweep_slop(f32::INFINITY)}
    pub fn sweep_slop(&self,slop:f32)->f32{kg::p3_geo_limit(&k_frame(self),k_store(self),slop).unwrap()}
    pub fn len(&self)->usize{kg::p3_geo_len(&k_frame(self),k_store(self)).unwrap() as usize}
    pub fn part(&self,i:usize)->Part<'_>{Part(self,i)}
    pub fn cluster_intersects(&self,i:usize,other:Aabb,slop:f32)->bool{
        let b=kg::P3Box{lo:kv(other.min),hi:kv(other.max)};
        kg::p3_geo_intersects(&k_frame(self),k_store(self),i.try_into().unwrap(),&b,slop).unwrap()
    }
    pub fn bounds(&self,margin:f32)->Aabb{
        let b=kg::p3_geo_bounds(&k_frame(self),k_store(self),margin).unwrap();
        Aabb{min:rv(b.lo),max:rv(b.hi)}
    }
    pub(super) fn lowest(&self,n:V)->f32{kg::p3_geo_lowest(&k_frame(self),k_store(self),kv(n)).unwrap()}
    pub fn interior(&self)->V{rv(kg::p3_geo_inside(&k_frame(self),k_store(self)).unwrap())}
    pub fn reach(&self,centre:V)->f32{kg::p3_geo_size(&k_frame(self),k_store(self),kv(centre)).unwrap().total}
    pub fn turn(&self,centre:V)->f32{kg::p3_geo_size(&k_frame(self),k_store(self),kv(centre)).unwrap().core}
}
