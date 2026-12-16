let mut scratch=self.scratch.borrow_mut();
let rows=&mut scratch.ordered;
for list in out {
    rows.clear();
    rows.extend(list.iter().map(|h|port_ffi::CoHitRow {
        entity: ((h.entity.index as u64)<<32)|h.entity.generation as u64,
        part: h.part.map_or(0,crate::Part::bits), has_part: h.part.is_some() as u32,
        distance:h.distance.to_bits(), depth:h.depth.to_bits(), exact:h.exact as u32,
        px:h.point.x.to_bits(), py:h.point.y.to_bits(), pz:h.point.z.to_bits(),
        nx:h.normal.x.to_bits(), ny:h.normal.y.to_bits(), nz:h.normal.z.to_bits(), ordinal:0,
    }));
    assert!(port_ffi::co_sort_hits(rows).unwrap());
    for (hit,r) in list.iter_mut().zip(rows.iter()) {
        let v=|x,y,z|Vec3::new(f32::from_bits(x),f32::from_bits(y),f32::from_bits(z));
        *hit=Hit{
            entity:Entity{index:(r.entity>>32) as u32,generation:r.entity as u32},
            part:(r.has_part!=0).then(||crate::Part::from_bits(r.part)),
            distance:f32::from_bits(r.distance), depth:f32::from_bits(r.depth), exact:r.exact!=0,
            point:v(r.px,r.py,r.pz), normal:v(r.nx,r.ny,r.nz),
        };
    }
}
