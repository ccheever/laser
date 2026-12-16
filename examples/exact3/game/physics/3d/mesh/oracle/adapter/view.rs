// A placed mesh keeps the same immutable words alive across callbacks.
// Source patches have ghost support triangles outside their visible tree.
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
    vertices: Vec<V>,
    triangles: Vec<[u32; 3]>,
    #[cfg(test)]
    normals: Vec<V>,
}

impl TriMesh3D {
    fn project(store: Vec<u32>) -> Self {
        Self::bind(Shared::new(store), false, 0)
    }

    pub(super) fn bind(words: Shared<Vec<u32>>, table: bool, ordinal: u64) -> Self {
        let view = k::p3_mesh_publish(&words, table, ordinal).unwrap();
        assert_ne!(view.length, 0);
        Self::borrow(Loan { words, view: Some(view) })
    }

    fn transient(words: Vec<u32>) -> Self {
        Self::borrow(Loan { words: Shared::new(words), view: None })
    }

    // Typed projections exist solely for topology() and the stock normal test.
    fn borrow(store: Loan) -> Self {
        let v = k::p3_mesh_topology(&store, false).unwrap();
        let t = k::p3_mesh_topology(&store, true).unwrap();
        let vectors = |at: usize, n: u32| {
            store[at..].chunks_exact(3).take(n as usize).map(|p| {
                V::new(f32::from_bits(p[0]), f32::from_bits(p[1]), f32::from_bits(p[2]))
            }).collect()
        };
        let vertices = vectors(v.start as usize, v.count);
        let triangles = store[t.start as usize..].chunks_exact(3).take(t.count as usize)
            .map(|p| p.try_into().unwrap()).collect();
        #[cfg(test)]
        let normals = vectors(t.start as usize + 3 * t.count as usize, t.count);
        Self { vertices, triangles, #[cfg(test)] normals, store }
    }
}
