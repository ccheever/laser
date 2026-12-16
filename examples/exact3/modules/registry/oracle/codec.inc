fn entry_wire(e: &ToolchainPackageEntry) -> (&String, &String, u32, u32, &String) {
    (
        &e.package_id,
        &e.version,
        e.tier as u32,
        e.wave as u32,
        &e.toolchain_uri,
    )
}
fn codec_oracle(kind: u32, input: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    match kind {
        0 => {
            let t: RosterTier = serde_json::from_slice(input).ok()?;
            Some(((t as u32).ms_bytes(), serde_json::to_vec(&t).unwrap()))
        }
        1 => {
            let w: RolloutWave = serde_json::from_slice(input).ok()?;
            Some(((w as u32).ms_bytes(), serde_json::to_vec(&w).unwrap()))
        }
        2 => {
            let e: ToolchainPackageEntry = serde_json::from_slice(input).ok()?;
            Some((entry_wire(&e).ms_bytes(), serde_json::to_vec(&e).unwrap()))
        }
        3 => {
            let m: ToolchainPackageManifest = serde_json::from_slice(input).ok()?;
            let entries: Vec<_> = m.packages.iter().map(|(k, e)| (k, entry_wire(e))).collect();
            Some((
                (&m.toolchain_version, &m.toolchain_digest, entries).ms_bytes(),
                serde_json::to_vec(&m).unwrap(),
            ))
        }
        4 => {
            let r: PublicReleaseRecord = serde_json::from_slice(input).ok()?;
            Some((
                (
                    &r.app_id,
                    &r.release_compat_id,
                    &r.toolchain_digest,
                    &r.artifact_digests,
                    &r.diagnostics,
                )
                    .ms_bytes(),
                serde_json::to_vec(&r).unwrap(),
            ))
        }
        _ => None,
    }
}
fn samples() -> Vec<(u32, Vec<u8>)> {
    let mut rows = Vec::new();
    for (kind, text) in [
        (0, r#""tier1-a""#),
        (0, r#"{"tier1-b":null}"#),
        (0, r#""gpu-core""#),
        (0, r#""tier2""#),
        (1, r#""wave1-b""#),
        (1, r#""wave2""#),
        (1, r#"{"wave3":null}"#),
        (2, r#"["pkg","v","tier1-b","wave2","uri"]"#),
        (
            2,
            r#"{"package_id":"a","version":"v","toolchain_uri":"u","wave":"wave3","tier":"tier2","future":[1]}"#,
        ),
        (
            3,
            r#"["v","d",{"z":["x","y","tier2","wave3",""],"a":["b","c","tier1-b","wave2",""]}]"#,
        ),
        (
            3,
            r#"{"toolchain_digest":"d","packages":{},"toolchain_version":"v"}"#,
        ),
        (
            4,
            r#"["","x","y",{"b":"old","a":"🌱","b":"new"},["\u0000","π\n"]]"#,
        ),
        (
            4,
            r#"{"app_id":"a","diagnostics":[],"artifact_digests":{},"toolchain_digest":"","release_compat_id":""}"#,
        ),
    ] {
        rows.push((kind, text.as_bytes().to_vec()));
    }
    rows
}
