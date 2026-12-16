fn lookup<'a>(
    libraries: &'a Libraries,
    key: &(ShaderKey, [u8; 32]),
    compute: bool,
) -> Option<&'a (BakedMetalVariant, Vec<Obj<dyn MTLLibrary>>)> {
    let mut keys = Vec::with_capacity(libraries.len() * 64);
    for (shader, layout) in libraries.keys() {
        keys.extend_from_slice(&shader.0);
        keys.extend_from_slice(layout);
    }
    let at = gm_visitors::gm_variant_find(&keys, &key.0.0, &key.1).unwrap();
    let slot = if gm_resource_plan::gm_resources_fallback(compute, at, libraries.len() as u32).unwrap() {
        gm_visitors::gm_variant_find(&keys, &key.0.0, &[]).unwrap()
    } else {
        at
    };
    libraries.values().nth(slot as usize)
}
