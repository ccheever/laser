pub(crate) fn texture(
    device: &ProtocolObject<dyn MTLDevice>,
    d: &TextureDesc,
    levels: u32,
) -> Option<Obj<dyn MTLTexture>> {
    let t = texture_descriptor().ok()?;
    let mut shape = [0; 2];
    let flags = gm_draw::gm_native_texture(
        &mut shape,
        d.layers,
        d.samples != SampleCount::One,
        d.usage.contains(TextureUsage::TEXTURE_BINDING),
        d.usage.contains(TextureUsage::STORAGE_BINDING),
        d.usage.contains(TextureUsage::RENDER_ATTACHMENT),
        d.usage.contains(TextureUsage::TRANSIENT),
    )
    .unwrap();
    t.setPixelFormat(pixel_format(d.format));
    t.setTextureType(match shape[0] {
        0 => MTLTextureType::Type2D,
        1 => MTLTextureType::Type2DArray,
        2 => MTLTextureType::Type2DMultisample,
        _ => unreachable!("invalid texture shape"),
    });
    // SAFETY: validated dimensions, mip levels and samples are device-bounded.
    unsafe {
        t.setWidth(d.size.width as usize);
        t.setHeight(d.size.height as usize);
        t.setArrayLength(shape[1] as usize);
        t.setMipmapLevelCount(levels as usize);
        t.setSampleCount(samples(d.samples));
    }
    let mut usage = MTLTextureUsage::empty();
    if flags & 1 != 0 {
        usage |= MTLTextureUsage::ShaderRead;
    }
    if flags & 2 != 0 {
        usage |= MTLTextureUsage::ShaderWrite;
    }
    if flags & 4 != 0 {
        usage |= MTLTextureUsage::RenderTarget;
    }
    t.setUsage(usage);
    t.setStorageMode(if flags & 8 != 0 {
        MTLStorageMode::Memoryless
    } else {
        MTLStorageMode::Private
    });
    device.newTextureWithDescriptor(&t)
}
