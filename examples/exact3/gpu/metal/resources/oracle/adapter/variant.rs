fn lookup<'a>(
    libraries: &'a Libraries,
    key: &(ShaderKey, [u8; 32]),
    compute: bool,
) -> Option<&'a (BakedMetalVariant, Vec<Obj<dyn MTLLibrary>>)> {
    let mut choice = gm_resource_registry::GmResourceChoice::default();
    let mut window = [0; 65 * 64];
    let mut rows = libraries.keys();
    loop {
        let mut n = 0;
        for ((shader, layout), dst) in rows.by_ref().take(64).zip(window.chunks_exact_mut(64)) {
            n += gm_keys::gm_library_key(&shader.0, layout, dst).unwrap() as usize;
        }
        if gm_resource_registry::gm_resources_choose(
            &mut choice, &mut window[..n + 64], &key.0.0, &key.1, compute,
        ).unwrap() || n == 0 { break; }
    }
    libraries.values().nth((choice.token as usize).checked_sub(1)?)
}
