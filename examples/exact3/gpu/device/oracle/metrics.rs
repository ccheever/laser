use exact_gpu_device::Format::*;
include!(concat!(env!("S"), "/abi/device.rs"));

fn main() {
    let mut x = 0x37a145u32;
    for f in [
        Rgba8Unorm,
        Rgba8UnormSrgb,
        Bgra8Unorm,
        Bgra8UnormSrgb,
        Depth32Float,
        R8Unorm,
        Rgba16Float,
        Rg16Float,
        R32Uint,
        R32Float,
        Astc4x4Unorm,
        Astc4x4UnormSrgb,
        Astc8x8Unorm,
        Astc8x8UnormSrgb,
        Bc7RgbaUnorm,
        Bc7RgbaUnormSrgb,
    ] {
        let i = f as u32;
        let b = ffi::gd_block(i).unwrap();
        assert_eq!((b, b), f.block_size());
        assert_eq!(ffi::gd_pixel(i).unwrap(), f.bytes_per_pixel());
        assert_eq!(ffi::gd_compressed(i).unwrap(), f.is_compressed());
        assert_eq!(ffi::gd_bytes(i).unwrap(), f.bytes_per_block());
        assert_eq!(
            ffi::gd_cap(i).unwrap(),
            f.required_capability().map_or(u32::MAX, |v| v as u32)
        );
        for n in [0, 1, b, b + 1, u32::MAX]
            .into_iter()
            .chain((0..1000).map(|_| {
                x = x.wrapping_mul(1664525).wrapping_add(1013904223);
                x
            }))
        {
            assert_eq!(ffi::gd_row(i, n).unwrap(), f.row_bytes(n));
            assert_eq!(ffi::gd_rows(i, n).unwrap(), f.block_rows(n));
        }
    }
    println!("16 formats, 16080 extents");
}
