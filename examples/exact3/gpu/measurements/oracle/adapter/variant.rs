mod k {
    include!(env!("GF_ABI"));
}
pub fn variant(
    libraries: Vec<Vec<u8>>,
    compiler: String,
    digest: [u8; 32],
) -> exact_gpu_manifest::BakedMetalVariant {
    // K builds the entire descriptor with empty slots for the two opaque
    // caller-owned fields. Move their allocations intact across the ABI.
    let mut dst = vec![0; 512];
    loop {
        let n = k::gm_variant(PAINTER, &[], &digest, &[], &[], &mut dst).unwrap();
        assert_ne!(n, 0);
        if n != u32::MAX {
            let mut v = exact_gpu_manifest::load_entry(&dst[..n as usize]);
            v.abi.compiler_version = compiler;
            v.libraries = libraries;
            return v;
        }
        let next = dst.len().saturating_mul(2).min(u32::MAX as usize);
        assert!(next > dst.len());
        dst.resize(next, 0)
    }
}
