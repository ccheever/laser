// Keys, capacity and ordering are managed by K. The retain loan at each
// live position owns its Rust destructor until K asks us to move it.
#[derive(Default)]
struct Layers {
    index: gm_layers::GmLayerIndex,
    keys: Vec<u32>,
    handles: Vec<MetalSurface>,
}

impl Layers {
    fn is_empty(&self) -> bool {
        gm_layers::gm_layers_empty(self.index).unwrap()
    }
    fn position(&self, id: &SurfaceId) -> usize {
        gm_layers::gm_layers_find(self.index, &self.keys, id.0).unwrap() as usize
    }
    fn contains_key(&self, id: &SurfaceId) -> bool {
        self.get(id).is_some()
    }
    fn get(&self, id: &SurfaceId) -> Option<&MetalSurface> {
        self.handles.get(self.position(id))
    }
    fn get_mut(&mut self, id: &SurfaceId) -> Option<&mut MetalSurface> {
        let i = self.position(id);
        self.handles.get_mut(i)
    }
    fn insert(&mut self, id: SurfaceId, value: MetalSurface) -> Option<MetalSurface> {
        let capacity = gm_layers::gm_layers_capacity(self.index, self.keys.len() as u32).unwrap();
        if capacity != 0 {
            self.keys.resize(capacity as usize, 0);
        }
        let old = self.index.count;
        let at = gm_layers::gm_layers_edit(&mut self.index, &mut self.keys, id.0, false).unwrap() as usize;
        if old == self.index.count {
            Some(std::mem::replace(&mut self.handles[at], value))
        } else {
            self.handles.insert(at, value);
            None
        }
    }
    fn remove(&mut self, id: &SurfaceId) -> Option<MetalSurface> {
        let at = gm_layers::gm_layers_edit(&mut self.index, &mut self.keys, id.0, true).unwrap() as usize;
        (at != self.keys.len()).then(|| self.handles.remove(at))
    }
    fn into_keys(mut self) -> impl Iterator<Item = SurfaceId> {
        self.keys.truncate(self.index.count as usize);
        gm_layers::gm_layers_clear(&mut self.index).unwrap();
        self.keys.into_iter().zip(self.handles).map(|(id, _)| SurfaceId(id))
    }
    fn values(&self) -> impl Iterator<Item = &MetalSurface> {
        self.handles[..self.index.count as usize].iter()
    }
}
impl std::ops::Index<&SurfaceId> for Layers {
    type Output = MetalSurface;
    fn index(&self, id: &SurfaceId) -> &MetalSurface {
        self.get(id).expect("attached surface")
    }
}
