use super::*;
macro_rules! solids_config {
    ($mode:ty, $parts:path, $parts_high:path, $panes:path; $($generic:tt)*) => {
impl $($generic)* Solids<$mode> {
    pub fn fitted(&self)->u64{self.work[0]}
    pub fn shadows(&mut self,s:Shadows){
        self.unregistered("shadows",0);
        let parts=match k::g3_solids_shadows(&crate::bridge::shadows(s)).unwrap(){
            1=>&$parts,2=>&$parts_high,_=>panic!("A-shadow-cascades")
        };
        self.shadows=Some((s,parts));
    }
    #[cfg(debug_assertions)]
    pub fn inject_shadow_quality(&mut self,fault:crate::ShadowQualityFault){
        self.unregistered("shadow_quality_fault",0);self.shadow_quality_fault=Some(fault);
    }
    fn configure(&mut self,what:&str,op:u32,arg:u32)->u32{
        self.unregistered(what,0);
        let mode=k::g3_solids_config(op,arg,&mut self.control).unwrap();
        assert_ne!(mode,u32::MAX,"mip_lod_bias must be finite and in -4.0..=0.0");
        mode
    }
    pub fn panes(&mut self){if self.configure("panes",1,0)==1{self.panes=Some(&$panes);}}
    pub fn glows(&mut self){if self.configure("glows",2,0)==2{self.glows=Some(crate::glow::glows());}}
    pub fn effects(&mut self){if self.configure("effects",3,0)==3{self.effects=Some((crate::effects::Effects::default(),&crate::effects::HOOKS));}}
    pub fn no_sky(&mut self){self.configure("no_sky",4,0);self.draw_sky=self.control[10]!=0;}
    pub fn diffuse_bounce(&mut self){if self.configure("diffuse_bounce",5,0)==5{self.bounce=Some(Box::<crate::bounce::State>::default());}}
    pub fn cloud_shadow(&mut self){
        if self.configure("cloud_shadow",6,0)==6{
            self.cloud_shadow=Some((crate::cloud_shadow::CloudShadows::default(),&crate::cloud_shadow::HOOKS));
        }
    }
    pub fn translucency(&mut self){
        if self.configure("translucency",7,0)==7 {
            self.effects.get_or_insert_with(||(crate::effects::Effects::default(),&crate::effects::HOOKS)).0.enable_translucency();
        }
    }
    pub fn dither_discard(&mut self,enabled:bool){
        if self.configure("dither_discard",8,enabled as u32)==8{
            self.effects.get_or_insert_with(||(crate::effects::Effects::default(),&crate::effects::HOOKS)).0.set_dither_discard(enabled);
        }
    }
    pub fn ibl(&mut self,map:crate::EnvironmentMap){
        if self.configure("ibl",9,0)==9{self.ibl=Some((crate::ibl::Ibl::new(map),&crate::ibl::HOOKS));}
    }
    pub fn mip_lod_bias(&mut self,bias:f32){
        self.configure("mip_lod_bias",10,bias.to_bits());
        self.mip_grad_scale=f32::from_bits(self.control[6]);
    }
    pub(crate) fn shadowed(&self)->Option<(Shadows,&'static Parts<$mode>)>{self.shadows}
    pub fn kept(&self)->usize{self.fits[0] as usize}
    pub(crate) fn forget_fit(&mut self,view:ViewId){
        let keep=self.fault(SolidsFault::FitsKept);
        let n=k::g3_solids_forget_view(view.0,keep,&mut self.fits).unwrap();
        assert_ne!(n,u32::MAX);self.fits.truncate(1+71*n as usize);
    }
    pub(crate) fn fit_cascades(&mut self,at:&FrameAt,out:&mut Fitted<'_>){
        let flags=if cfg!(debug_assertions){self.faults}else{0};
        let cast=self.sun.as_ref().map_or(false,|(_,s)|s.shadows);
        let op=k::g3_solids_fit_flags(flags,self.shadows.is_some(),self.sun.is_some(),cast).unwrap();
        if op==u32::MAX{return}
        let s=self.shadows.unwrap().0;
        let d=self.sun.as_ref().unwrap().1.direction;
        let mut dir=[0;3];
        assert!(k::g3_solids_toward(&[d.x,d.y,d.z].map(f32::to_bits),&mut dir).unwrap());
        let [x,y,z]=dir.map(f32::from_bits);
        let toward=Vec3::new(x,y,z);
        let aspect=at.pixels[0] as f32/at.pixels[1] as f32;
        let scale=at.camera.pose.scale;
        let mut key=crate::cascade::camera(&at.camera,aspect,toward).to_vec();
        key.extend([scale.x,scale.y,scale.z].map(f32::to_bits));
        key.extend(at.pixels);
        self.fits.resize(1+71*(1+self.kept()),0);
        let again=self.fault(SolidsFault::RefitEachFrame);
        let q=k::g3_solids_fit(at.view.0,&key,again,&mut self.fits).unwrap();
        assert_eq!(q.status,0);
        let mut matrices=None;
        for _ in 0..q.completed{
            matrices=crate::cascade::fit(&at.camera,aspect,toward,&s,(op&1!=0,op&2!=0,op&4!=0));
            assert!(k::g3_solids_work(0,1,cfg!(debug_assertions),&mut self.work).unwrap());
        }
        let count=k::g3_solids_publish_fit(q.detail,s.cascades,q.completed!=0,matrices.is_some(),matrices.as_ref().map_or(&[][..],|m|m.as_flattened()),&mut self.fits).unwrap();
        assert_ne!(count,u32::MAX);
        for i in 0..count as usize {
            let offset=q.detail as usize+1+16*i;
            out.camera(i,std::array::from_fn(|j|f32::from_bits(self.fits[offset+j])));
        }
    }
    pub fn visits(&self)->u64{self.work[1]}
    pub fn shape(&mut self,shape:Shape)->ShapeId{
        let id=self.control[2];
        self.unregistered("shape",id);
        let words=shape.words();
        let q=k::g3_solids_shape(&words,&shape.indices,&mut self.control).unwrap();
        match q.status {
            0=>(),
            1=>panic!("shape {id} is past the 2^24 a producer draws: share shapes"),
            2=>panic!("shape {id} has {} indices: give whole triangles, at least one",shape.indices.len()),
            3=>panic!("shape {id} has an index past its {} vertices: index the vertices given",shape.vertices.len()),
            4=>panic!("shape {id} has a position or a normal that is not finite: give finite ones"),
            5=>panic!("shape {id}'s vertex {} has a normal not of unit length (to a thousandth): give unit normals",q.detail),
            _=>panic!("shape allocation exceeds geometry address space")
        }
        let held=Held{first_index:q.completed as u32,reversed:0,count:shape.indices.len() as u32,base_vertex:q.remaining as i32,bounds:shape.bounds()};
        let size=k::g3_solids_capacity(&self.control).unwrap();
        assert_eq!(size.status,0);
        self.vertices.resize(size.completed as usize,0);
        self.indices.resize(size.remaining as usize,0);
        assert!(k::g3_solids_mesh(&self.control,&words,&shape.indices,&mut self.vertices,&mut self.indices).unwrap());
        self.shapes.push(((),held));
        ShapeId(q.detail)
    }
    pub fn material(&mut self,m:Material)->MaterialId{
        self.unregistered("material",self.control[3]);
        let id=k::g3_solids_material(&crate::bridge::material(m),&mut self.control).unwrap();
        if id==u32::MAX{
            check(&m,match m.alpha {AlphaMode::CutOut(c)=>c,_=>0.});
            panic!("material bank full")
        }
        let size=k::g3_solids_capacity(&self.control).unwrap();
        assert_eq!(size.status,0);
        self.material_words.resize(size.detail as usize,0);
        assert!(k::g3_solids_store(id,&crate::bridge::material(m),&mut self.material_words).unwrap());
        self.materials.push(None);
        MaterialId(id)
    }
    pub fn inject(&mut self,fault:SolidsFault){
        self.faults=k::g3_solids_inject(self.faults,fault as u32).unwrap();
    }
}
    };
}
