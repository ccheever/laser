use wgpu::Features as F;
const FLAGS: [(u32, F); 7] = [
    (1, F::INDIRECT_FIRST_INSTANCE),
    (4, F::MULTI_DRAW_INDIRECT_COUNT),
    (16, F::SHADER_F16),
    (32, F::TEXTURE_COMPRESSION_ASTC),
    (64, F::TEXTURE_COMPRESSION_BC),
    (128, F::TEXTURE_COMPRESSION_ETC2),
    (256, F::TIMESTAMP_QUERY),
];
pub fn pack(features: F) -> u32 {
    FLAGS
        .iter()
        .filter(|(_, f)| features.contains(*f))
        .fold(0, |a, (b, _)| a | b)
}
pub fn unpack(mask: u32) -> F {
    FLAGS
        .iter()
        .filter(|(b, _)| mask & b != 0)
        .fold(F::empty(), |a, (_, f)| a | *f)
}
pub const ERRORS: [&str; 10] = [
    "unavailable capability MultiDrawIndirect; fix: omit this capability until the executor implements it",
    "unavailable capability FramebufferFetch; fix: omit this capability until the executor implements it",
    "unknown capability; fix: request listed capabilities",
    "unavailable capability IndirectFirstInstance; fix: request only adapter-supported capabilities",
    "unavailable capability MultiDrawIndirectCount; fix: request only adapter-supported capabilities",
    "unavailable capability ShaderF16; fix: request only adapter-supported capabilities",
    "unavailable capability TextureCompressionAstc; fix: request only adapter-supported capabilities",
    "unavailable capability TextureCompressionBc; fix: request only adapter-supported capabilities",
    "unavailable capability TextureCompressionEtc2; fix: request only adapter-supported capabilities",
    "unavailable capability TimestampQueries; fix: request only adapter-supported capabilities",
];
