include!(concat!(env!("S"), "/abi/gm.rs"));
use exact_gpu_device::BindingKind::*;
use exact_gpu_manifest as reference;

fn main() {
    let kinds = [Uniform, StorageRead, Texture, Sampler, DepthTexture, ComparisonSampler,
        TextureArray, StorageReadWrite, StorageTextureWriteRgba16Float,
        StorageTextureWriteR32Float, StorageTextureWriteRgba8Unorm, TextureUnfilterable, TextureUint];
    for a in kinds {
        for b in kinds {
            assert_eq!(gm_binding_kind_compatible(a as u32, b as u32).unwrap(),
                reference::binding_kind_compatible(a,b));
        }
    }
    println!("169 binding pairs matched");
}
