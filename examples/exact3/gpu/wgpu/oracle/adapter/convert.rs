use crate::k;
use exact_gpu_device as d;

const FORMAT: [wgpu::TextureFormat; 16] = [
    wgpu::TextureFormat::Astc {
        block: wgpu::AstcBlock::B4x4,
        channel: wgpu::AstcChannel::Unorm,
    },
    wgpu::TextureFormat::Astc {
        block: wgpu::AstcBlock::B4x4,
        channel: wgpu::AstcChannel::UnormSrgb,
    },
    wgpu::TextureFormat::Astc {
        block: wgpu::AstcBlock::B8x8,
        channel: wgpu::AstcChannel::Unorm,
    },
    wgpu::TextureFormat::Astc {
        block: wgpu::AstcBlock::B8x8,
        channel: wgpu::AstcChannel::UnormSrgb,
    },
    wgpu::TextureFormat::Bc7RgbaUnorm,
    wgpu::TextureFormat::Bc7RgbaUnormSrgb,
    wgpu::TextureFormat::Bgra8Unorm,
    wgpu::TextureFormat::Bgra8UnormSrgb,
    wgpu::TextureFormat::Depth32Float,
    wgpu::TextureFormat::R32Float,
    wgpu::TextureFormat::R32Uint,
    wgpu::TextureFormat::R8Unorm,
    wgpu::TextureFormat::Rg16Float,
    wgpu::TextureFormat::Rgba16Float,
    wgpu::TextureFormat::Rgba8Unorm,
    wgpu::TextureFormat::Rgba8UnormSrgb,
];
pub(crate) fn format(v: d::Format) -> wgpu::TextureFormat {
    FORMAT[k::wg_format(v as u32).unwrap() as usize]
}
const COMPARE: [wgpu::CompareFunction; 8] = [
    wgpu::CompareFunction::Always,
    wgpu::CompareFunction::Equal,
    wgpu::CompareFunction::Greater,
    wgpu::CompareFunction::GreaterEqual,
    wgpu::CompareFunction::Less,
    wgpu::CompareFunction::LessEqual,
    wgpu::CompareFunction::Never,
    wgpu::CompareFunction::NotEqual,
];
pub(crate) fn compare(v: d::Compare) -> wgpu::CompareFunction {
    COMPARE[k::wg_compare(v as u32).unwrap() as usize]
}
const TOPOLOGY: [wgpu::PrimitiveTopology; 5] = [
    wgpu::PrimitiveTopology::LineList,
    wgpu::PrimitiveTopology::LineStrip,
    wgpu::PrimitiveTopology::PointList,
    wgpu::PrimitiveTopology::TriangleList,
    wgpu::PrimitiveTopology::TriangleStrip,
];
pub(crate) fn topology(v: d::Topology) -> wgpu::PrimitiveTopology {
    TOPOLOGY[k::wg_topology(v as u32).unwrap() as usize]
}
const VERTEX: [wgpu::VertexFormat; 6] = [
    wgpu::VertexFormat::Float32,
    wgpu::VertexFormat::Float32x2,
    wgpu::VertexFormat::Float32x3,
    wgpu::VertexFormat::Float32x4,
    wgpu::VertexFormat::Uint32,
    wgpu::VertexFormat::Unorm8x4,
];
pub(crate) fn vertex(v: d::VertexFormat) -> wgpu::VertexFormat {
    VERTEX[k::wg_vertex(v as u32).unwrap() as usize]
}
const STEP: [wgpu::VertexStepMode; 2] =
    [wgpu::VertexStepMode::Instance, wgpu::VertexStepMode::Vertex];
