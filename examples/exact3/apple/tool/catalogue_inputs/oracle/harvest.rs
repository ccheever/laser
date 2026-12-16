
#[cfg(test)]
#[test]
fn at_ci_reference() {
    use super::super::{archive_recipes, catalogue_flags, push_rustflags, rust_archive_args, rust_archive_in};
    use serde_json::json;
    use std::io::Write;
    let mut output=fs::File::create(std::env::var_os("AT_CI_VECTORS").unwrap()).unwrap();
    let mut emit=|v:serde_json::Value| writeln!(output,"{v}").unwrap();
    for sim in [false,true] {
        emit(json!(["target",sim,target(sim)]));
        let rows=archive_recipes(sim);
        for (i,row) in rows.iter().enumerate(){
            emit(json!(["recipe",sim,i,row]));
        }
        emit(json!(["recipe",sim,rows.len(),Vec::<String>::new()]));
    }
    for (t,d,p) in [("","",""),("aarch64-apple-darwin","tmp/site space","probe"),("ios","rust-native","exact-apple-images"),
                   ("t\0u","d","p"),("t","d\0","p"),("t","d","\0")] {
        emit(json!(["archive",50,t,d,p,rust_archive_in(t,d,p)]));
        emit(json!(["archive",51,t,d,p,rust_archive_args(t,d,p)]));
    }
    for n in ["","rust","rust-admission","rust-native","rust-typography","rust-vector","rust-vectors","rust-vectors-other",
              "rust-vectors-admission","rust-vectors-native","rust-vectors-typography","-images","rust-native-images"] {
        for name in [n.to_string(),format!("{n}-images")] {
            for images in [false,true] {
                let mut flags=Vec::new();
                catalogue_flags(&mut flags,&name,images);
                let mut args=Vec::new();
                push_rustflags(&mut args,&flags);
                emit(json!(["flags",name,images,flags,args]));
            }
        }
    }
    for name in ["ICU4X_DATA_DIR","LIBC_BUILD_VERBOSE","RUSTC_BOOTSTRAP","RUST_LIBC_UNSTABLE_FREEBSD_VERSION","RUSTC","CC","CARGO_INCREMENTAL","CARGO_TARGET_DIR","CARGO_BUILD_JOBS","CARGO_BUILD_TARGET_DIR","CARGO_TARGET_A_LINKER","RUSTC_WRAPPER","RUSTC_WORKSPACE_WRAPPER","CARGO_BUILD_RUSTC_WRAPPER","CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER","CARGO_BUILD_RUSTC","CARGO_BUILD_BUILD_DIR","RUSTFLAGS","PATH","CC_X","AR","CXX",""] {
        for value in ["", "@flags","-Cprofile-use=x"] {
            emit(json!(["env",name,value,declared_build_environment(name),build_environment(OsStr::new(name)),environment_bypass(OsStr::new(name),OsStr::new(value),[Path::new("/sdk"),Path::new("/rust")])]));
        }
    }
    for input in [vec![],vec!["--config","build.build-dir=out"],vec!["--config=build.build-dir=out"],vec!["--","--config","build.build-dir=out"],vec!["@a"],vec!["@"],vec!["x@y"],vec!["--cfg=\u{2003}@f"],vec!["profile-use","@file"],vec!["profile-instr-use"],vec!["profile-instr-generate"],vec!["profile-generate"],vec!["profile-sample-use"],vec!["auto-profile"],vec!["sample-profile"],vec!["llvm-profdata"],vec!["--config=build.build-dir=x","profile-use"]] {
        let args=strings(&input);
        emit(json!(["bypass",args,recipe_bypass(&args)]));
    }
    for name in ["exact-apple-session","exact-apple-inputs","exact-apple-shown","exact-apple-transport","exact-apple-images","exact-apple-images-shown","exact-apple-vectors","exact-core-plan","exact-image-api","exact-schema","contract-lower","exact-scene","exact-scene-images","contract",""] {
        emit(json!(["sources",name,declared_sources(name)]));
    }
    for args in [vec![],vec![""],vec!["ab","c"],vec!["a","bc"],vec!["--config","foo\tbar","é"]] {
        emit(json!(["key",args,archive_key(&[1;32],&[2;32],&strings(&args))]));
    }
    for s in [b" \t\n" as &[u8], b" a b ", b"\xc2\xa0hi\xff\xfe \xe2\x80\x83",b"\xf0\x90",b"\xed\xa0\x80",b""] {
        emit(json!(["output",s,String::from_utf8_lossy(s).trim()]));
    }
    for (program,args) in [("/usr/bin/false",strings(&["a","b"])),("/nonexistent-ci-program",vec![])] {
        let error=run_recipe_command(&root(),Command::new(program),program,&args).unwrap_err();
        match error {
            Failure::Environment(msg)=>emit(json!(["command",1,program,args,io::Error::from_raw_os_error(2).to_string(),msg])),
            Failure::Internal(msg)=>emit(json!(["command",2,program,args,std::process::Command::new(program).output().unwrap().status.to_string(),msg])),
            _=>panic!(),
        }
    }
    for (i,value) in [RELEASE_CONFIG,REMAP_WRAPPER,LOADER].iter().enumerate(){emit(json!(["literal",i,value]));}
    for jobs in [None,Some(0),Some(3),Some(10),Some(usize::MAX)] {
        let command=recipe_runner::cargo(jobs);
        let value=command.get_envs().find(|(n,_)|*n=="CARGO_BUILD_JOBS").map(|(_,v)|v.unwrap().to_str().unwrap());
        emit(json!(["cargo",jobs,value]));
    }
}

