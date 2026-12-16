    use BindingKind::*;
    let result=crate::ffi::gb_binding(&fields(space,ty,size,filtered)).unwrap();
    let kinds=[Uniform,StorageRead,Texture,Sampler,DepthTexture,ComparisonSampler,TextureArray,StorageReadWrite,
        StorageTextureWriteRgba16Float,StorageTextureWriteR32Float,StorageTextureWriteRgba8Unorm,TextureUnfilterable,TextureUint];
    match result as u32 {
        13=>Err(None),
        14=>Err(Some("read-write storage texture is unsupported; use write-only storage texture")),
        i=>Ok((kinds[i as usize].clone(),result>>32)),
    }
}
