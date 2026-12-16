mod k {
    include!(env!("GF_ABI"));
}
pub fn variant(
    libraries: Vec<Vec<u8>>,
    compiler: String,
    digest: [u8; 32],
) -> exact_gpu_manifest::BakedMetalVariant {
    let mut end = 0;
    let ends: Vec<_> = libraries
        .iter()
        .map(|lib| {
            end += u32::try_from(lib.len()).unwrap();
            end
        })
        .collect();
    let bytes = libraries.concat();
    let mut dst = vec![0; 512];
    loop {
        let n = k::gm_variant(
            PAINTER,
            compiler.as_bytes(),
            &digest,
            &bytes,
            &ends,
            &mut dst,
        )
        .unwrap();
        assert_ne!(n, 0);
        if n != u32::MAX {
            return exact_gpu_manifest::load_entry(&dst[..n as usize]);
        }
        dst.resize(dst.len() * 2, 0)
    }
}
