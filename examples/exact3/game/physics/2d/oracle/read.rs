fn read_input(mut b:Body,present:bool,parented:bool,pose:Pose,target:KinematicTarget,dt:f32)->Result<Body,StepError>{
    let (rigid,mass,force,saved)=(b.rigid,b.mass,b.force,b.saved);
    let pose=present.then_some(Transform(pose)).ok_or(StepError::Invalid("missing rigid pose"))?;
    %read%
}
pub(super) fn probe_read(){
    use super::Words;
    let mut sample=Body::default();
    sample.rigid.motion_kind=2;
    sample.mass.inv_mass=1.;
    sample.mass.inv_inertia=6.;
    let check=|b:Body,present:bool,parented:bool,pose:Pose,target:KinematicTarget|{
        let dt=1./60.;
        let r=b.rigid;
        let m=b.mass;
        let result=read_input(b,present,parented,pose,target,dt);
        let (code,v)=match result {
            Ok(v)=>(0u32,v),
            Err(StepError::Invalid(name))=>{
                let errors=["nonfinite scalar","quaternion","rigid pose","missing rigid pose","parented root",
                            "body coefficients","reserved body flags","body","kinematic target"];
                let code=errors.iter().position(|x|*x==name).unwrap() as u32+1;
                (code,Body{pose:Pose::IDENTITY,..Default::default()})
            }
            _=>unreachable!()
        };
        case!("read",[present,parented,pose,r.motion_kind,r.ccd_mode,r.reserved[0],r.reserved[1],b.saved.flags,r.linear_damping,r.angular_damping,
            r.gravity_scale,vec2(m.local_centre),m.inv_mass,m.inv_inertia,vec2(b.force.force),b.force.torque,vec2(b.saved.linear),b.saved.angular,
            target.active,target.pose,dt],[code,v,v.mass.inv_mass,v.mass.inv_inertia,v.prescribed_linear]);
    };
    let pose=Pose{translation:Vec3::new(0.,0.5,0.),..Pose::IDENTITY};
    let target=KinematicTarget::default();
    %reserved%
        let mut b=sample;
        b.rigid.reserved=[r0,r1];
        check(b,true,false,pose,target);
    }}
    for i in 0..25{
        let mut b=sample;
        let mut t=target;
        let mut pose=pose;
        b.mass.local_centre=[0.5,-0.125];
        b.saved.linear=[1.,-2.];
        b.saved.angular=3.;
        match i{
            0|1=>{},
            2=>pose.rotation.w=f32::NAN,
            3=>pose.scale=Vec3::ZERO,
            4=>b.mass.inv_mass=-1.,
            5=>b.mass.inv_inertia=f32::INFINITY,
            6=>b.rigid.linear_damping=-0.5,
            7=>b.rigid.angular_damping=f32::NAN,
            8=>b.rigid.gravity_scale=f32::INFINITY,
            9=>b.force.force=[0.,f32::NAN],
            10=>b.saved.angular=f32::NAN,
            11=>b.saved.flags=2,
            12=>b.rigid.motion_kind=3,
            13=>b.rigid.ccd_mode=2,
            14=>b.mass.inv_mass=0.,
            15=>t.active=1,
            16=>b.rigid.ccd_mode=0x81,
            17=>b.rigid.motion_kind=0,
            18=>{b.rigid.motion_kind=1;t.active=2;},
            _=>{
                b.rigid.motion_kind=1;
                t.active=1;
                t.pose=Pose{translation:Vec3::new(-0.2,1.,0.),rotation:Quat::from_axis_angle(Vec3::Z,(i as f32-21.)*0.55),..Pose::IDENTITY};
                if i==24 {t.pose.scale.x=0.;}
            }
        }
        check(b,i!=0,i==1,pose,t);
    }
}
