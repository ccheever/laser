#[test]
fn artifact_counterexamples() {
    let mut targets=Targets::default();
    let target=crate::units::Target {
        name:"leaf".into(),kind:vec!["bin".into()],src_path:"member/custom.rs".into(),test:true,
    };
    targets.add("other/Cargo.toml",[("member",&[target][..])]);
    let log="Running unittests custom.rs (leaf-000)\ntest result: ok. 1 passed; 0 failed;\n";
    for (manifest,passed) in [("other/Cargo.toml",true),("member/Cargo.toml",true),("absent/Cargo.toml",false)] {
        let mut out=Output{success:true,log:log.into(),..Default::default()};
        refuse_empty_tests(&format!("cargo test --manifest-path {manifest} --bin leaf"),&mut out,true,&targets);
        assert_eq!(out.success,passed,"{manifest}");
    }
    assert_eq!(chained_bun_steps("bun test a && bun test x\0y").unwrap(),["bun test a","bun test x\0y"]);
}
