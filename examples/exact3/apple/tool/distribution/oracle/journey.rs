    use exact_delivery::{host::HostSession, ActiveRelease, PriorTermination};
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("store");
    let embedded = dir.path().join("embedded");
    fs::create_dir(&embedded).unwrap();
    let hello = plan("Hello world");
    fs::write(embedded.join("hello.plan"), &hello).unwrap();
    let assets = serde_json::to_vec(&BTreeMap::from([("hello.plan", Blob {
        sha256: sha256(&hello), bytes: hello.len() as u64
    })])).unwrap();
    let now = base + 120;
    let mut launches = vec![];
    for step in 0..8 {
        let mut session = HostSession::launch_bootstrap_assets_json(
            &serde_json::to_vec(&bootstrap).unwrap(), store.clone(), embedded.clone(),
            &assets, PriorTermination::Unknown).unwrap();
        let active = match session.active_release() {
            ActiveRelease::Embedded => 0,
            ActiveRelease::Staged(id) => id.sequence,
        };
        let bytes = session.open_asset("hello.plan").unwrap();
        assert_eq!(bytes, *match active {
            0 => &hello, 2 => &v2.blob.1, 3 => &v3.blob.1, _ => unreachable!()
        });
        let pixel = bytes != v3.blob.1;
        let healthy = pixel && matches!(step, 0 | 2 | 7);
        if pixel { session.mark_first_pixel(1).unwrap(); }
        if healthy { session.mark_healthy(30001).unwrap(); }
        let mut activate = 0;
        let mut refusal = String::new();
        if seed == "dead-origin" {
            refusal = "no response".into();
        } else if matches!(step, 1 | 4) {
            let release = if step == 1 { &v2 } else { &v3 };
            let (id, missing) = session.stage_metadata_json(&release.json(), now).unwrap();
            assert_eq!(missing.len(), 1);
            assert_eq!(encode_hex(missing[0].sha256), release.blob.0);
            session.stage_blob_reader(id, missing[0].sha256, release.blob.1.as_slice()).unwrap();
            session.activate(id, || Some(now)).unwrap();
            activate = id.sequence;
        } else if pixel && matches!(step, 2 | 3 | 7) {
            let data = match step { 2 => forged.clone(), 3 => v1.json(), _ => v3.json() };
            let err = session.stage_metadata_json(&data, now).unwrap_err();
            refusal = format!("{err:?}");
        }
        drop(session);
        let forget = !pixel && seed == "uncounted-failures" && step < 7;
        if forget { forget_attempt(&store); }
        launches.push(json!([active, pixel, healthy, activate, forget, refusal]));
        if seed == "dead-origin" || (step == 7 && !pixel) { break; }
    }
    json!([seed, launches])
}

fn main() {
    println!("{}", json!(["normal", "dead-origin", "uncounted-failures"].map(run)));
}
