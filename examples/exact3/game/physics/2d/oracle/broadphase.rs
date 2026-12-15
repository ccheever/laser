pub(super) fn probe_bounds(){
    let mut p=Proxy{id:EntityKey::default(),body:Body::default(),collider:None,
        material:Material::default(),rolling:0.,parts:Geometry::default(),source:None,
        bound:bounds(&[V::ZERO],0.),placed:Geometry::default(),
        inputs:inputs::Inputs{mass:None,shape:None,pose:None,relative:Pose::IDENTITY}};
    let c=PhysicsConfig::default();
    let g=V::new(0.,-10.);
    for i in 0..6{
        p.body.rigid.motion_kind=i%3;
        p.body.mass.inv_mass=0.25;
        p.body.mass.inv_inertia=0.5;
        p.body.v=V::new(1.,-1.);
        p.body.force.force=[-2.,0.5];
        p.body.force.torque=0.2;
        p.body.radius=2.;
        p.body.wake=i>2;
        p.body.spin=if i==5 {400.} else {-0.5};
        let b=p.body;
        let base=p.resting_bound(c.slop);
        let (v,r)=b.sweep_motion(b.radius);
        let a=p.predict(c,g).unwrap();
        case!("predict",[xy(base.min),xy(base.max),b.awake()||b.wake,b.dynamic(),g,b.rigid.gravity_scale,vec2(b.force.force),
            b.mass.inv_mass,b.force.torque,b.mass.inv_inertia,c.dt,v,r,b.spin],[true,xy(a.min),xy(a.max)]);
    }
    {
        p.body.rigid.gravity_scale=f32::MAX;
        let b=p.body;
        let base=p.resting_bound(c.slop);
        let (v,r)=b.sweep_motion(b.radius);
        assert!(p.predict(c,g).is_err());
        case!("predict",[xy(base.min),xy(base.max),b.awake()||b.wake,b.dynamic(),g,b.rigid.gravity_scale,vec2(b.force.force),
            b.mass.inv_mass,b.force.torque,b.mass.inv_inertia,c.dt,v,r,b.spin],[false,xy(base.min),xy(base.max)]);
    }
    let mut q=p.clone();
    for (a,x,b,y) in [(0,1,1,1),(1,0,1,1),(2,1,1,2),(u32::MAX,4,4,u32::MAX)]{
        let c=Collider::new(Shape::Sphere{radius:1.});
        p.collider=Some(Collider{on:a,touches:x,..c});
        q.collider=Some(Collider{on:b,touches:y,..c});
        case!("allows",[a,x,b,y],[p.allows(&q)]);
    }
}