#[cfg(test)]
#[test]
fn at_ci_more_reference() {
    use std::io::Write;
    use serde_json::json;
    let mut output=fs::File::create(std::env::var_os("AT_CI_MORE").unwrap()).unwrap();
    let mut emit=|v:serde_json::Value| writeln!(output,"{v}").unwrap();
    let mut inputs=Inputs::fixture("pkg","device",&[]);
    inputs.common=[3;32];
    inputs.packages.get_mut("pkg").unwrap().hash=[4;32];
    inputs.targets.get_mut("device").unwrap().0=[5;32];
    for bypass in [None,Some("skip")] {
        inputs.bypass=bypass;
        for args in [vec![],strings(&["","--release","/tmp/app"])]{
            emit(json!(["composite",bypass.is_some(),args,inputs.key("pkg","device",&args)]));
        }
    }
    let home=PathBuf::from(std::env::var_os("HOME").unwrap()).join("lib");
    let dir="/work/target/hourly/prebuilt-artifacts/debug/deps";
    for mut paths in [
        vec![dir,""],vec![dir,"/caller"],vec!["/caller",""],vec![dir,"/caller",dir,"/caller2"],
        vec!["/work/target-other","/work/target","target/a","/override","/override/tool","/work"],
        vec!["/a","/usr/local/lib","/usr/lib"],vec!["",""],vec!["/a","/work//target/./lib"],
        vec!["/lib","/home/lib","/usr/local/lib","/usr/lib"],vec!["/home/lib","/usr/local/lib","/usr/lib"],
    ]{
        let inputs=paths.clone();
        for s in &mut paths { if *s=="/home/lib"{*s=home.to_str().unwrap()} }
        let value=std::env::join_paths(paths).unwrap();
        let rows=loader_paths(Path::new("/work"),Some(Path::new("/override")),&value,Some(Dispatcher{
            target:"/work/target".into(),executable:Some(Path::new(dir).join("catalogue-test")),
        }));
        emit(json!(["loader",inputs,rows]));
    }
}

#[cfg(test)]
#[test]
fn at_ci_scope_reference() {
    use std::io::Write;
    let mut output=fs::File::create(std::env::var_os("AT_CI_SCOPE").unwrap()).unwrap();
    let rows=["apple","apple/src/one.rs","apple/src/two.rs","apple/nested","kernel","kernel/tests/one.rs","kernel/src","other"];
    let flags=[3,1,1,2,3,1,2,1];
    let filter=|bit|rows.iter().zip(flags).filter(|(_,n)|n&bit!=0).map(|(p,_)|PathBuf::from(p)).collect::<BTreeSet<_>>();
    let roots=filter(1);
    let owners=filter(2);
    for name in ["apple","apple/Cargo.toml","apple/link_table.rs","apple/src/one.rs","apple/src/main.rs","apple/src/two.rs","apple/src/tests/foo","apple/nested/mod.rs","apple/bar","apple/srcish","kernel/benches/test.rs","kernel/test.rs","kernel/foo_tests.rs","kernel/target/part","kernel/tests/one.rs","kernel/src/lib.rs","other","other/test.rs","missing","_tests.rs","kernel","kernel/a/./tests/foo"]{
        let selected=source_groups(name,&roots,&owners).map(|p|rows.iter().position(|x|Path::new(x)==p).unwrap()+1).collect::<Vec<_>>();
        writeln!(output,"{}",serde_json::json!(["scope",name,rows,flags,selected])).unwrap();
    }
}

#[cfg(test)]
#[test]
fn at_ci_config_reference(){
    use std::io::Write;
    let mut file=fs::File::create(std::env::var_os("AT_CI_CONFIG").unwrap()).unwrap();
    for text in ["","x","[build]","[build]\nrustc-wrapper='device/remap-rustc'",
        "build.rustflags=['--cfg','a']","build.rustflags=[]\nbuild.other=1",
        "build.rustflags=true\nother = false","build.rustflags=","build.rustflags = []",
        "build.rustflags=[]\nbuild.rustc-wrapper='device/remap-rustc'\n[profile.release]\nlto=true",
        "build.rustc-wrapper='other'","build.rustc-workspace-wrapper='x'",
        "build.build-dir='target'","include=[]","paths=['a']","env.VAR='1'","build=1",
        "build.rustc-wrapper='device/remap-rustc'\n[patch]","[build]\nother=2",
        "build.rustflags=[]\n[profile.dev]\nx=1","build.rustflags=[]\n# comment"]{
        let bypass=|release|config_bypass(text.as_bytes(),[Path::new("/sdk"),Path::new("/rust")],release);
        writeln!(file,"{}",serde_json::json!(["config",text,bypass(false),bypass(true),only_rustflags(text)])).unwrap();
    }
}
