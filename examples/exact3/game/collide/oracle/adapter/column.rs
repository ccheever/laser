
// Translate the admitted Rust enum at the edge. K owns the stored layout.
pub(crate) fn column(c: &crate::Collider) -> port_ffi::CoCollider {
    let shape=match c.shape {
        Shape::Sphere{radius}=>port_ffi::co_sphere(radius.to_bits()),
        Shape::Capsule{radius,half_height}=>port_ffi::co_capsule(radius.to_bits(),half_height.to_bits()),
        Shape::Box{half}=>port_ffi::co_box(half.x.to_bits(),half.y.to_bits(),half.z.to_bits()),
    }.unwrap();
    let o=c.offset;
    port_ffi::CoCollider{shape,offset_x:o.x.to_bits(),offset_y:o.y.to_bits(),
        offset_z:o.z.to_bits(),on:c.on,touches:c.touches,sensor:u32::from(c.sensor)}
}
