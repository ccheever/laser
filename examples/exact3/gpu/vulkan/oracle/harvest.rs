// An extra Cargo integration target uses the existing in-memory presentation driver.
// Compile the original crate-private modules at their original visibility.
#[path = "../src/convert.rs"]
mod convert;
use std::io::Write;
fn formats() -> [Format; 16] {
    use Format::*;
    [
        Rgba8Unorm, Rgba8UnormSrgb, Bgra8Unorm, Bgra8UnormSrgb,
        Depth32Float, R8Unorm, Rgba16Float, Rg16Float, R32Uint, R32Float,
        Astc4x4Unorm, Astc4x4UnormSrgb, Astc8x8Unorm, Astc8x8UnormSrgb,
        Bc7RgbaUnorm, Bc7RgbaUnormSrgb,
    ]
}

fn desc(format: Format, samples: SampleCount, usage: u32) -> TextureDesc {
    TextureDesc {
        format, samples, usage: TextureUsage(usage),
        size: Size { width: 3, height: 2 }, layers: 0,
    }
}

#[test]
fn gv_harvest() {
    let mut out = std::io::BufWriter::new(
        std::fs::File::create(std::env::var_os("GV_VECTORS").unwrap()).unwrap(),
    );
    use SampleCount::*;
    for (fmt, format) in formats().into_iter().enumerate() {
        for (n, samples) in [(1, One), (2, Two), (4, Four)] {
            for present in [false, true] {
                write!(out, "texture {fmt} {n} {}", present as u8).unwrap();
                for usage in 0..64 {
                    let d = desc(format.clone(), samples.clone(), usage);
                    write!(out, " {}", convert::texture_usage(&d, present).as_raw()).unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
    out.flush().unwrap();
}
