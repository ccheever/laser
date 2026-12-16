fn marker_and_wire()->String {
    use crate::near::{Facet,Triangles};
    use exact_game_core::Entity;
    let a=Facet(&Triangles);
    let b=Facet(&Triangles);
    let lo=Entity{index:17,generation:1};
    let hi=Entity{index:20,generation:2};
    let list=Contacts::new(vec![Contact::new(lo,hi,Phase::Began),Contact::new(hi,lo,Phase::Ended)]);
    use exact_game_math::{Pose, Vec3};
    let place=|shape|crate::Placed::new(&shape,Vec3::ZERO,&Pose::IDENTITY).unwrap();
    let sphere=place(crate::Shape::Sphere{radius:0.5});
    let capsule=place(crate::Shape::Capsule{radius:0.5,half_height:1.});
    let (hit,exhausted)=crate::sweep_traced(&sphere,Vec3::ZERO,&capsule,64);
    assert!(!exhausted);
    let h=hit.unwrap();
    let axis=[h.normal.x,h.normal.y,h.normal.z,h.depth].map(f32::to_bits);
    format!("{} {a:?} {:?} {axis:?}",a==b,exact_game_data::encode(&list))
}
