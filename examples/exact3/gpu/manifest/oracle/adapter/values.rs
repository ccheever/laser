// A typed value occupies one arena slot. Struct slots point at their
// children, in declaration order. Variable arrays pair a length and offset.
// The adapter has no cursor over file bytes.
use super::*;
use crate::dxil::BakedDxilShader;
use crate::vulkan::{BakedVulkanShader, ScalarKind, StageInterface, Varying};
use exact_gpu_device::*;

pub(crate) trait Value: Sized {
    const ID: u32;
    // Count only host slots and borrowed bytes, independently of wire sizes.
    fn extra(&self) -> u128 {
        0
    }
    fn list_bytes(v: &[Self]) -> u128 {
        8 * v.len() as u128 + v.iter().map(Self::extra).sum::<u128>()
    }
    fn put_value(&self, a: &mut Vec<u8>) -> u64;
    fn get_value(a: &[u8], x: u64) -> Self;
    fn list(values: &[Self], a: &mut Vec<u8>) -> u64 {
        let base = reserve(a, values.len());
        for (i, v) in values.iter().enumerate() {
            let x = v.put_value(a);
            set(a, base + i * 8, x);
        }
        pair(base, values.len())
    }
    fn from_list(a: &[u8], x: u64) -> Vec<Self> {
        (0..(x >> 32) as usize)
            .map(|i| Self::get_value(a, slot(a, x as u32 as usize + i * 8)))
            .collect()
    }
}
fn pair(base: usize, n: usize) -> u64 {
    u64::from(u32::try_from(base).unwrap()) | (u64::from(u32::try_from(n).unwrap()) << 32)
}
fn reserve(a: &mut Vec<u8>, n: usize) -> usize {
    let p = a.len();
    a.resize(p + 8 * n, 0);
    p
}
fn set(a: &mut [u8], p: usize, v: u64) {
    a[p..p + 8].copy_from_slice(&v.to_le_bytes());
}
fn slot(a: &[u8], p: usize) -> u64 {
    u64::from_le_bytes(a[p..p + 8].try_into().unwrap())
}
pub(crate) fn arena<T: Value>(v: &T) -> Vec<u8> {
    let mut a = vec![0; 8];
    let x = v.put_value(&mut a);
    set(&mut a, 0, x);
    a
}
impl Value for u8 {
    fn list_bytes(v: &[Self]) -> u128 {
        v.len() as u128
    }
    const ID: u32 = 1;
    fn put_value(&self, _: &mut Vec<u8>) -> u64 {
        *self as u64
    }
    fn get_value(_: &[u8], x: u64) -> Self {
        x as u8
    }
    fn list(values: &[Self], a: &mut Vec<u8>) -> u64 {
        let p = a.len();
        a.extend(values);
        pair(p, values.len())
    }
    fn from_list(a: &[u8], x: u64) -> Vec<Self> {
        let p = x as u32 as usize;
        a[p..p + (x >> 32) as usize].to_vec()
    }
}
macro_rules! scalar {
    ($t:ty,$id:expr) => {
        impl Value for $t {
            const ID: u32 = $id;
            fn put_value(&self, _: &mut Vec<u8>) -> u64 {
                *self as u64
            }
            fn get_value(_: &[u8], x: u64) -> Self {
                x as Self
            }
        }
    };
}
scalar!(u32, 2);
scalar!(u64, 3);
impl Value for [u8; 32] {
    fn extra(&self) -> u128 {
        32
    }
    const ID: u32 = 5;
    fn put_value(&self, a: &mut Vec<u8>) -> u64 {
        let p = a.len();
        a.extend(self);
        p as u64
    }
    fn get_value(a: &[u8], x: u64) -> Self {
        a[x as usize..][..32].try_into().unwrap()
    }
}
impl Value for ShaderKey {
    fn extra(&self) -> u128 {
        32
    }
    const ID: u32 = 5;
    fn put_value(&self, a: &mut Vec<u8>) -> u64 {
        self.0.put_value(a)
    }
    fn get_value(a: &[u8], x: u64) -> Self {
        Self(Value::get_value(a, x))
    }
}
impl Value for String {
    fn extra(&self) -> u128 {
        self.len() as u128
    }
    const ID: u32 = 6;
    fn put_value(&self, a: &mut Vec<u8>) -> u64 {
        u8::list(self.as_bytes(), a)
    }
    fn get_value(a: &[u8], x: u64) -> Self {
        String::from_utf8(u8::from_list(a, x)).unwrap()
    }
}
impl<T: Value> Value for Vec<T> {
    fn extra(&self) -> u128 {
        T::list_bytes(self)
    }
    const ID: u32 = 64 + T::ID;
    fn put_value(&self, a: &mut Vec<u8>) -> u64 {
        T::list(self, a)
    }
    fn get_value(a: &[u8], x: u64) -> Self {
        T::from_list(a, x)
    }
}
impl<T: Value> Value for Option<T> {
    fn extra(&self) -> u128 {
        self.as_ref().map_or(0, T::extra)
    }
    const ID: u32 = match T::ID {
        1 => 7,
        2 => 8,
        24 => 26,
        _ => panic!(),
    };
    fn put_value(&self, a: &mut Vec<u8>) -> u64 {
        self.as_ref().map_or(u64::MAX, |v| v.put_value(a))
    }
    fn get_value(a: &[u8], x: u64) -> Self {
        (x != u64::MAX).then(|| T::get_value(a, x))
    }
}
impl Value for bool {
    const ID: u32 = 9;
    fn put_value(&self, _: &mut Vec<u8>) -> u64 {
        *self as u64
    }
    fn get_value(_: &[u8], x: u64) -> Self {
        x != 0
    }
}
macro_rules! choices {
    ($t:ty,$($variant:ident),+) => {impl Value for $t {
        const ID:u32=10;
        fn put_value(&self,_:&mut Vec<u8>)->u64{*self as u64+1}
        fn get_value(_:&[u8],x:u64)->Self{[$(Self::$variant),+][x as usize-1]}
    }}
}
choices!(Stages, Vertex, Fragment, VertexFragment, Compute);
choices!(MetalMathMode, DefaultFast, Safe);
choices!(
    MetalTarget,
    MacOs,
    Ios,
    IosSimulator,
    Tvos,
    TvosSimulator,
    VisionOs,
    VisionOsSimulator
);
choices!(VertexStep, Vertex, Instance);
choices!(
    VertexFormat,
    Float32,
    Float32x2,
    Float32x3,
    Float32x4,
    Uint32,
    Unorm8x4
);
choices!(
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
choices!(ScalarKind, Float, Sint, Uint);

macro_rules! object {
    ($id:expr,$t:ty,$($field:tt),+) => {lend_object!($t,$($field),+); impl Value for $t {
        const ID:u32=$id;
        fn extra(&self)->u128{0 $(+8+self.$field.extra())+}
        fn put_value(&self,a:&mut Vec<u8>)->u64{
            let base=reserve(a,[$(stringify!($field)),+].len());
            let mut cells=(base..).step_by(8);
            $(let x=self.$field.put_value(a); set(a,cells.next().unwrap(),x);)+
            base as u64
        }
        fn get_value(a:&[u8],x:u64)->Self{
            let mut cells=(x as usize..).step_by(8);
            Self{$($field:Value::get_value(a,slot(a,cells.next().unwrap()))),+}
        }
    }}
}
object!(
    11,
    BakedMetalVariant,
    key,
    vertex_layouts_hash,
    vertex_layouts,
    abi,
    reflection,
    stages,
    manifest_sha256,
    libraries
);
object!(
    12,
    BakedVulkanShader,
    reflection,
    vertex_layouts,
    manifest_sha256,
    modules,
    interfaces
);
object!(
    13,
    BakedDxilShader,
    reflection,
    vertex_layouts,
    manifest_sha256,
    containers,
    interfaces
);
object!(14, VertexLayout, stride, step, attributes);
object!(15, VertexAttribute, format, offset, location);
object!(
    16,
    MetalAbi,
    manifest_version,
    target,
    min_os,
    msl_version,
    math_mode,
    preserve_invariance,
    bounds_check_policy,
    translator_version,
    compiler_version
);
object!(17, ShaderReflection, key, entries);
object!(
    18,
    ShaderEntryReflection,
    name,
    stage,
    bindings,
    vertex_inputs
);
object!(
    19,
    ShaderBindingReflection,
    group,
    binding,
    visibility,
    kind,
    min_binding_size
);
object!(
    20,
    MetalStageSlots,
    entry_wgsl,
    entry_msl,
    stage,
    bindings,
    vertex_buffer_slots,
    sizes_buffer_slot,
    sizes_buffer_fields,
    needs_sizes_buffer,
    has_vertex_pulling,
    max_buffer_slot,
    max_texture_slot,
    max_sampler_slot,
    workgroup_size
);
object!(
    21,
    MetalBindingSlot,
    group,
    binding,
    stage,
    buffer,
    texture,
    sampler,
    binding_array_size
);
object!(24, StageInterface, inputs, outputs);
object!(25, Varying, location, kind, components);

impl Value for [u32; 3] {
    fn extra(&self) -> u128 {
        24
    }
    const ID: u32 = 22;
    fn put_value(&self, a: &mut Vec<u8>) -> u64 {
        u32::list(self, a) as u32 as u64
    }
    fn get_value(a: &[u8], x: u64) -> Self {
        std::array::from_fn(|i| slot(a, x as usize + 8 * i) as u32)
    }
}
impl Value for (u8, u8) {
    fn extra(&self) -> u128 {
        16
    }
    const ID: u32 = 23;
    fn put_value(&self, a: &mut Vec<u8>) -> u64 {
        let base = reserve(a, 2);
        set(a, base, self.0 as u64);
        set(a, base + 8, self.1 as u64);
        base as u64
    }
    fn get_value(a: &[u8], x: u64) -> Self {
        (slot(a, x as usize) as u8, slot(a, x as usize + 8) as u8)
    }
}
