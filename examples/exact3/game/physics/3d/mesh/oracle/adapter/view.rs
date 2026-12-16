// The owner of a placed range keeps its immutable words alive across
// callbacks. Source support faces use a different transient tree.
#[derive(Clone, Debug)]
pub(super) struct Loan {
    words: Shared<Vec<u32>>,
    view: Option<k::P3MeshView>,
}

impl std::ops::Deref for Loan {
    type Target = [u32];

    fn deref(&self) -> &[u32] {
        match self.view {
            Some(v) => &self.words[v.start as usize..][..v.length as usize],
            None => &self.words,
        }
    }
}

impl PartialEq for Loan {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TriMesh3D {
    pub(super) store: Loan,
    // Vec3 is a foreign type. The public Rust signature borrows &[Vec3].
    vertices: Box<[V]>,
    #[cfg(test)]
    triangles: Vec<[u32; 3]>,
    #[cfg(test)]
    normals: Box<[V]>,
}

impl TriMesh3D {
    fn project(store: Vec<u32>) -> Self {
        let view = k::p3_mesh_publish(&store, false, 0).unwrap();
        assert_ne!(view.length, 0);
        Self::bind(Shared::new(store), view)
    }

    pub(super) fn bind(words: Shared<Vec<u32>>, view: k::P3MeshView) -> Self {
        Self::borrow(Loan { words, view: Some(view) })
    }

    fn transient(words: Vec<u32>) -> Self {
        Self::borrow(Loan { words: Shared::new(words), view: None })
    }

    fn borrow(store: Loan) -> Self {
        let vectors = |normal| {
            let span = k::p3_mesh_topology(&store, normal).unwrap();
            let mut rows = vec![k::GMV3::default(); span.count as usize];
            assert!(k::p3_mesh_vectors(&store, normal, &mut rows).unwrap());
            rows.into_iter().map(|p| V::new(p.x, p.y, p.z)).collect()
        };
        let vertices = vectors(false);
        #[cfg(test)]
        let normals = vectors(true);
        #[cfg(test)]
        let triangles = Self::faces(&store).to_vec();
        Self { vertices, #[cfg(test)] triangles, #[cfg(test)] normals, store }
    }

    fn faces(store: &[u32]) -> &[[u32; 3]] {
        let span = k::p3_mesh_topology(store, true).unwrap();
        &store[span.start as usize..].as_chunks::<3>().0[..span.count as usize]
    }

    pub fn topology(&self) -> (&[V], &[[u32; 3]]) {
        (&self.vertices, Self::faces(&self.store))
    }

    pub fn triangle_clusters(&self) -> Vec<u32> {
        let mut ids = vec![0; Self::faces(&self.store).len()];
        assert_eq!(k::p3_mesh_clusters(&self.store, &mut ids).unwrap(), 0);
        ids
    }
}
