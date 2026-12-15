use super::convert as cv;
use exact_gpu_device as d;
pub fn collect() {
    let offered = [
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
    for x in [
        d::Format::Rgba8Unorm,
        d::Format::Rgba8UnormSrgb,
        d::Format::Bgra8Unorm,
        d::Format::Bgra8UnormSrgb,
        d::Format::Depth32Float,
        d::Format::R8Unorm,
        d::Format::Rgba16Float,
        d::Format::Rg16Float,
        d::Format::R32Uint,
        d::Format::R32Float,
        d::Format::Astc4x4Unorm,
        d::Format::Astc4x4UnormSrgb,
        d::Format::Astc8x8Unorm,
        d::Format::Astc8x8UnormSrgb,
        d::Format::Bc7RgbaUnorm,
        d::Format::Bc7RgbaUnormSrgb,
    ] {
        let got = cv::format(x.clone());
        println!(
            "VECTOR wg_format(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
    let offered = [
        wgpu::CompareFunction::Always,
        wgpu::CompareFunction::Equal,
        wgpu::CompareFunction::Greater,
        wgpu::CompareFunction::GreaterEqual,
        wgpu::CompareFunction::Less,
        wgpu::CompareFunction::LessEqual,
        wgpu::CompareFunction::Never,
        wgpu::CompareFunction::NotEqual,
    ];
    for x in [
        d::Compare::Never,
        d::Compare::Less,
        d::Compare::Equal,
        d::Compare::LessEqual,
        d::Compare::Greater,
        d::Compare::NotEqual,
        d::Compare::GreaterEqual,
        d::Compare::Always,
    ] {
        let got = cv::compare(x.clone());
        println!(
            "VECTOR wg_compare(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
    let offered = [
        wgpu::PrimitiveTopology::LineList,
        wgpu::PrimitiveTopology::LineStrip,
        wgpu::PrimitiveTopology::PointList,
        wgpu::PrimitiveTopology::TriangleList,
        wgpu::PrimitiveTopology::TriangleStrip,
    ];
    for x in [
        d::Topology::PointList,
        d::Topology::LineList,
        d::Topology::LineStrip,
        d::Topology::TriangleList,
        d::Topology::TriangleStrip,
    ] {
        let got = cv::topology(x.clone());
        println!(
            "VECTOR wg_topology(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
    let offered = [
        wgpu::VertexFormat::Float32,
        wgpu::VertexFormat::Float32x2,
        wgpu::VertexFormat::Float32x3,
        wgpu::VertexFormat::Float32x4,
        wgpu::VertexFormat::Uint32,
        wgpu::VertexFormat::Unorm8x4,
    ];
    for x in [
        d::VertexFormat::Float32,
        d::VertexFormat::Float32x2,
        d::VertexFormat::Float32x3,
        d::VertexFormat::Float32x4,
        d::VertexFormat::Uint32,
        d::VertexFormat::Unorm8x4,
    ] {
        let got = cv::vertex(x.clone());
        println!(
            "VECTOR wg_vertex(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
    let offered = [wgpu::VertexStepMode::Instance, wgpu::VertexStepMode::Vertex];
    for x in [d::VertexStep::Vertex, d::VertexStep::Instance] {
        let got = cv::step(x.clone());
        println!(
            "VECTOR wg_step(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
    let offered = [wgpu::FrontFace::Ccw, wgpu::FrontFace::Cw];
    for x in [d::FrontFace::Ccw, d::FrontFace::Cw] {
        let got = cv::front(x.clone());
        println!(
            "VECTOR wg_front(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
    let offered = [wgpu::IndexFormat::Uint16, wgpu::IndexFormat::Uint32];
    for x in [d::IndexFormat::Uint16, d::IndexFormat::Uint32] {
        let got = cv::index(x.clone());
        println!(
            "VECTOR wg_index(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
    let offered = [wgpu::FilterMode::Linear, wgpu::FilterMode::Nearest];
    for x in [d::Filter::Nearest, d::Filter::Linear] {
        let got = cv::filter(x.clone());
        println!(
            "VECTOR wg_filter(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
    let offered = [
        wgpu::MipmapFilterMode::Linear,
        wgpu::MipmapFilterMode::Nearest,
    ];
    for x in [d::Filter::Nearest, d::Filter::Linear] {
        let got = cv::mipmap(x.clone());
        println!(
            "VECTOR wg_mipmap(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
    let offered = [
        wgpu::AddressMode::ClampToEdge,
        wgpu::AddressMode::MirrorRepeat,
        wgpu::AddressMode::Repeat,
    ];
    for x in [
        d::AddressMode::ClampToEdge,
        d::AddressMode::Repeat,
        d::AddressMode::MirrorRepeat,
    ] {
        let got = cv::address(x.clone());
        println!(
            "VECTOR wg_address(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
    let offered = [wgpu::StoreOp::Discard, wgpu::StoreOp::Store];
    for x in [d::Store::Store, d::Store::Discard] {
        let got = cv::store(x.clone());
        println!(
            "VECTOR wg_store(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
    let offered = [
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
    for x in [
        d::BlendFactor::Zero,
        d::BlendFactor::One,
        d::BlendFactor::Src,
        d::BlendFactor::OneMinusSrc,
        d::BlendFactor::SrcAlpha,
        d::BlendFactor::OneMinusSrcAlpha,
        d::BlendFactor::Dst,
        d::BlendFactor::OneMinusDst,
        d::BlendFactor::DstAlpha,
        d::BlendFactor::OneMinusDstAlpha,
        d::BlendFactor::Constant,
        d::BlendFactor::OneMinusConstant,
    ] {
        let got = cv::factor(x.clone());
        println!(
            "VECTOR wg_factor(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
    let offered = [
        wgpu::BlendOperation::Add,
        wgpu::BlendOperation::Max,
        wgpu::BlendOperation::Min,
        wgpu::BlendOperation::ReverseSubtract,
        wgpu::BlendOperation::Subtract,
    ];
    for x in [
        d::BlendOp::Add,
        d::BlendOp::Subtract,
        d::BlendOp::ReverseSubtract,
        d::BlendOp::Min,
        d::BlendOp::Max,
    ] {
        let got = cv::blend_op(x.clone());
        println!(
            "VECTOR wg_blend_op(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
    let offered = [
        wgpu::StencilOperation::DecrementClamp,
        wgpu::StencilOperation::DecrementWrap,
        wgpu::StencilOperation::IncrementClamp,
        wgpu::StencilOperation::IncrementWrap,
        wgpu::StencilOperation::Invert,
        wgpu::StencilOperation::Keep,
        wgpu::StencilOperation::Replace,
        wgpu::StencilOperation::Zero,
    ];
    for x in [
        d::StencilOp::Keep,
        d::StencilOp::Zero,
        d::StencilOp::Replace,
        d::StencilOp::Invert,
        d::StencilOp::IncrementClamp,
        d::StencilOp::DecrementClamp,
        d::StencilOp::IncrementWrap,
        d::StencilOp::DecrementWrap,
    ] {
        let got = cv::stencil_op(x.clone());
        println!(
            "VECTOR wg_stencil_op(tag: {})=={}",
            x as u32,
            offered.iter().position(|t| *t == got).unwrap()
        );
    }
}

pub fn descriptors() {
    use d::BindingKind::*;
    use wgpu::{
        BindingType as B, BufferBindingType as U, TextureFormat as F, TextureSampleType as S,
        TextureViewDimension as V,
    };
    for (v, visibility) in [
        d::Stages::Vertex,
        d::Stages::Fragment,
        d::Stages::VertexFragment,
        d::Stages::Compute,
    ]
    .into_iter()
    .enumerate()
    {
        for (i, kind) in [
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
            TextureUint,
        ]
        .into_iter()
        .enumerate()
        {
            let slot = if v == 0 { 0 } else { u32::MAX };
            let got = cv::binding(&d::BindingLayout {
                binding: slot,
                visibility: visibility.clone(),
                kind,
            });
            assert_eq!(got.count, None);
            let id = match got.ty {
                B::Buffer {
                    ty,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                } => match ty {
                    U::Uniform => 0,
                    U::Storage { read_only: true } => 1,
                    U::Storage { read_only: false } => 2,
                },
                B::Texture {
                    sample_type,
                    view_dimension,
                    multisampled: false,
                } => match (sample_type, view_dimension) {
                    (S::Float { filterable: true }, V::D2) => 3,
                    (S::Depth, V::D2) => 4,
                    (S::Float { filterable: true }, V::D2Array) => 5,
                    (S::Float { filterable: false }, V::D2) => 6,
                    (S::Uint, V::D2) => 7,
                    _ => panic!(),
                },
                B::Sampler(wgpu::SamplerBindingType::Filtering) => 8,
                B::Sampler(wgpu::SamplerBindingType::Comparison) => 9,
                B::StorageTexture {
                    access: wgpu::StorageTextureAccess::WriteOnly,
                    format,
                    view_dimension: V::D2,
                } => match format {
                    F::Rgba16Float => 10,
                    F::R32Float => 11,
                    F::Rgba8Unorm => 12,
                    _ => panic!(),
                },
                _ => panic!(),
            };
            let packed =
                ((got.binding as u64) << 32) | ((got.visibility.bits().0[0] as u64) << 8) | id;
            println!("VECTOR wg_binding(slot: {slot}, visibility: {v}, kind: {i})=={packed}");
        }
    }
    let s = cv::stencil(&d::StencilFace {
        compare: d::Compare::Less,
        fail: d::StencilOp::Replace,
        depth_fail: d::StencilOp::Zero,
        pass: d::StencilOp::IncrementClamp,
    });
    let b = cv::blend(&d::BlendComponent {
        src: d::BlendFactor::Src,
        dst: d::BlendFactor::OneMinusDstAlpha,
        operation: d::BlendOp::Subtract,
    });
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
    fn at<T: PartialEq>(a: &[T], x: T) -> u32 {
        a.iter().position(|y| *y == x).unwrap() as u32
    }
    let packed = at(&COMPARE, s.compare)
        | (at(&STENCIL_OP, s.fail_op) << 8)
        | (at(&STENCIL_OP, s.depth_fail_op) << 16)
        | (at(&STENCIL_OP, s.pass_op) << 24);
    println!("VECTOR wg_stencil(cmp: 1, fail_op: 2, depth_fail: 1, pass_op: 4)=={packed}");
    let packed = at(&FACTOR, b.src_factor)
        | (at(&FACTOR, b.dst_factor) << 8)
        | (at(&BLEND_OP, b.operation) << 16);
    println!("VECTOR wg_blend(src: 2, dst: 9, op: 1)=={packed}");
}
