fn lookup<'a>(
    libraries: &'a Libraries,
    key: &(ShaderKey, [u8; 32]),
    compute: bool,
) -> Option<&'a (BakedMetalVariant, Vec<Obj<dyn MTLLibrary>>)> {
    let mut keys = vec![0; (libraries.len() + 1) * 64];
    for ((shader, layout), dst) in libraries.keys().zip(keys.chunks_exact_mut(64)) {
        assert_eq!(gm_keys::gm_library_key(&shader.0, layout, dst).unwrap(), 64);
    }
    let slot = gm_resource_tables::gm_resources_library(&mut keys, &key.0.0, &key.1, compute).unwrap();
    libraries.values().nth(slot as usize)
}
