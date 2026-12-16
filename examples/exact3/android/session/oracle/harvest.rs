use exact_android_session::runtime_vector::{HwuiVectorScene, HwuiHitTarget};
use exact_vector::record::{Record, Align, Node, Geometry, Shape, Paint, Cap, Join, Seg, try_encode};

fn scrub(scene: &HwuiVectorScene, x: f32) {
    let xs = scene.hit_targets.iter().map(|t| t.x.to_bits().to_string()).collect::<Vec<_>>();
    let i = scene.scrub_target(x).map_or(u32::MAX, |got| {
        scene.hit_targets.iter().position(|t| std::ptr::eq(t,got)).unwrap() as u32
    });
    println!("scrub\t{}\t{}\t{i}", xs.join(","), x.to_bits());
}

fn main() {
    let scene = include!("chart.inc");
    for x in [155.,300.,f32::NAN,8.,160.,312.,84.,236.,-1.,400.,f32::INFINITY,f32::NEG_INFINITY] {
        scrub(&scene,x);
    }
    let mut scene = scene;
    let mut seed=0x51ab_u32;
    for n in [0,1,2,4,5,17] {
        scene.hit_targets=(0..n).map(|i| HwuiHitTarget {
            x:(i/2) as f32 - 3., y:0., series_idx:0,point_idx:i,label:String::new()
        }).collect();
        for _ in 0..8 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            scrub(&scene,(seed%37) as f32 * 0.25 - 4.);
        }
    }
}
