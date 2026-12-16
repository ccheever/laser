impl Geometry {
    #[cfg(physics_profile)]
    pub(crate) fn profile_shape(&self)->usize{
        assert!(!matches!(self.kind,Kind::Empty),"an empty shape has no parts");
        kg::p3_geo_profile(&k_frame(self)).unwrap() as _
    }
    pub fn read(c:Option<Collider>,w:&World,e:Entity,owner:Entity)->Result<Self,StepError>{
        let reference=c.and_then(|_|w.get::<ShapeRef>(e).map(|r|*r));
        let request=kg::p3_geo_read(c.is_some(),reference.is_some(),reference.map_or(0,|r|r.table_kind)).unwrap();
        if request==0 {
            let f=kg::p3_geo_empty().unwrap();
            return Ok(Self{kind:Kind::Empty,centre:rv(f.centre),axes:[f.x,f.y,f.z].map(rv)});
        }
        let table=(request>=2).then(||w.resource::<Shapes3D>());
        let motion=if request==3 {w.require::<RigidBody3D>(owner).motion_kind}else{MotionKind::STATIC};
        Self::from_shape(c.unwrap(),reference,table.as_deref(),motion)
    }
}
