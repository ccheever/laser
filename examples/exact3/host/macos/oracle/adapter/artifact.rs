pub(crate) fn artifact_gate(options: &crate::MacosBuildOptions,
                            release: &crate::package::ReleaseOptions<'_>) -> Result<(), String> {
    fn classify(mut value: &str) -> u32 {
        let mut state = 0;
        while !value.is_empty() {
            let (part, rest) = value.split_at(value.floor_char_boundary(1 << 20));
            state = k::mac_artifact_word(state, part.as_bytes()).unwrap();
            value = rest;
        }
        state
    }
    let present = [options.out_dir.is_some(), options.bundle_id_override.is_some(),
        options.version_override.is_some(), options.build_number_override.is_some(),
        options.signing_identity.is_some(), release.notary_profile.is_some(), release.host_pack.is_some()];
    let slots: [u64; 7] = std::array::from_fn(|i| if present[i] { i as u64 + 1 } else { 0 });
    let identity = classify(options.signing_identity.as_deref().unwrap_or_default());
    let profile = classify(release.notary_profile.unwrap_or_default());
    let request = |dst: &mut [u8]| k::mac_artifact_check(&slots, options.release, options.unsigned,
        release.dmg, release.export_host_pack, cfg!(target_os = "macos"), identity, profile, dst).unwrap();
    let response = request(&mut []);
    match response & 255 {
        1 => Ok(()),
        5 => {
            let mut bytes = vec![0; (response >> 8) as usize];
            assert_eq!(request(&mut bytes), response);
            Err(String::from_utf8(bytes).unwrap())
        }
        _ => panic!("invalid macOS build completion"),
    }
}
