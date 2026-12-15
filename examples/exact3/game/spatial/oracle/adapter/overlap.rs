// The K owner publishes a new used length or requests storage and retries.
// Rust lends two word buffers and turns returned ranges into borrows.
use crate::{shape::point, Aabb, Grid};
use exact_game_core::{math::Vec3, Entity, World};
use game_k::shape as k;
use std::marker::PhantomData;

pub struct OverlapGrid<G> {
    rows: Vec<u32>,
    edges: Vec<u32>,
    used: u32,
    grid: PhantomData<G>,
}

impl<G: Grid> Default for OverlapGrid<G> {
    fn default() -> Self {
        assert!(k::game_space_graph_start(G::CELL, G::COARSE).unwrap());
        Self { rows: Vec::new(), edges: Vec::new(), used: 0, grid: PhantomData }
    }
}
impl<G> Clone for OverlapGrid<G> {
    fn clone(&self) -> Self {
        fn copy(src: &[u32]) -> Vec<u32> {
            let mut dst=vec![0;src.len()];
            assert!(k::game_space_graph_copy(src,&mut dst).unwrap());
            dst
        }
        Self {rows:copy(&self.rows),edges:copy(&self.edges),used:self.used,grid:PhantomData}
    }
}
fn bounds(b:Aabb)->k::SpaceBox3 { k::SpaceBox3{lo:point(b.min),hi:point(b.max)} }
impl<G: Grid> OverlapGrid<G> {
    pub fn neighbors(&self,id:u32)->&[u32] {
        let s=k::game_space_graph_span(&self.rows,id).unwrap();
        &self.edges[s.at as usize..][..s.count as usize]
    }
    pub fn query(&self,_:&World,b:Aabb,mut visit:impl FnMut(Entity)) {
        let mut start=0;
        loop {
            let r=k::game_space_graph_next(&self.rows,start,&bounds(b)).unwrap();
            match r.status {
                0=>return,
                1=>visit(Entity{index:r.required,generation:r.used}),
                _=>panic!("invalid spatial query box"),
            }
            start=r.required+1;
        }
    }
    pub fn remove(&mut self,id:u32) {
        k::game_space_graph_erase(&mut self.rows,&mut self.edges,id).unwrap();
    }
    pub fn update(&mut self,_:&World,e:Entity,b:Aabb,margin:Vec3) {
        loop {
            let r=k::game_space_graph_update(&mut self.rows,&mut self.edges,self.used,e.index,e.generation,&bounds(b),point(margin)).unwrap();
            match r.status {
                0=>{self.used=r.used;return;}
                1=>self.rows.resize(r.required as usize,0),
                2=>self.edges.resize(r.required as usize,0),
                3=>panic!("invalid spatial envelope"),
                4=>panic!("nonfinite spatial envelope"),
                _=>panic!("spatial storage exceeds a portable slice"),
            }
        }
    }
}
