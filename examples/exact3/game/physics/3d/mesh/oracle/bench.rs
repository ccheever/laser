use exact_game_math::Vec3 as V;
use exact_game_physics_3d::TriMesh3D;
use mesh_bridge as k;
use std::{hint::black_box, time::Instant};

#[cfg(heap)]
mod memory {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    pub static LIVE: AtomicUsize = AtomicUsize::new(0);
    pub static PEAK: AtomicUsize = AtomicUsize::new(0);
    pub struct Counter;
    #[global_allocator]
    static ALLOCATOR: Counter = Counter;
    unsafe impl GlobalAlloc for Counter {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let p = System.alloc(layout);
            if !p.is_null() {
                PEAK.fetch_max(LIVE.fetch_add(layout.size(), Relaxed) + layout.size(), Relaxed);
            }
            p
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            LIVE.fetch_sub(layout.size(), Relaxed);
            System.dealloc(ptr, layout);
        }
    }
}

fn seal(input: &[u32], laser: bool) -> Option<Vec<u32>> {
    let [n, t] = [input[0], input[1]];
    if laser {
        let owned = input.to_vec();
        let mut table = vec![0; k::p3_mesh_words(n, t).unwrap() as usize];
        let mut scratch = vec![0; k::p3_mesh_scratch(t).unwrap() as usize];
        if k::p3_mesh_seal(&owned, &mut table, &mut scratch).unwrap() != 0 { return None; }
        drop(scratch);
        drop(owned);
        let mut ids = vec![0; t as usize];
        assert_eq!(k::p3_mesh_clusters(&table, &mut ids).unwrap(), 0);
        Some(ids)
    } else {
        let (vertices, triangles) = input[2..].split_at(n as usize * 3);
        let v = vertices.chunks_exact(3).map(|p| {
            V::new(f32::from_bits(p[0]), f32::from_bits(p[1]), f32::from_bits(p[2]))
        }).collect();
        let f = triangles.chunks_exact(3).map(|t| t.try_into().unwrap()).collect();
        TriMesh3D::seal(v, f).ok().map(|m| m.triangle_clusters())
    }
}

fn main() {
    let tables: Vec<Vec<u32>> = include_str!("tables.txt").lines().map(|line| {
        let mut words = line.split_whitespace().skip(1);
        let [n, t, _]: [u32; 3] = std::array::from_fn(|_| words.next().unwrap().parse().unwrap());
        [n,t].into_iter().chain(words.take(3*(n+t) as usize).map(|x| u32::from_str_radix(x,16).unwrap())).collect()
    }).collect();
    for row in &tables { assert_eq!(seal(row, false), seal(row, true)); }
    let rounds = if cfg!(heap) { 1 } else { 32 };
    for pair in 0..if cfg!(heap) { 1 } else { 5 } {
        for laser in [pair%2==1, pair%2==0] {
            #[cfg(heap)]
            let start = memory::LIVE.load(std::sync::atomic::Ordering::Relaxed);
            #[cfg(heap)]
            memory::PEAK.store(start, std::sync::atomic::Ordering::Relaxed);
            let now = Instant::now();
            for _ in 0..rounds {
                for row in &tables { black_box(seal(black_box(row), laser)); }
            }
            let elapsed = now.elapsed().as_nanos();
            #[cfg(heap)]
            let elapsed = memory::PEAK.load(std::sync::atomic::Ordering::Relaxed) - start;
            println!("{pair} {} {} {rounds} {elapsed}", if laser { "K" } else { "Rust" }, tables.len());
        }
    }
}
