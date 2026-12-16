#[test]
fn harvest_prebuilt_cases() {
    use std::io::Write;
    let mut rows = fs::File::create(std::env::var_os("PREBUILT_ROWS").unwrap()).unwrap();
    let mut push = |op: &str, arg: u32, input: &[u8], output: &[u8]| {
        let hex = |s:&[u8]| s.iter().map(|b|format!("{b:02x}")).collect::<String>();
        writeln!(rows,"{op}\t{arg}\t{}\t{}",hex(input),hex(output)).unwrap();
    };
    for lists in [false,true] {
        let ((h,s), router)=registry(true,lists,b"").unwrap();
        assert!(router);
        let mut bytes=(h.len() as u32).to_le_bytes().to_vec();
        bytes.extend(h.as_bytes());
        bytes.extend(s.as_bytes());
        push("links",lists as u32,b"",&bytes);
    }
    for (i,kind) in [ResidentKind::Core,ResidentKind::Calls,ResidentKind::Canvas,ResidentKind::CanvasCalls].into_iter().enumerate(){
        let recipe=Recipe::new(kind);
        for (op,value) in [
            ("archive",recipe.archive().to_owned()),("rust",recipe.rust_flags(false)),
            ("measure",recipe.rust_flags(true)),("defines",recipe.swift_defines().collect::<Vec<_>>().join(" ")),
            ("ordinary",recipe.ordinary_swift_flags().collect::<Vec<_>>().join(" ")),
            ("selection",recipe.ordinary_swift_selection())]{
            push(op,i as u32,b"",value.as_bytes());
        }
    }
    for body in ["text \"inert=true\"","column inert=true\n      text \"Ready\"","column inert=false\n      text \"Ready\"","column inert=held\n      text \"Ready\""]{
        let plan=contract::compile(&format!("component App\n  state held = false\n  view\n    {body}\n")).unwrap();
        let mut bytes=vec![];
        for b in plan.bindings.iter() {
            bytes.push(b.kind as u8);
            bytes.extend(b.id.to_le_bytes());
        }
        push("inert",0,&bytes,&[authored_inert(&plan) as u8]);
    }
    for names in [vec![],vec!["-D"],vec!["-D","-Xcc","-framework","a b","-F","x"],vec!["","-D","","-D","A","-D","A"]]{
        let args=strings(&names);
        push("swift",args.len() as u32,args.join("\0").as_bytes(),swift_flag_selection(&args).as_bytes());
    }
    for name in ["CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS","CARGO_PROFILE_RELEASE_OPT_LEVEL","CARGO_TARGET_AARCH64_APPLE_IOS_SIM_LINKER","CC","CFLAGS","LDFLAGS","ICU4X_DATA_DIR","SDKROOT","DEVELOPER_DIR","RUSTUP_TOOLCHAIN","CARGO_TARGET_DIR","CARGO_BUILD_JOBS","CARGO_BUILD_TARGET_DIR","CARGO_INCREMENTAL","RUSTC","RUSTFLAGS","DYLD_LIBRARY_PATH","AR","CXX","CARGO_HOME","RUSTC_BOOTSTRAP",""]{
        push("env",0,name.as_bytes(),&[prebuilt_build_environment(name.as_ref()) as u8]);
    }
    for file in ["apple/transport/tests/bridge.rs","apple/transport/tests/other.rs","Cargo.toml","Cargo.lock","apple/tool/tests/accessibility/InertWitness.swift","apple/tool/tests/images/MixedChecks.swift","apple/tool/tests/images/Test.swift","input0.rs","x/tests/x","tests","x/benches/x","target/a","a_tests.rs","readme.md","teststuff/x","src/targets/b","apple/images/src/lib.rs","toolchain/device/release.toml","toolchain/device/remap-rustc","layout/api/src/lib.rs"] {
        let flag=std::cell::Cell::new(false);
        hash_files(&mut Sha256::new(),Path::new(""),file,|_| {flag.set(true);Ok(vec![])}).unwrap();
        push("file",0,file.as_bytes(),&[flag.get() as u8]);
    }
    for files in ["","b\0a\0b\0","apple/transport/tests/bridge.rs\0apple/transport/tests/other.rs\0","Cargo.toml\0Cargo.lock\0"]{
        let mut hash=Sha256::new();
        hash_files(&mut hash,Path::new(""),files,|p|Ok(p.as_os_str().as_encoded_bytes().to_vec())).unwrap();
        push("files",0,files.as_bytes(),format!("{:x}",hash.finalize()).as_bytes());
    }
    for n in [0,1,55,56,63,64,65,128] {
        let b=(0..n).map(|x|x as u8).collect::<Vec<_>>();
        push("digest",0,&b,digest(&b).as_bytes());
    }
    #[path="REPLACE_STAGES"]
    mod warm;
    let stages=["bundle assembly","simulator boot","install","launch","first scene","compile"];
    for mask in 0..64u32 {
        let names=stages.iter().enumerate().filter_map(|(i,s)| ((mask>>i)&1!=0).then_some(*s)).collect::<Vec<_>>();
        let values=names.iter().map(|s|serde_json::json!({"name":s})).collect::<Vec<_>>();
        let answers=warm::warm_failures(&values);
        push("warm",0,names.join("\0").as_bytes(),answers.join("\n").as_bytes());
    }
}
