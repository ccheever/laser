// The K owner publishes a new used length or requests storage and retries.
// Rust lends word buffers and turns returned ranges into borrows.
use crate::{query::refuse, shape::point, Aabb, Grid};
use exact_game_core::{math::Vec3, Entity, World};
use game_k::shape as k;
use std::marker::PhantomData;

pub struct OverlapGrid<G> {
    rows: Vec<u32>,
    edges: Vec<u32>,
    cells: Vec<u32>,
    hits: Vec<u64>,
    used: u32,
    pages: Option<Pages>,
    grid: PhantomData<G>,
}

impl<G: Grid> Default for OverlapGrid<G> {
    fn default() -> Self {
        let mut cells = vec![0; 168];
        assert!(k::game_space_graph_init(&mut cells, G::CELL, G::COARSE).unwrap());
        Self {
            cells,
            hits: Vec::new(),
            rows: Vec::new(),
            edges: Vec::new(),
            used: 0,
            pages: None,
            grid: PhantomData,
        }
    }
}
impl<G> Clone for OverlapGrid<G> {
    fn clone(&self) -> Self {
        fn copy(src: &[u32]) -> Vec<u32> {
            let mut dst = vec![0; src.len()];
            assert!(k::game_space_graph_copy(src, &mut dst).unwrap());
            dst
        }
        Self {
            cells: copy(&self.cells),
            hits: Vec::new(),
            rows: copy(&self.rows),
            edges: copy(&self.edges),
            used: self.used,
            pages: self.pages.clone(),
            grid: PhantomData,
        }
    }
}
fn bounds(b: Aabb) -> k::SpaceBox3 {
    k::SpaceBox3 {
        lo: point(b.min),
        hi: point(b.max),
    }
}
impl<G: Grid> OverlapGrid<G> {
    pub fn neighbors(&self, id: u32) -> &[u32] {
        if let Some(p) = &self.pages {
            return p.neighbors(id);
        }
        let s = k::game_space_graph_span(&self.rows, id).unwrap();
        &self.edges[s.at as usize..][..s.count as usize]
    }
    #[allow(unexpected_cfgs)]
    pub fn query(&self, _: &World, b: Aabb, mut visit: impl FnMut(Entity)) {
        let mut scratch = [0u64; 32];
        let mut more;
        let mut result =
            k::game_space_graph_query(&self.rows, &self.cells, &mut scratch, &bounds(b)).unwrap();
        let hits: &[u64] = if result.status == 7 {
            more = vec![0; result.required as usize];
            result =
                k::game_space_graph_query(&self.rows, &self.cells, &mut more, &bounds(b)).unwrap();
            &more
        } else {
            &scratch
        };
        // K selects the first refusal. Use the host's panic transport and
        // the same delivery switch and Vec3 Debug implementation as View.
        match result.status {
            0 => {}
            8 => refuse!("an in_box query's min is not finite; ask with every coordinate finite";
                "an in_box query's min is {:?}; ask with every coordinate finite", b.min),
            9 => refuse!("an in_box query's max is not finite; ask with every coordinate finite";
                "an in_box query's max is {:?}; ask with every coordinate finite", b.max),
            2 => {
                refuse!("an in_box query's min is past its max on an axis; give the least corner first";
                "an in_box query's min {:?} is past its max {:?} on an axis; give the least corner first", b.min, b.max)
            }
            status => panic!("unexpected query status {status}"),
        }
        if let Some(p) = &self.pages {
            return p.visit(&bounds(b), u64::MAX, visit);
        }
        for &pair in &hits[..result.required as usize] {
            visit(Entity {
                index: (pair >> 32) as u32,
                generation: pair as u32,
            });
        }
    }
    pub fn remove(&mut self, id: u32) {
        if let Some(p) = &mut self.pages {
            return p.remove(id);
        }
        k::game_space_graph_erase(&mut self.cells, &mut self.rows, &mut self.edges, id).unwrap();
    }
    pub fn update(&mut self, _: &World, e: Entity, b: Aabb, margin: Vec3) {
        loop {
            if let Some(p) = &mut self.pages {
                return p.update(e, b, margin);
            }
            let r = k::game_space_graph_update(
                &mut self.cells,
                &mut self.hits,
                &mut self.rows,
                &mut self.edges,
                self.used,
                e.index,
                e.generation,
                &bounds(b),
                point(margin),
            )
            .unwrap();
            // Force the same migration at a small loan boundary in the trace driver.
            if r.status == 5
                || (r.status == 1
                    && self.rows.len() >= 28
                    && std::env::var_os("PORT_SMALL_PAGES").is_some())
            {
                self.pages = Some(Pages::migrate(&self.rows, &self.edges));
                self.rows = Vec::new();
                self.edges = Vec::new();
                self.hits = Vec::new();
                self.cells = vec![0; 168];
                // Keep the empty packed directory for identical query validation.
                assert!(k::game_space_graph_init(&mut self.cells, G::CELL, G::COARSE).unwrap());
                continue;
            }
            match r.status {
                0 => {
                    self.used = r.used;
                    return;
                }
                1 => self.rows.resize(r.required as usize, 0),
                2 => self.edges.resize(r.required as usize, 0),
                6 => self.cells.resize(
                    (r.required as usize)
                        .max(self.cells.len().saturating_mul(2).min(u32::MAX as usize)),
                    0,
                ),
                7 => self.hits.resize(r.required as usize, 0),
                3 => panic!("invalid spatial envelope"),
                4 => panic!("nonfinite spatial envelope"),
                status => panic!("unexpected graph status {status}"),
            }
        }
    }
}
