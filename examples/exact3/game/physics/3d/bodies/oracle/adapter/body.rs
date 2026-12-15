use group_bridge as kb;
pub(super) fn kv(v:V)->kb::GMV3{kb::GMV3{x:v.x,y:v.y,z:v.z}}
pub(super) fn rv(v:kb::GMV3)->V{V::new(v.x,v.y,v.z)}
fn kq(q:Quat)->kb::GMQuat{kb::GMQuat{x:q.x,y:q.y,z:q.z,w:q.w}}
fn rq(q:kb::GMQuat)->Quat{Quat{x:q.x,y:q.y,z:q.z,w:q.w}}
pub(super) fn kp(p:Pose)->kb::GMPose{kb::GMPose{t:kv(p.translation),q:kq(p.rotation),s:kv(p.scale)}}
pub(super) fn rp(p:kb::GMPose)->Pose{Pose{translation:rv(p.t),rotation:rq(p.q),scale:rv(p.s)}}
pub(super) fn ks([xx,yy,zz,xy,xz,yz]:Mat3Sym)->kb::P3Sym{kb::P3Sym{xx,yy,zz,xy,xz,yz}}
pub(super) fn rs(s:kb::P3Sym)->Mat3Sym{[s.xx,s.yy,s.zz,s.xy,s.xz,s.yz]}
pub(super) fn km(m:MassProps3D)->kb::P3Mass{
    kb::P3Mass{centre:kv(vec3(m.local_centre)),inv_mass:m.inv_mass,inverse:ks(m.inv_inertia)}
}
pub(super) fn rm(m:kb::P3Mass)->MassProps3D{
    MassProps3D{local_centre:[m.centre.x,m.centre.y,m.centre.z],inv_mass:m.inv_mass,inv_inertia:rs(m.inverse)}
}
pub(super) fn status(code:u32)->Result<(),StepError>{
    if code==0{return Ok(())}
    let why=["","nonfinite scalar","quaternion","rigid pose","missing rigid pose","parented root",
        "body coefficients","inverse inertia","reserved body flags","body","kinematic target",
        "body mass properties","body central inertia","inertia of a locked oblique axis",
        "kinematic velocity turns at least half a turn","static terrain body","body shape",
        "physics resources not set"];
    Err(StepError::Invalid(why[code as usize]))
}
pub(crate) fn rigid_pose(p:Pose)->Result<Pose,StepError>{
    let r=kb::p3_rigid_pose(&kp(p)).unwrap();
    status(r.status)?;
    Ok(rp(r.pose))
}
pub(super) fn validate_inertia(i:Mat3Sym)->Result<(),StepError>{
    status(kb::p3_validate_inertia(&ks(i)).unwrap())
}
fn project_spin(q:Quat,i:Mat3Sym,v:V)->V{
    rv(kb::p3_project_spin(kq(q),&ks(i),kv(v)).unwrap())
}
pub(crate) fn read<C:Stored+Copy+Default>(w:&World,e:Entity)->C{
    let supplied=w.get::<C>(e).map(|v|*v);
    let index=component_slot(supplied.is_some());
    [Some(C::default()),supplied][index].unwrap()
}
fn component_slot(present:bool)->usize{
    kb::p3_component_slot(present).unwrap() as usize
}
fn kt(rate:V,m:Option<wide::Point>)->kb::P3Turn{
    let [x,y,z]=m.map_or([0.;3],|p|p.0);
    kb::P3Turn{rate:kv(rate),held:m.is_some(),momentum:kb::PcPoint{x,y,z}}
}
fn raw(v:kb::GMV3)->[f32;3]{[v.x,v.y,v.z]}
impl Body{
    fn loan(&self)->kb::P3BodyFrame{
        let r=self.rigid;
        kb::P3BodyFrame{
            id:u64::from(self.id.index)|(u64::from(self.id.generation)<<32),pose:kp(self.pose),
            active:self.target.is_some() as _,target:kp(self.target.unwrap_or_default()),
            motion:r.motion_kind.into(),ccd_mode:r.ccd_mode.into(),reserved:u16::from_le_bytes(r.reserved).into(),
            gravity_scale:r.gravity_scale,linear_damping:r.linear_damping,angular_damping:r.angular_damping,
            mass:km(self.mass),force:kv(vec3(self.force.force)),torque:kv(vec3(self.force.torque)),
            saved_linear:kv(vec3(self.saved.linear)),saved_angular:kv(vec3(self.saved.angular)),
            flags:self.saved.flags.into(),quiet:self.saved.quiet_ticks.into(),p:kv(self.p),rot:kq(self.rot),
            axes:match self.axes{tumble::Axes::Free=>0,tumble::Axes::Steady=>1,tumble::Axes::Singular=>2},
            state:kt(self.spin,self.momentum),inertia:ks(self.inertia),v:kv(self.v),
            prescribed_linear:kv(self.prescribed_linear),endpoint_moves:self.endpoint_moves,wake:self.wake,radius:self.radius,
        }
    }
    fn accept(&mut self,r:kb::P3BodyReply)->Result<(),StepError>{
        status(r.status)?;
        let f=r.frame;
        self.id=EntityKey{index:f.id as u32,generation:(f.id>>32) as u32};
        self.rigid=RigidBody3D{motion_kind:f.motion as _,ccd_mode:f.ccd_mode as _,
            reserved:(f.reserved as u16).to_le_bytes(),gravity_scale:f.gravity_scale,
            linear_damping:f.linear_damping,angular_damping:f.angular_damping};
        self.saved=Velocity3D{linear:raw(f.saved_linear),angular:raw(f.saved_angular),
            flags:f.flags as _,quiet_ticks:f.quiet as _};
        self.force=Forces3D{force:raw(f.force),torque:raw(f.torque)};
        self.pose=rp(f.pose);
        self.target=(f.active==1).then(||rp(f.target));
        self.mass=rm(f.mass);
        self.axes=match f.axes{0=>tumble::Axes::Free,1=>tumble::Axes::Steady,2=>tumble::Axes::Singular,_=>unreachable!()};
        self.p=rv(f.p);self.rot=rq(f.rot);self.inertia=rs(f.inertia);
        self.v=rv(f.v);self.spin=rv(f.state.rate);
        let kb::PcPoint{x,y,z}=f.state.momentum;
        self.momentum=f.state.held.then_some(wide::Point([x,y,z]));
        self.prescribed_linear=rv(f.prescribed_linear);
        self.endpoint_moves=f.endpoint_moves;self.wake=f.wake;self.radius=f.radius;
        Ok(())
    }
    fn op(&self,id:u32,g:V,h:f32,t:tumble::Turn)->kb::P3BodyReply{
        kb::p3_body_apply(&self.loan(),id,true,false,kv(g),h,&kt(t.rate,t.momentum)).unwrap()
    }
    fn inspect(&self)->kb::P3BodyReply{self.op(5,V::ZERO,0.,Default::default())}
    pub fn read(w:&World,e:Entity,dt:f32)->Result<Self,StepError>{
        let mut f=kb::P3BodyFrame::default();
        f.id=u64::from(e.index)|(u64::from(e.generation)<<32);
        let transform=w.get::<Transform>(e);
        if let Some(p)=transform.as_ref(){f.pose=kp(p.0);}
        let mut columns=0;
        if let Some(r)=w.get::<RigidBody3D>(e){
            columns|=1;
            f.motion=r.motion_kind.into();f.ccd_mode=r.ccd_mode.into();
            f.reserved=u16::from_le_bytes(r.reserved).into();
            f.gravity_scale=r.gravity_scale;f.linear_damping=r.linear_damping;f.angular_damping=r.angular_damping;
        }
        if let Some(v)=w.get::<Velocity3D>(e){
            columns|=2;
            f.saved_linear=kv(vec3(v.linear));f.saved_angular=kv(vec3(v.angular));
            f.flags=v.flags.into();f.quiet=v.quiet_ticks.into();
        }
        if let Some(v)=w.get::<Forces3D>(e){
            columns|=4;
            f.force=kv(vec3(v.force));f.torque=kv(vec3(v.torque));
        }
        if let Some(m)=w.get::<MassProps3D>(e){columns|=8;f.mass=km(*m);}
        if let Some(t)=w.get::<KinematicTarget>(e){columns|=16;f.active=t.active;f.target=kp(t.pose);}
        let result=kb::p3_body_load(&f,columns,transform.is_some(),w.parent(e).is_some(),dt).unwrap();
        let mut b=Self::default();
        b.accept(result)?;
        Ok(b)
    }
    pub fn sync(&mut self){self.accept(self.op(1,V::ZERO,0.,Default::default())).unwrap()}
    pub fn dynamic(&self)->bool{self.inspect().dynamic}
    pub fn moving_prescription(&self)->bool{self.inspect().moving}
    pub fn awake(&self)->bool{self.inspect().awake}
    pub fn accelerate(&mut self,g:V,h:f32){self.accept(self.op(2,g,h,Default::default())).unwrap()}
    pub fn centre_offset(&self)->V{rv(self.inspect().offset)}
    pub(crate) fn angular_component(&self)->f32{self.inspect().component}
    pub fn origin(&self)->V{rv(self.inspect().frame.pose.t)}
    pub fn drift(&mut self,h:f32)->Result<(),StepError>{
        self.accept(self.op(3,V::ZERO,h,Default::default()))
    }
    pub fn drift_along(&mut self,h:f32,turn:tumble::Turn)->Result<(),StepError>{
        self.accept(self.op(4,V::ZERO,h,turn))
    }
}
