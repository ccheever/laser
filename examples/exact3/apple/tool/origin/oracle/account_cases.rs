// Runs in the private test module, with the crate's own app factory,
// source edits and assertions still in their original lexical scope.
#[test]
fn harvest_origin_vectors_account() {
    use serde_json::json;
    let mut rows = Vec::new();
    let input = "input value=draft input=typeTitle";
    let cases: &[(&[(&str, &str)], u32)] = &[
        (&[], 0),
        (&[(input, "input value=draft input=typeTitle submit=signIn")], 16),
        (&SVG, 4),
        (&[(
            "      button \"Sign out\" press=signOut\n",
            "      button \"Sign out\" press=signOut\n      image \"symbol:sf/star.fill\" width=40 height=40 aria-label=\"Star\"\n",
        )], 2),
        (&[(
            "      button \"Sign out\" press=signOut\n",
            "      button \"Sign out\" press=signOut\n      column height=40 gesture=\"tap(taps=2)\" dblclick=signOut testId=\"twice\"\n        text \"Twice\"\n",
        )], 1),
        (&[
            ("  action signOut:\n", "  action point(hovered: bool):\n    draft = \"\"\n  action signOut:\n"),
            ("button \"Sign out\" press=signOut", "button \"Sign out\" press=signOut hover=point"),
        ], 512),
    ];
    for (edits,primary) in cases {
        let dir=account_app_with(edits);
        let plan=collection(dir.path()).unwrap();
        let missing=unsupported(plan.plan());
        // A submit callback also changes the ordinary field policy.
        let mask=*primary | if crate::selection::field_policy(plan.plan()) {256} else {0};
        let provider=plan.plan();
        use exact_plan::EventKind;
        let flags=[
            swift_hooks::needs_gesture_bridge(provider),swift_hooks::plan_uses_gesture_commits(provider),
            crate::selection::native(provider,"Image"),crate::selection::native(provider,"Svg"),
            crate::selection::alerts(provider),exact_core_plan::dialog_commands_required(provider),
            exact_core_plan::back_guards_required(provider),crate::selection::field_submit(provider),
            crate::selection::separator_keys(provider),crate::selection::field_handles(provider,EventKind::Key),
            crate::selection::field_completion(provider),crate::selection::field_policy(provider),
            provider.handlers.iter().any(|h|h.event==EventKind::Hover),
        ];
        let facts=flags.into_iter().enumerate().fold(0,|bits,(i,b)|bits|((b as u32)<<i));
        rows.push(json!(["unsupported",[facts,false],mask]));
        rows.push(json!(["lacking",[mask],missing.join(", ")]));
        for carrier in [false,true]{
            let answer=select_in(contract::Manifest::read(dir.path()),&[],&plan,carrier);
            let bits=mask | if carrier {1024}else{0};
            let decision=match answer {
                Ok(Some(_))=>1,Ok(None)=>0,
                Err(e)=>{rows.push(json!(["account_message",[5,bits,plan.declaration().name,""],e]));5}
            };
            rows.push(json!(["select_in",[true,0,bits],decision]));
        }
    }
    let signed=account_app(true);
    let plan=collection(signed.path()).unwrap();
    let unsigned=account_app(false);
    let why=select(contract::Manifest::read(unsigned.path()),&[],&plan).unwrap_err();
    rows.push(json!(["account_message",[4,0,plan.declaration().name,""],why]));
    rows.push(json!(["select_in",[true,3,0],4]));
    let (source,dir)=(root().join("apps/notebook"),account_app(true));
    for path in [source.as_path(),dir.path()] {
        let plan=collection(path).unwrap();
        let account=plan.account_partition().is_some();
        let why=select(Err("malformed".into()),&[],&plan);
        rows.push(json!(["select_in",[account,1,0],if why.is_err(){2}else{0}]));
    }
    let output=std::path::PathBuf::from(std::env::var_os("ORIGIN_VECTORS").unwrap());
    fs::write(output.with_extension("account"),serde_json::to_vec(&rows).unwrap()).unwrap();
}
