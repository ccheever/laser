impl TriMesh3D {
    pub fn topology(&self) -> (&[V], &[[u32; 3]]) {
        let vertices = k::p3_mesh_topology(&self.store, false).unwrap();
        let triangles = k::p3_mesh_topology(&self.store, true).unwrap();
        (&self.vertices[..vertices.count as usize], &self.triangles[..triangles.count as usize])
    }

    pub fn triangle_clusters(&self) -> Vec<u32> {
        let span = k::p3_mesh_topology(&self.store, true).unwrap();
        let mut result = vec![0; span.count as usize];
        assert_eq!(k::p3_mesh_clusters(&self.store, &mut result).unwrap(), 0);
        result
    }
}
