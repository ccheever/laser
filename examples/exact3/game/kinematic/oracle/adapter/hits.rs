// Collide owns the query output. Reuse one numeric loan for the K sort.
// The adapter only converts the public Hit fields, including the opaque Part.
#[derive(Default)]
pub(crate) struct HitScratch(Vec<k::KinHitRow>);
impl HitScratch {
    fn arrange(&mut self, hits:&mut [Hit], penetrating:bool) {
        self.0.clear();
        self.0.extend(hits.iter().map(|h|k::KinHitRow{
            owner:entity_key(h.entity),part:h.part.map_or(0,|p|p.bits()),
            present:h.part.is_some().into(),exact:h.exact.into(),
            distance:h.distance.to_bits(),depth:h.depth.to_bits(),px:h.point.x,py:h.point.y,pz:h.point.z,
            nx:h.normal.x,ny:h.normal.y,nz:h.normal.z,sequence:0
        }));
        let n=k::kin_hits(&mut self.0,penetrating).unwrap();
        assert_eq!(n as usize,hits.len());
        for (dst,row) in hits.iter_mut().zip(&self.0) {
            let entity=Entity{index:(row.owner>>32) as u32,generation:row.owner as u32};
            *dst=Hit::new(entity,f32::from_bits(row.distance),Vec3::new(row.px,row.py,row.pz),
                Vec3::new(row.nx,row.ny,row.nz),f32::from_bits(row.depth));
            dst.exact=row.exact!=0;
            let cell=|word:u64|(word as u32 ^ (1<<31)) as i32;
            dst.part=(row.present!=0).then(||collide::Part::cell([cell(row.part>>32),cell(row.part)]));
        }
    }
}
