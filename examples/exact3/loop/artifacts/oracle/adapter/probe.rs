// Smoke every generated binding, including operations for which the
// original tests perform an expensive end-to-end build.
#[test]
fn artifact_binding_contract() {
    use art_abi::*;
    assert_eq!(lo_artifacts_candidates(&[],&[],&mut [],&mut [],&mut [],&mut [],&mut []).unwrap(),0);
    assert!(lo_artifacts_assign(&[],&[u64::MAX,0],&mut []).unwrap());
    assert!(!lo_artifacts_extend(&mut [0;20],64).unwrap());
    assert_eq!(lo_artifacts_paths(b"target/debug/x",&[14,0],&mut [0]).unwrap(),1);
    assert_eq!(lo_artifacts_private_targets(b"a",&[1,0,0,0],&mut [0;2]).unwrap(),2);
    assert_eq!(lo_artifacts_package(b"leaf",b"id",&artifact_frame(&["le?*@1"]),&[],false).unwrap(),1);
    let mut data=vec![0;4096];
    let mut env=[0;19];
    for i in [5,6,7,13,16,18] {env[i]=u64::MAX}
    assert_eq!(lo_artifacts_environment(b"",&env,false,false,&mut data).unwrap(),642);
    assert_eq!(lo_artifacts_metadata(br#"{"packages":[]}"#,&[],&[],false,&mut data).unwrap(),0);
    assert_eq!(artifact_json_error(b"",19),"EOF while parsing a value at line 1 column 0");
    assert_eq!(lo_artifacts_products(b"{}",b"",false,false,&mut [0;2],&mut [],&mut data,&mut [0;3]).unwrap(),0);
    let mut rows=vec![0;4096];
    assert_eq!(libtest_count("running 7 tests"),7);
    assert_eq!(relative_manifest("a/../Cargo.toml").unwrap(),Path::new("Cargo.toml"));
    assert_eq!(workspace_directory(Path::new("side")), include_str!("art_side.txt"));
    assert_eq!(steps("env A=x true").unwrap()[0].assignments,["A=x"]);
    assert_eq!(chained_bun_steps("bun test a && bun test b").unwrap(),["bun test a","bun test b"]);
    let mut result=Output{success:true,..Default::default()};
    assert!(needs_test_evidence("cargo test --lib"));
    assert!(lo_artifacts_refusal(&mut data).unwrap()>0);
    refuse_empty_tests("cargo test --lib",&mut result,true,&Targets::default());
    assert!(!result.success && result.log.starts_with("\ntest-filter-empty:"));
    assert_eq!(option_values(&["-pabc"],"--package","-p"),["abc"]);
    assert!(parse("cargo test").is_some());
    let unit:crate::units::Unit=toml::from_str("check = 'cargo test'\ngate = false\n").unwrap();
    assert!(!undeclared(&unit));
    assert_eq!(Plan::key("cargo test",None).unwrap(),r#"[null,["cargo","test"],{},[]]"#);
    assert!(Guard::is_private_workspace_build("cargo build --offline"));
    assert_eq!(lo_artifacts_cache(b"cache:carrier",false).unwrap(),4);
    assert_eq!(lo_artifacts_identify(b"side",b"",true,true,true,false,true,true).unwrap(),1);
    assert_eq!(lo_artifacts_step(0,6,b"exit 0",&mut rows,&mut data,&[]).unwrap(),12);
    assert_eq!(&data[..12],b"sh\0-c\0exit 0");
    assert_eq!(artifact_guard_script(0,"","","",false),include_str!("art_private.txt"));
    let mut counts=[0;2];
    assert!(lo_artifacts_counts(b"build\ndenied\n",&mut counts).unwrap());
    assert_eq!(counts,[1,1]);
    assert_eq!(lo_artifacts_documentation(b"{}\npassed",true,&mut data).unwrap(),7);
    assert_eq!(&data[..7],b"passed\n");
    let mut table=artifact_output(&result,0).to_vec();
    assert!(folded(&mut table,&mut result,&Output{timed_out:true,..Default::default()},false));
}
