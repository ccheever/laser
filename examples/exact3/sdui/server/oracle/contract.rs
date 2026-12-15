include!("adapter/caps.rs");
include!("adapter/plan.rs");
fn plans() {
    let cases = include!(env!("CONTRACT_CASES"));
    for (i, src) in cases.into_iter().enumerate() {
        let path = std::path::PathBuf::from(std::env::var("ORACLE_WORK").unwrap())
            .join(format!("fixture{i}.contract"));
        std::fs::write(&path, src).unwrap();
        let plan = contract::compile_path(&path).unwrap();
        let (s, p) = pack_plan(&plan);
        let input: Vec<_> = p.into_iter().flat_map(u64::to_le_bytes).collect();
        let digest = EnvelopeManifest::from_plan(&plan).envelope_digest();
        let (cs, cp) = pack_capabilities(&plan);
        let cap_input: Vec<_> = cp.into_iter().flat_map(u64::to_le_bytes).collect();
        test(
            "caps",
            i,
            format!(
                "ss_check_caps(s: {},input: {},hash: {digest},ts: {})",
                bytes(&cs),
                bytes(&cap_input),
                lit(&EnvelopeManifest::from_plan(&plan).generate_typescript_sdk())
            ),
        );
        let (status, wire) = match exact_sdui_server::compile_plan_to_screen(
            &plan,
            "live-dashboard",
            "Dashboard",
            1,
        ) {
            Ok(bundle) => (0, bundle.screen.skeleton_bytes),
            Err(e) => (
                match e.code {
                    "UNSUPPORTED_CONDITIONAL_ARM" => 1,
                    "EMPTY_PLAN" => 2,
                    "UNSUPPORTED_COMPONENT_ARGS" => 3,
                    "UNSUPPORTED_MULTI_HANDLER" => 4,
                    "MISSING_BUTTON_ACTION" => 5,
                    "UNSUPPORTED_TEXT_EXPR" => 6,
                    _ => panic!("{e:?}"),
                },
                vec![],
            ),
        };
        test(
            "plan",
            i,
            format!(
                "ss_check_plan(s: {},input: {},digest: {digest},status: {status},wire: {})",
                bytes(&s),
                bytes(&input),
                bytes(&wire)
            ),
        );
    }
}
