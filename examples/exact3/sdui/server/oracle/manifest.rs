use exact_sdui_server::{ComponentSignature, EnvelopeManifest, NamedSlotMap};
include!("adapter/pack.rs");
include!(env!("MANIFEST"));
fn manifests() {
    let (escaped, compiled) = escaping();
    let params = EnvelopeManifest {
        server_actions: vec!["send".into(), "reset".into()],
        server_action_params: [(
            "send".into(),
            vec![
                ("$id".into(), "u32".into()),
                ("9key".into(), "boolean".into()),
                ("name".into(), "List".into()),
            ],
        )]
        .into_iter()
        .collect(),
        components: ["9x", "_9x", "", "🦆", "9x_2", "9x"]
            .into_iter()
            .map(|name| ComponentSignature {
                name: name.into(),
                props: vec![],
                slots: vec![],
                schema_hash: u64::MAX,
            })
            .collect(),
        ..Default::default()
    };
    for (i, (manifest, screen)) in [
        (sample_manifest(), None),
        (escaped, Some(compiled)),
        (params, None),
        (EnvelopeManifest::default(), None),
    ]
    .iter()
    .enumerate()
    {
        let slots = screen.as_ref().map(|v| &v.slots);
        let (s, m) = pack_manifest(manifest, slots);
        let wire: Vec<_> = m.iter().flat_map(|v| v.to_le_bytes()).collect();
        let hash = manifest.envelope_digest();
        let ts = manifest.generate_typescript_sdk_with_slots(slots);
        let constants = screen
            .as_ref()
            .map(|v| v.generate_rust_slot_constants())
            .unwrap_or_default();
        test(
            "manifest",
            i,
            format!(
                "ss_check_manifest(s: {},wire: {},hash: {hash},ts: {},constants: {})",
                bytes(&s),
                bytes(&wire),
                lit(&ts),
                lit(&constants)
            ),
        );
    }
}
