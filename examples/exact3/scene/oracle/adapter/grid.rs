use super::Snapshot;
#[derive(Default)]
struct Origins { keys:Vec<u32>, grid:Vec<f64> }
#[cfg(test)]
impl Origins {
    fn contains_key(&self,id:&u32)->bool{
        scene_k::ffi::scene_grid_slot(&self.keys,&self.grid,*id).unwrap()!=0
    }
}
#[derive(Default)]
pub struct PixelGrid { origins:Origins, changed:Vec<u32> }
impl PixelGrid {
    pub fn update(&mut self,s:&Snapshot,whole:bool,scale:f64,dirty:&[u32],removed:impl IntoIterator<Item=u32>)->&[u32]{
        let mut ids=Vec::new();
        let mut coords=Vec::new();
        let mut forest=vec![s.roots.len() as u32];
        forest.extend(&s.roots);
        for (&id,item) in &s.items {
            ids.push(id);
            coords.extend([item.node.x as f64,item.node.y as f64]);
            forest.push(item.children.len() as u32);
            forest.extend(&item.children);
        }
        let removed:Vec<_>=removed.into_iter().collect();
        let n=self.origins.keys.len().max(ids.len()+1);
        self.origins.keys.resize(n,0);
        self.origins.grid.resize(3*n,0.);
        self.changed.resize(n-1,0);
        let count=scene_k::ffi::scene_sparse_update(&mut self.origins.keys,&mut self.origins.grid,
            &ids,&forest,&coords,whole,scale,dirty,&removed,&mut vec![0;3*n],&mut vec![0.;2*n],
            &mut vec![0;dirty.len()],&mut vec![0;n.max(dirty.len())],&mut self.changed).unwrap();
        assert_ne!(count,u32::MAX);
        self.changed.truncate(count as usize);
        &self.changed
    }
    pub fn frame(&self,parent:Option<u32>,rect:[f64;4])->[f64;4]{
        let mut dst=[0.;4];
        let blank=[0.;3];
        let grid=if self.origins.grid.is_empty(){&blank[..]}else{&self.origins.grid};
        assert!(scene_k::ffi::scene_sparse_frame(&self.origins.keys,grid,parent.is_some(),parent.unwrap_or(0),&rect,&mut dst).unwrap());
        dst
    }
}
