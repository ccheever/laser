fn build_cases() -> serde_json::Value {
    let mut configs = vec![];
    for extra in [false, true] {
        let mut value = bootstrap(&signed_root());
        if extra {
            value["targets_seq_floor"] = json!(u64::MAX);
            value["time_floor"] = json!(537);
            value["grants"] = json!(["z", "a", "a", "b\t"]);
            value["linked_capabilities"] = json!(["shape", "é"]);
            value["min_schema_version"] = json!(u32::MAX);
            value["embedded_bundle_id"] = json!("id\"\\\n");
        }
        let (cfg, _) = exact_delivery::DeliveryBootstrap::parse_and_validate_at(
            &serde_json::to_vec(&value).unwrap(),
            2_000_000_000,
        )
        .unwrap();
        configs.push(json!([cfg, serde_json::to_string(&cfg).unwrap()]));
    }
    let mut stages = vec![];
    for bits in 0..16 {
        let temp = tempfile::tempdir().unwrap();
        let bundle = temp.path().join("bundle");
        fs::create_dir(&bundle).unwrap();
        let active = bits & 1 != 0;
        let origin = (bits & 2 != 0).then(|| origin::Origin {
            account: None,
            envelope: b"envelope".to_vec(),
        });
        let carrier = bits & 4 != 0;
        let stale = bits & 8 != 0;
        if stale {
            fs::write(bundle.join("launch.exls"), b"stale").unwrap();
        }
        if carrier {
            fs::write(temp.path().join("app.ibc"), b"IBC2-payload").unwrap();
        }
        delivery::stage_bundle_assets(
            &bundle,
            temp.path(),
            active.then_some(b"{}"),
            origin.as_ref(),
            b"plan",
            carrier,
        )
        .unwrap();
        let files: BTreeMap<_, _> = fs::read_dir(&bundle)
            .unwrap()
            .map(|item| {
                let item = item.unwrap();
                (
                    item.file_name().into_string().unwrap(),
                    fs::read_to_string(item.path()).unwrap(),
                )
            })
            .collect();
        stages.push(json!([bits, files]));
    }
    let mut errors = vec![];
    for raw in [vec![], b"{}".to_vec(), vec![32; 32769]] {
        let app = tempfile::tempdir().unwrap();
        fs::write(app.path().join("delivery.json"), &raw).unwrap();
        let detail = exact_delivery::DeliveryBootstrap::parse_and_validate(&raw)
            .err()
            .unwrap()
            .to_string();
        let mut header = String::new();
        let mut sources = vec![];
        let why = delivery::prepare(app.path(), &mut header, &mut sources)
            .unwrap_err()
            .to_string();
        assert!(header.is_empty() && sources.is_empty());
        errors.push(json!([
            raw.len(),
            detail,
            why.replace(app.path().to_str().unwrap(), "app")
        ]));
    }
    json!({"configs":configs,"stages":stages,"errors":errors})
}
