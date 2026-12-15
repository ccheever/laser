use ash::vk;
use exact_gpu_device::*;

macro_rules! forward {
    ($name:ident, $wire:ident, $native:ident, $kind:literal) => {
        pub(super) fn $name(value: $wire) -> vk::$native {
            vk::$native::from_raw(gv_bridge::gv_convert($kind, value as u32).unwrap() as _)
        }
    };
}
forward!(format, Format, Format, 0);
forward!(vertex, VertexFormat, Format, 2);
forward!(step, VertexStep, VertexInputRate, 3);
forward!(topology, Topology, PrimitiveTopology, 4);
forward!(cull, Cull, CullModeFlags, 5);
forward!(front, FrontFace, FrontFace, 6);
forward!(index, IndexFormat, IndexType, 7);
forward!(compare, Compare, CompareOp, 8);
forward!(factor, BlendFactor, BlendFactor, 9);
forward!(operation, BlendOp, BlendOp, 10);
forward!(address, AddressMode, SamplerAddressMode, 11);
forward!(filter, Filter, Filter, 12);
forward!(mipmap, Filter, SamplerMipmapMode, 13);
forward!(stages, Stages, ShaderStageFlags, 14);
forward!(binding, BindingKind, DescriptorType, 15);
forward!(store, Store, AttachmentStoreOp, 16);

// Sample count is the sole family whose wire tag differs from its Rust ordinal.
fn wire(value: SampleCount) -> u32 {
    match value {
        SampleCount::One => 1,
        SampleCount::Two => 2,
        SampleCount::Four => 4,
    }
}
pub(super) fn samples(value: SampleCount) -> vk::SampleCountFlags {
    vk::SampleCountFlags::from_raw(gv_bridge::gv_convert(1, wire(value)).unwrap())
}
pub(super) fn texture_usage(d: &TextureDesc, presentation: bool) -> vk::ImageUsageFlags {
    vk::ImageUsageFlags::from_raw(
        gv_bridge::gv_texture_usage(
            d.format as u32,
            wire(d.samples),
            d.usage.0,
            presentation.into(),
        )
        .unwrap(),
    )
}
pub(super) fn buffer_usage(d: &BufferDesc) -> vk::BufferUsageFlags {
    vk::BufferUsageFlags::from_raw(gv_bridge::gv_buffer_usage(d.usage.0).unwrap())
}
