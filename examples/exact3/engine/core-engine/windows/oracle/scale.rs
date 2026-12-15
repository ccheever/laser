use exact_core_engine::{ExactApp, NavSnapshot};
use std::time::Instant;
mod k {
    include!(env!("WINDOW_BINDINGS"));
}
fn text(b: &mut Vec<u8>, s: &str) {
    b.extend((s.len() as u32).to_le_bytes());
    b.extend(s.as_bytes());
}
fn main() {
    for n in [200, 500, 1000, 2000] {
        let app = ExactApp::new(exact_plan::builder::PlanBuilder::new(0, 0).plan().clone());
        let start = Instant::now();
        for sid in 1..=n {
            app.register_window(sid, Some("win".to_owned()), || {});
        }
        let rust = start.elapsed();
        let mut rows = vec![0; 1 + 3 * n as usize];
        let mut pool = vec![0; 3 * n as usize];
        let start = Instant::now();
        for sid in 1..=n {
            assert_eq!(
                k::ce_exact_app_register_window(&mut rows, &mut pool, sid, true, b"win").unwrap(),
                sid
            );
        }
        println!("register {n} Rust {rust:?} K {:?}", start.elapsed());
        assert_eq!(
            k::ce_exact_app_window_count(&rows).unwrap() as usize,
            app.window_count()
        );
    }
    for n in [1000u32, 2000, 4000, 8000] {
        let mut b = vec![0; 76];
        b[..4].copy_from_slice(b"EXNV");
        b[36] = 1;
        b[44] = 1;
        b[72..].copy_from_slice(&n.to_le_bytes());
        for j in (0..n).rev() {
            text(&mut b, &format!("k{j:05}"));
            text(&mut b, "v");
        }
        let mut words = vec![0; b.len() / 4];
        let start = Instant::now();
        let nav = NavSnapshot::decode(&b).unwrap();
        let rust = start.elapsed();
        let start = Instant::now();
        let len = k::ce_nav_snapshot_decode(&b, &mut words).unwrap();
        println!("decode {n} Rust {rust:?} K {:?}", start.elapsed());
        assert_eq!(len >> 32, 0);
        let mut out = vec![0; b.len()];
        assert_eq!(
            k::ce_nav_snapshot_encode(&words[..len as usize], &b, &mut out).unwrap(),
            b.len() as u64
        );
        assert_eq!(out, nav.encode().unwrap());
    }
}
