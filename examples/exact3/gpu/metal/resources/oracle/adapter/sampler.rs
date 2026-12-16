    let mut values = [0; 6];
    gm_resources::gm_resources_sampler(
        d.address as u32, d.min as u32, d.mag as u32, d.mipmap as u32,
        d.compare.map_or(u32::MAX, |v| v as u32), anisotropy as u32, &mut values,
    ).unwrap();
    let [mode, min, mag, mip, compare, amount] = values.map(|v| v as usize);
    let address = MTLSamplerAddressMode(mode);
    s.setSAddressMode(address);
    s.setTAddressMode(address);
    s.setRAddressMode(address);
    s.setMinFilter(MTLSamplerMinMagFilter(min));
    s.setMagFilter(MTLSamplerMinMagFilter(mag));
    s.setMipFilter(MTLSamplerMipFilter(mip));
    s.setMaxAnisotropy(amount);
    s.setCompareFunction(MTLCompareFunction(compare));
