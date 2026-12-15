// An extra Cargo integration target uses the existing in-memory presentation driver.
// Compile the original crate-private modules at their original visibility.
#[path = "../src/convert.rs"]
mod convert;
mod gv_profile;
mod gv_time;
#[path = "../src/profile.rs"]
mod profile;
use std::io::Write;
fn formats() -> [Format; 16] {
    use Format::*;
    [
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
    ]
}

fn desc(format: Format, samples: SampleCount, usage: u32) -> TextureDesc {
    TextureDesc {
        format,
        samples,
        usage: TextureUsage(usage),
        size: Size {
            width: 3,
            height: 2,
        },
        layers: 0,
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
    conversions(&mut out);
    gv_time::harvest(&mut out);
    slot_vectors(&mut out);
    gv_profile::harvest(&mut out);
    out.flush().unwrap();
}

fn conversions(out: &mut impl Write) {
    macro_rules! values {
        ($id:literal, $name:ident, $ty:ident, $($member:ident),+) => {{
            write!(out, "enum {}", $id).unwrap();
            for v in [$($ty::$member),+] {
                write!(out, " {}", convert::$name(v).as_raw()).unwrap();
            }
            writeln!(out).unwrap();
        }};
    }
    write!(out, "enum 0").unwrap();
    for f in formats() {
        write!(out, " {}", convert::format(f).as_raw()).unwrap();
    }
    writeln!(out).unwrap();
    values!(1, samples, SampleCount, One, Two, Four);
    values!(
        2,
        vertex,
        VertexFormat,
        Float32,
        Float32x2,
        Float32x3,
        Float32x4,
        Uint32,
        Unorm8x4
    );
    values!(3, step, VertexStep, Vertex, Instance);
    values!(
        4,
        topology,
        Topology,
        PointList,
        LineList,
        LineStrip,
        TriangleList,
        TriangleStrip
    );
    values!(5, cull, Cull, None, Front, Back);
    values!(6, front, FrontFace, Ccw, Cw);
    values!(7, index, IndexFormat, Uint16, Uint32);
    values!(
        8,
        compare,
        Compare,
        Never,
        Less,
        Equal,
        LessEqual,
        Greater,
        NotEqual,
        GreaterEqual,
        Always
    );
    values!(
        9,
        factor,
        BlendFactor,
        Zero,
        One,
        Src,
        OneMinusSrc,
        SrcAlpha,
        OneMinusSrcAlpha,
        Dst,
        OneMinusDst,
        DstAlpha,
        OneMinusDstAlpha,
        Constant,
        OneMinusConstant
    );
    values!(
        10,
        operation,
        BlendOp,
        Add,
        Subtract,
        ReverseSubtract,
        Min,
        Max
    );
    values!(11, address, AddressMode, ClampToEdge, Repeat, MirrorRepeat);
    values!(12, filter, Filter, Nearest, Linear);
    values!(13, mipmap, Filter, Nearest, Linear);
    values!(
        14,
        stages,
        Stages,
        Vertex,
        Fragment,
        VertexFragment,
        Compute
    );
    values!(
        15,
        binding,
        BindingKind,
        Uniform,
        StorageRead,
        Texture,
        Sampler,
        DepthTexture,
        ComparisonSampler,
        TextureArray,
        StorageReadWrite,
        StorageTextureWriteRgba16Float,
        StorageTextureWriteR32Float,
        StorageTextureWriteRgba8Unorm,
        TextureUnfilterable,
        TextureUint
    );
    values!(16, store, Store, Store, Discard);
    write!(out, "buffer").unwrap();
    for usage in 0..128 {
        let d = BufferDesc {
            size: 7,
            usage: BufferUsage(usage),
        };
        write!(out, " {}", convert::buffer_usage(&d).as_raw()).unwrap();
    }
    writeln!(out).unwrap();
}

#[path = "../src/slots.rs"]
mod slots;
fn slot_vectors(out: &mut impl Write) {
    let mut rows = slots::Slots::<[u64; 4]>::default();
    let mut x = 0x452821e638d01377u64;
    let keys = [7, 0, 6, 1, 2, 3, 4, 5, u32::MAX, 8, 9, 18, 11, 1 << 31, 10];
    let mut step = |key, value: Option<[u64; 4]>| {
        let change = value.map(|v| rows.set(key, v) as u32).unwrap_or(2);
        let got = rows.get(key);
        write!(out, "slot {key} {change} {}", got.is_some() as u8).unwrap();
        for word in value
            .unwrap_or_default()
            .into_iter()
            .chain(got.unwrap_or_default())
        {
            write!(out, " {word}").unwrap();
        }
        writeln!(out).unwrap();
    };
    for &key in &keys {
        step(key, None);
        let mut v = [0; 4];
        step(key, Some(v));
        step(key, Some(v));
        for i in 0..4 {
            v[i] = u64::MAX - i as u64;
            step(key, Some(v));
        }
    }
    for _ in 0..64 {
        x = x.wrapping_mul(2862933555777941757).wrapping_add(3037000493);
        step((x % 32) as u32, Some([x, x >> 1, x << 2, !x]));
    }
    for k in (0..34).chain(keys) {
        step(k, None);
    }
}
