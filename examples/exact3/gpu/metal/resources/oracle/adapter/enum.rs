pub(super) fn samples(s: SampleCount) -> usize {
    gm_resources::gm_resources_enum(5, s as u32).unwrap() as usize
}
pub(super) fn pixel_format(v: Format) -> MTLPixelFormat {
    MTLPixelFormat(gm_resources::gm_resources_enum(0, v as u32).unwrap() as usize)
}
pub(super) fn compare(v: Compare) -> MTLCompareFunction {
    MTLCompareFunction(gm_resources::gm_resources_enum(1, v as u32).unwrap() as usize)
}
pub(super) fn factor(v: BlendFactor) -> MTLBlendFactor {
    MTLBlendFactor(gm_resources::gm_resources_enum(2, v as u32).unwrap() as usize)
}
pub(super) fn blend_op(v: BlendOp) -> MTLBlendOperation {
    MTLBlendOperation(gm_resources::gm_resources_enum(3, v as u32).unwrap() as usize)
}
pub(super) fn primitive(v: Topology) -> MTLPrimitiveType {
    MTLPrimitiveType(gm_resources::gm_resources_enum(4, v as u32).unwrap() as usize)
}
