impl Geometry {
    pub(super) fn face_count(&self) -> usize {
        match self.kind {
            Kind::Box(_) | Kind::Hull(_) => k::p3_view_face_count(&frame(self), store(self)).unwrap() as usize,
            _ => 0,
        }
    }
    pub(super) fn face(&self, i: usize) -> &[u32] {
        static BOX_FACES: std::sync::OnceLock<[[u32; 4]; 6]> = std::sync::OnceLock::new();
        match &self.kind {
            Kind::Hull(h) => &h.faces[i],
            Kind::Box(_) => &BOX_FACES.get_or_init(|| std::array::from_fn(|f| {
                std::array::from_fn(|j| k::p3_view_box_face(&frame(self), f as _, j as _).unwrap())
            }))[i],
            _ => unreachable!(),
        }
    }
    pub(super) fn edges(&self) -> &[[u32; 4]] {
        static BOX_EDGES: std::sync::OnceLock<[[u32; 4]; 12]> = std::sync::OnceLock::new();
        match &self.kind {
            Kind::Hull(h) => &h.edges,
            Kind::Box(_) => BOX_EDGES.get_or_init(|| std::array::from_fn(|j| {
                let e = k::p3_view_box_edge(&frame(self), j as _).unwrap();
                [e.a,e.b,e.u,e.v]
            })),
            _ => unreachable!(),
        }
    }
    pub(super) fn normal(&self, i: usize) -> V {
        rv(k::p3_view_normal(&frame(self), store(self), i as _).unwrap())
    }
    pub(super) fn point(&self, i: u32) -> V {
        rv(k::p3_view_point(&frame(self), store(self), i).unwrap())
    }
    pub(super) fn local_point(&self, i: u32) -> V {
        rv(k::p3_view_local(&frame(self), store(self), i).unwrap())
    }
    pub(super) fn support(&self, n: V) -> u32 {
        k::p3_view_support(&frame(self), store(self), kv(n)).unwrap()
    }
    pub(super) fn incident(&self, n: V) -> usize {
        k::p3_view_incident(&frame(self), store(self), kv(n)).unwrap() as _
    }
    #[cfg(test)]
    fn radius_on(&self, n: V, h: V) -> f32 {
        let mut f = frame(self);
        f.half = kv(h);
        k::p3_view_radius(&f, kv(n)).unwrap()
    }
}
