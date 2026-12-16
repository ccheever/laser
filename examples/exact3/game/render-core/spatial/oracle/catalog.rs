impl Spatial {
    fn publish(&mut self, changes: &[k::RcSpatialUpdate], mode:u32) {
        let split = self.mesh.len().min(u32::MAX as usize);
        let (rows, tail) = self.mesh.split_at_mut(split);
        let extra = !tail.is_empty();
        let mut spare = k::RcSpatialMesh::default();
        let result = k::rc_spatial_publish(rows, tail.first_mut().unwrap_or(&mut spare),
            extra, changes, mode, self.arrival).unwrap();
        assert_ne!(result, 0);
        self.arrival = result as u32;
        // The unmodified unit fixture reads Box3.lo and Box3.hi directly.
        // It observes the K result. No renderer read uses this projection.
        #[cfg(all(test,debug_assertions))]
        for change in changes {
            let index=change.index as usize;
            let b=Box3::decoded(self.mesh[index].local);
            if index==self.bounds.len() { self.bounds.push(b); }
            else { self.bounds[index]=b; }
        }
    }

    pub(crate) fn replace_mesh(&mut self, index:u32, b:Box3) {
        self.publish(&[k::RcSpatialUpdate {index, local:b.raw()}],0);
    }

    pub(crate) fn publish_mesh(&mut self, bounds:&[(BoundId,Vec3,Vec3)]) {
        let mut batch=[k::RcSpatialUpdate::default();64];
        for (page, updates) in bounds.chunks(batch.len()).enumerate() {
            for (row,&(id,lo,hi)) in batch.iter_mut().zip(updates) {
                *row=k::RcSpatialUpdate {index:id.2,local:Box3{lo,hi}.raw()};
            }
            self.publish(&batch[..updates.len()],if page==0 {1} else {2});
        }
    }

    pub(crate) fn subscribers(&self, ids:&[u32], live:&[u8], id:Option<u32>, hits:&mut [u32]) -> usize {
        let (rows,tail)=self.mesh.split_at(self.mesh.len().min(u32::MAX as usize));
        let last=tail.first().copied().unwrap_or_default();
        let result=k::rc_spatial_subscribers(rows,&last,!tail.is_empty(),ids,live,
            id.is_none(),id.unwrap_or_default(),self.arrival,hits).unwrap();
        assert_ne!(result,0);
        result as u32 as usize
    }
}
