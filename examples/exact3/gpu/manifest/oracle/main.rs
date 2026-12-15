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
    assert!(gm_million().unwrap());
    let mut seed=0x826e2015u32;
    for n in 0..260 {
        let bytes: Vec<u8>=(0..n).map(|_| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed>>24) as u8}).collect();
        let mut out=[0;32];
        assert_eq!(gm_sha256(&bytes,&mut out).unwrap(),32);
        assert_eq!(out,reference::sha256(&bytes));
    }
    println!("260 SHA-256 lengths matched");
}
