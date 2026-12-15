#[path = "../src/convert.rs"]
mod convert;
use exact_gpu_device::*;
use std::{hint::black_box, time::Instant};
mod k {
    include!(env!("GV_ABI"));
}

// Same materialized descriptors on both paths. Include the K call boundary.
#[inline(never)]
fn rust(d: &TextureDesc, present: bool) -> u32 {
    convert::texture_usage(d, present).as_raw()
}
#[inline(never)]
fn laser(d: &TextureDesc, present: bool) -> u32 {
    let samples = match d.samples {
        SampleCount::One => 1,
        SampleCount::Two => 2,
        SampleCount::Four => 4,
    };
    k::gv_texture_usage(d.format.clone() as u32, samples, d.usage.0, present as u32).unwrap()
}

fn main() {
    let f = if std::env::args().nth(1).unwrap() == "K" {
        laser
    } else {
        rust
    };
    let mut rows = Vec::new();
    for format in [
        Format::Rgba8Unorm,
        Format::Depth32Float,
        Format::Bgra8Unorm,
        Format::R32Uint,
    ] {
        for samples in [SampleCount::One, SampleCount::Two, SampleCount::Four] {
            for usage in 0..64 {
                for present in [false, true] {
                    let d = TextureDesc {
                        format: format.clone(),
                        samples: samples.clone(),
                        usage: TextureUsage(usage),
                        size: Size {
                            width: 3,
                            height: 2,
                        },
                        layers: 0,
                    };
                    rows.push((d, present));
                }
            }
        }
    }
    let mut sum = 0u64;
    let start = Instant::now();
    for _ in 0..4096 {
        for (d, present) in black_box(&rows) {
            sum += black_box(f(d, *present)) as u64;
        }
    }
    println!(
        "{} {} {}",
        rows.len() * 4096,
        sum,
        start.elapsed().as_nanos()
    );
}
