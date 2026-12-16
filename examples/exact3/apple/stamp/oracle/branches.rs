// Additional scenarios share the real Rust test builders.
fn additional_branches() {
    let app = TempDir::new().unwrap();
    let pack = TempDir::new().unwrap();
    let out = TempDir::new().unwrap();
    write_hello_app(
        app.path(),
        serde_json::json!({
            "app":{"id":"com.example.icons","name":"Icons"},
            "host":{"ios":{"resources":[
                {"from":"z.txt","to":"shared.txt"},
                {"from":"a.txt","to":"shared.txt"}
            ]}},
            "icons":[{"src":"badge.PNG"},{"src":"skip.svg"}]
        }),
    );
    fs::write(app.path().join("a.txt"), b"a").unwrap();
    fs::write(app.path().join("z.txt"), b"z").unwrap();
    fs::write(app.path().join("badge.PNG"), b"png").unwrap();
    build_host_pack(pack.path(), SdkTarget::Device, COMMIT_A, "core");
    let req = StampRequest {
        app_dir: app.path(),
        out_dir: out.path(),
        host_pack_dir: pack.path(),
        sdk: SdkTarget::Device,
        host_target: Target::MacArm64,
        host_env: HostEnvironment::default(),
        expected_commit: Some(COMMIT_A),
        allow_unpinned_host_pack: false,
        bundle_id_override: None,
        version_override: None,
        build_number_override: None,
        part_pin: None,
    };
    exact_apple_stamp::stamp::stamp(&req, |_| {}).unwrap();
    assert_eq!(
        fs::read(out.path().join("Icons.app/AppIcon0.png")).unwrap(),
        b"png"
    );
    assert!(!out.path().join("Icons.app/AppIcon1.png").exists());
    assert_eq!(fs::read(out.path().join("Icons.app/Resources/shared.txt")).unwrap(), b"z");
    let source = r##"component Example:
  state show: bool = true
  view:
    svg viewBox="0 0 10 10" width="10" height="10":
      if show:
        path d="M0 0 L10 10" stroke="#000" stroke-width=2
"##;
    let mut plan = contract::compile_at_tier(source, contract::ComponentTier::Frames).unwrap();
    crate::cases::drawings(&plan);
    let sites = exact_apple_stamp::classify::authored_vector_sites(&plan);
    assert_eq!(sites.len(), 2);
    // Add a boundary explicitly. Constant folding can remove the conditional.
    let empty = exact_plan::Code { offset: 0, len: 0 };
    plan.regions.push(exact_plan::RegionsRow {
        kind: exact_plan::RegionKind::Each,
        parent: Some(exact_plan::NodesId(*sites.first().unwrap())),
        order: 0,
        arm: None,
        subject: empty,
        key: empty,
        arms: exact_plan::ArmsRange { start: 0, len: 0 },
    });
    assert_eq!(
        exact_apple_stamp::classify::authored_vector_sites(&plan),
        sites
    );
    crate::cases::trace("branches", &format!("{sites:?}"));
}
