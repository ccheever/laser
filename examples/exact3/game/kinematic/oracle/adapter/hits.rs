// Keep the same scratch across sweeps. K computes the stable permutation,
// and the host moves the opaque Collide payloads using that permutation.
#[derive(Default)]
pub(crate) struct HitScratch {
    ranks:Vec<u64>,
    owners:Vec<u64>,
    parts:Vec<u64>,
    order:Vec<u32>,
    source:Vec<Hit>,
}
impl HitScratch {
    fn arrange(&mut self, hits:&mut [Hit], penetrating:bool) {
        self.ranks.clear();
        self.owners.clear();
        self.parts.clear();
        for h in &*hits {
            let metric=if penetrating {h.depth} else {h.distance};
            self.ranks.push(u64::from(metric.to_bits()) | (u64::from(h.part.is_some())<<32));
            self.owners.push(entity_key(h.entity));
            self.parts.push(h.part.map_or(0,|p|p.bits()));
        }
        self.order.resize(hits.len(),0);
        assert!(k::kin_hits(&self.ranks,&self.owners,&self.parts,&mut self.order,penetrating).unwrap());
        self.source.clear();
        self.source.extend_from_slice(hits);
        for (dst,&slot) in hits.iter_mut().zip(&self.order) {
            *dst=self.source[slot as usize];
        }
    }
}