pub(crate) fn step(v: d::VertexStep) -> wgpu::VertexStepMode {
    STEP[k::wg_step(v as u32).unwrap() as usize]
}
const FRONT: [wgpu::FrontFace; 2] = [wgpu::FrontFace::Ccw, wgpu::FrontFace::Cw];
pub(crate) fn front(v: d::FrontFace) -> wgpu::FrontFace {
    FRONT[k::wg_front(v as u32).unwrap() as usize]
}
const INDEX: [wgpu::IndexFormat; 2] = [wgpu::IndexFormat::Uint16, wgpu::IndexFormat::Uint32];
pub(crate) fn index(v: d::IndexFormat) -> wgpu::IndexFormat {
    INDEX[k::wg_index(v as u32).unwrap() as usize]
}
const FILTER: [wgpu::FilterMode; 2] = [wgpu::FilterMode::Linear, wgpu::FilterMode::Nearest];
pub(crate) fn filter(v: d::Filter) -> wgpu::FilterMode {
    FILTER[k::wg_filter(v as u32).unwrap() as usize]
}
const MIPMAP: [wgpu::MipmapFilterMode; 2] = [
    wgpu::MipmapFilterMode::Linear,
    wgpu::MipmapFilterMode::Nearest,
];
pub(crate) fn mipmap(v: d::Filter) -> wgpu::MipmapFilterMode {
    MIPMAP[k::wg_mipmap(v as u32).unwrap() as usize]
}
const ADDRESS: [wgpu::AddressMode; 3] = [
    wgpu::AddressMode::ClampToEdge,
    wgpu::AddressMode::MirrorRepeat,
    wgpu::AddressMode::Repeat,
];
pub(crate) fn address(v: d::AddressMode) -> wgpu::AddressMode {
    ADDRESS[k::wg_address(v as u32).unwrap() as usize]
}
const STORE: [wgpu::StoreOp; 2] = [wgpu::StoreOp::Discard, wgpu::StoreOp::Store];
pub(crate) fn store(v: d::Store) -> wgpu::StoreOp {
    STORE[k::wg_store(v as u32).unwrap() as usize]
}
const FACTOR: [wgpu::BlendFactor; 12] = [
    wgpu::BlendFactor::Constant,
    wgpu::BlendFactor::Dst,
    wgpu::BlendFactor::DstAlpha,
    wgpu::BlendFactor::One,
    wgpu::BlendFactor::OneMinusConstant,
    wgpu::BlendFactor::OneMinusDst,
    wgpu::BlendFactor::OneMinusDstAlpha,
    wgpu::BlendFactor::OneMinusSrc,
    wgpu::BlendFactor::OneMinusSrcAlpha,
    wgpu::BlendFactor::Src,
    wgpu::BlendFactor::SrcAlpha,
    wgpu::BlendFactor::Zero,
];
const BLEND_OP: [wgpu::BlendOperation; 5] = [
    wgpu::BlendOperation::Add,
    wgpu::BlendOperation::Max,
    wgpu::BlendOperation::Min,
    wgpu::BlendOperation::ReverseSubtract,
    wgpu::BlendOperation::Subtract,
];
const STENCIL_OP: [wgpu::StencilOperation; 8] = [
    wgpu::StencilOperation::DecrementClamp,
    wgpu::StencilOperation::DecrementWrap,
    wgpu::StencilOperation::IncrementClamp,
    wgpu::StencilOperation::IncrementWrap,
    wgpu::StencilOperation::Invert,
    wgpu::StencilOperation::Keep,
    wgpu::StencilOperation::Replace,
    wgpu::StencilOperation::Zero,
];
pub(crate) fn stencil(v: &d::StencilFace) -> wgpu::StencilFaceState {
    let x = k::wg_stencil(
        v.compare.clone() as _,
        v.fail.clone() as _,
        v.depth_fail.clone() as _,
        v.pass.clone() as _,
    )
    .unwrap();
    wgpu::StencilFaceState {
        compare: COMPARE[(x & 255) as usize],
        fail_op: STENCIL_OP[((x >> 8) & 255) as usize],
        depth_fail_op: STENCIL_OP[((x >> 16) & 255) as usize],
        pass_op: STENCIL_OP[(x >> 24) as usize],
    }
}
pub(crate) fn blend(v: &d::BlendComponent) -> wgpu::BlendComponent {
    let x = k::wg_blend(
        v.src.clone() as _,
        v.dst.clone() as _,
        v.operation.clone() as _,
    )
    .unwrap();
    wgpu::BlendComponent {
        src_factor: FACTOR[(x & 255) as usize],
        dst_factor: FACTOR[((x >> 8) & 255) as usize],
        operation: BLEND_OP[(x >> 16) as usize],
    }
}
pub(crate) fn buffer_usage(u: d::BufferUsage) -> wgpu::BufferUsages {
    let mut bits = wgpu::BufferUsages::empty().bits();
    bits.0[0] = k::wg_buffer_usage(u.0).unwrap();
    wgpu::BufferUsages::from_bits_retain(bits)
}
pub(crate) fn texture_usage(u: d::TextureUsage) -> wgpu::TextureUsages {
    wgpu::TextureUsages::from_bits_retain(k::wg_texture_usage(u.0).unwrap())
}
pub(crate) fn samples(s: d::SampleCount) -> u32 {
    k::wg_samples(s as _, cfg!(target_arch = "wasm32")).unwrap()
}
pub(crate) fn binding(b: &d::BindingLayout) -> wgpu::BindGroupLayoutEntry {
    use wgpu::{
        BindingType as B, BufferBindingType as U, TextureFormat as F, TextureSampleType as S,
        TextureViewDimension as V,
    };
    let buf = |ty| B::Buffer {
        ty,
        has_dynamic_offset: false,
        min_binding_size: None,
    };
    let tex = |sample_type, view_dimension| B::Texture {
        sample_type,
        view_dimension,
        multisampled: false,
    };
    let storage = |format| B::StorageTexture {
        access: wgpu::StorageTextureAccess::WriteOnly,
        format,
        view_dimension: V::D2,
    };
    let types = [
        buf(U::Uniform),
        buf(U::Storage { read_only: true }),
        buf(U::Storage { read_only: false }),
        tex(S::Float { filterable: true }, V::D2),
        tex(S::Depth, V::D2),
        tex(S::Float { filterable: true }, V::D2Array),
        tex(S::Float { filterable: false }, V::D2),
        tex(S::Uint, V::D2),
        B::Sampler(wgpu::SamplerBindingType::Filtering),
        B::Sampler(wgpu::SamplerBindingType::Comparison),
        storage(F::Rgba16Float),
        storage(F::R32Float),
        storage(F::Rgba8Unorm),
    ];
    let x = k::wg_binding(b.binding, b.visibility.clone() as _, b.kind.clone() as _).unwrap();
    wgpu::BindGroupLayoutEntry {
        binding: (x >> 32) as _,
        visibility: {
            let mut flags = wgpu::ShaderStages::empty().bits();
            flags.0[0] = ((x >> 8) & 255) as u32;
            wgpu::ShaderStages::from_bits_retain(flags)
        },
        ty: types[(x & 255) as usize],
        count: None,
    }
}
pub(crate) fn features(
    c: d::Capabilities,
    available: wgpu::Features,
) -> Result<wgpu::Features, String> {
    features_inner(
        c,
        available,
        #[cfg(test)]
        false,
    )
}
pub(crate) fn features_inner(
    c: d::Capabilities,
    available: wgpu::Features,
    #[cfg(test)] seed: bool,
) -> Result<wgpu::Features, String> {
    #[cfg(not(test))]
    let seed = false;
    let got = k::wg_features(c.0, pack(available), seed).unwrap();
    if got >> 32 != 0 {
        let code = (got >> 32) as u32;
        let mut bytes = vec![0; k::wg_feature_error(code, &mut []).unwrap() as usize];
        k::wg_feature_error(code, &mut bytes).unwrap();
        return Err(String::from_utf8(bytes).unwrap());
    }
    Ok(unpack(got as u32))
}
