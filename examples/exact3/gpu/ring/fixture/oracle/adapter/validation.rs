// Standalone harness for Metal's hardware-independent validation tests.
// Their tables start empty. No native object is constructed.
#![allow(dead_code, unused_imports)]
use exact_gpu_device::*;
use exact_gpu_manifest::*;
use std::collections::BTreeMap;
type Map = std::collections::HashMap<(u32, u32), Object>;
struct Reflected {
    minimums: validate::BindingSizes,
}
enum Object {
    Shader(ShaderKey),
    Pipeline(Reflected),
    ComputePipeline(Reflected),
}
mod validate;
