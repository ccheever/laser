impl TriMesh3D {
    pub(super) fn query_triangles(
        &self, g: &Geometry, at: Pose, request: Aabb, mut visit: impl FnMut([Point; 3]),
    ) {
        let basis = kg::p3_query_frame(&k_frame(g), &k_pose(at)).unwrap();
        let area = kg::P3Box { lo: kv(request.min), hi: kv(request.max) };
        let mut start = 0;
        loop {
            let row = kg::p3_mesh_next_leaf(&basis, &self.store, &area, start).unwrap();
            if row.next == 0 { return; }
            visit([row.a, row.b, row.c].map(rw));
            start = row.next;
        }
    }
}
