include!("adapter/caps.rs");
include!("adapter/plan.rs");
fn plans() {
    let cases = include!(env!("CONTRACT_CASES"));
    let two = cases[1]
        .replacen(
            "  view",
            "  action second\n    clicks = clicks + 1\n  view",
            1,
        )
        .replace(
            "      button \"Refresh\" press=refreshFeed",
            "      button \"Refresh\" press=refreshFeed\n      button \"Second\" press=second",
        );
    let emphasis = [
        "font-size=19",
        "font-size=20",
        "font-size=21",
        "font-weight=599",
        "font-weight=600",
        "font-weight=601",
        "font-size=11",
        "font-size=12",
        "font-size=13",
        "font-size=20 font-weight=600",
        "font-size=19 font-weight=600",
        "font-size=12 font-weight=600",
        "font-size=13 font-weight=599",
    ]
    .map(|binding| cases[1].replace("font-size=24", binding));
    let gaps = [0, 1, 4, 5, 8, 9, 12, 13, 16, 17]
        .map(|gap| cases[1].replace("gap=12", &format!("gap={gap}")));
    for (i, src) in cases
        .into_iter()
        .chain([cases[1], two.as_str(), cases[1]])
        .chain(emphasis.iter().map(String::as_str))
        .chain(gaps.iter().map(String::as_str))
        .enumerate()
    {
        let path = std::path::PathBuf::from(std::env::var("ORACLE_WORK").unwrap())
            .join(format!("fixture{i}.contract"));
        std::fs::write(&path, src).unwrap();
        let mut plan = contract::compile_path(&path).unwrap();
        if i == 6 {
            plan = exact_plan::builder::PlanBuilder::new(0, 0)
                .finish()
                .unwrap();
        }
        if i == 7 {
            let node = plan
                .nodes
                .to_mut()
                .iter_mut()
                .find(|node| node.handlers.len > 0)
                .unwrap();
            node.handlers.len = 2;
        }
        if i == 8 {
            plan.component_uses[0].arm = Some(exact_plan::ArmsId(123));
        }
        let (s, p) = pack_plan(&plan);
        let input: Vec<_> = p.into_iter().flat_map(u64::to_le_bytes).collect();
        let digest = EnvelopeManifest::from_plan(&plan).envelope_digest();
        if i < 9 {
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
        }
        let (status, wire, split) = match exact_sdui_server::compile_plan_to_screen(
            &plan,
            "live-dashboard",
            "Dashboard",
            1,
        ) {
            Ok(bundle) => (0, bundle.screen.skeleton_bytes, 0),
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
                format!("{}{}", e.message, e.fix.unwrap()).into_bytes(),
                e.message.len(),
            ),
        };
        test(
            "plan",
            i,
            format!(
                "ss_check_plan(s: {},input: {},digest: {digest},status: {status},split: {split},wire: {})",
                bytes(&s),
                bytes(&input),
                bytes(&wire)
            ),
        );
    }
}
