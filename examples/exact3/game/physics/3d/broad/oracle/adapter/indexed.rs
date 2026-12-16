// One column loan per marked entity. Contents follow the physics
// core schema in wire order. A missing column has no payload.
pub(super) trait BroadInput:inputs::Indexed{
    const KIND:u32;
    fn stored(p:&Proxy)->Option<Self>;
    fn cells(self)->Vec<u32>;
}
macro_rules! broad_column{
    ($ty:ty,$tag:expr,$p:ident,$prior:expr,$r:ident,$cells:expr)=>{
        impl BroadInput for $ty{
            const KIND:u32=$tag;
            fn stored($p:&Proxy)->Option<Self>{$prior}
            fn cells(self)->Vec<u32>{let $r=self; $cells}
        }
    }
}
broad_column!(RigidBody3D,4,p,Some(p.body.rigid),r,
    vec![r.motion_kind.into(),r.ccd_mode.into(),r.reserved[0].into(),r.reserved[1].into(),
        r.gravity_scale.to_bits(),r.linear_damping.to_bits(),r.angular_damping.to_bits()]);
broad_column!(Velocity3D,6,p,Some(p.body.saved),r,
    r.linear.into_iter().chain(r.angular).map(f32::to_bits)
        .chain([r.quiet_ticks.into(),r.flags.into()]).collect());
broad_column!(Forces3D,8,p,Some(p.body.force),r,
    r.force.into_iter().chain(r.torque).map(f32::to_bits).collect());
broad_column!(MassProps3D,10,p,p.inputs.mass,r,
    r.local_centre.into_iter().chain([r.inv_mass]).chain(r.inv_inertia).map(f32::to_bits).collect());
broad_column!(Material,11,p,Some(p.material),r,vec![r.friction.to_bits(),r.restitution.to_bits()]);
broad_column!(ShapeRef,12,p,p.inputs.shape,r,vec![r.table_kind,r.ordinal]);
broad_column!(RollingResistance,32,p,Some(RollingResistance{arm:p.rolling}),r,vec![r.arm.to_bits()]);
broad_column!(Transform,33,p,p.inputs.pose.map(Transform),r,{
    let t=r.0;
    [t.translation.x,t.translation.y,t.translation.z,t.rotation.x,t.rotation.y,t.rotation.z,
        t.rotation.w,t.scale.x,t.scale.y,t.scale.z].map(f32::to_bits).to_vec()
});
broad_column!(Collider,34,p,p.collider,r,{
    use exact_game_collide::Shape;
    let (tag,v)=match r.shape{
        Shape::Sphere{radius}=>(0,V::new(radius,0.,0.)),
        Shape::Capsule{radius,half_height}=>(1,V::new(radius,half_height,0.)),
        Shape::Box{half}=>(2,half),
        _=>unreachable!(),
    };
    vec![tag,v.x.to_bits(),v.y.to_bits(),v.z.to_bits(),r.offset.x.to_bits(),r.offset.y.to_bits(),
        r.offset.z.to_bits(),r.on,r.touches,r.sensor as u32]
});
