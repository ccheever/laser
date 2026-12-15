// Observe the pinned slice fixtures, formula and negative control.
mod slices;
use exact_game_core::math::{sqrt, Vec3};
use slices::*;
use std::cell::RefCell;
thread_local! {
    static LIGHTS: RefCell<Vec<[u32;32]>>=const { RefCell::new(Vec::new()) };
}
include!("original_slack.rs");
fn record(eye: Vec3, p: Vec3, range: f32, e: f32) {
    let mut row = [0; 32];
    row[..8].copy_from_slice(&[eye.x, eye.y, eye.z, p.x, p.y, p.z, range, e].map(f32::to_bits));
    LIGHTS.with_borrow_mut(|rows| rows.push(row));
}
fn sample(lost: f32, at: f64, r: f32) {
    LIGHTS.with_borrow_mut(|rows| {
        let row = rows.last_mut().unwrap();
        row[9 + row[8] as usize] = lost.to_bits();
        row[8] += 1;
        if (lost as f64) > bound(1. - at / r as f64, r as f64, true) {
            row[30] = 1;
            row[31] = (bound(1. - at / r as f64, r as f64, true) as f32).to_bits();
        }
    });
}
fn main() {
    fixtures(shader).unwrap();
    envelope(shader).unwrap();
    assert!(holds(
        shader,
        Vec3::new(1000., 0., 0.),
        Vec3::new(1000., 0., -1.),
        0.001,
        0.
    )
    .is_err());
    assert!(fixtures(short).unwrap_err().contains("lost"));
    LIGHTS.with_borrow(|rows| {
        assert_eq!(rows.len(), 185);
        assert!(rows[..183].iter().all(|row| row[8] == 21 && row[30] == 0));
        assert_eq!(rows[183][8], 0);
        assert_eq!(rows[184][8], 1);
        assert_eq!(rows[184][30], 1);
        std::fs::write(
            "slack.bin",
            rows.iter()
                .flatten()
                .flat_map(|n| n.to_le_bytes())
                .collect::<Vec<_>>(),
        )
        .unwrap();
    });
}
