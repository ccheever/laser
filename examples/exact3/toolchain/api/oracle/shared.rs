// Feed raw JSON directly to the derived visitors so duplicate keys survive.
use api::*;
use serde_json::json;

fn case(op: &str, input: &str, answer: &str) {
    println!("{}", json!([op, input, answer]));
}

pub fn vectors() {
    results();
    manifests();
    names_and_refusals();
    let head = ReleaseHead {
        sequence: u64::MAX, signed_at: 17, target: Target::LinuxX64.tag().into(),
        commit: "a".repeat(40), record_sha256: "1".repeat(64),
        core_sha256: "e".repeat(64), signature: "a9".repeat(64),
    };
    let bytes = serde_json::to_string(&head).unwrap();
    let seq = json!([head.sequence, head.signed_at, head.target, head.commit,
                     head.record_sha256, head.core_sha256, head.signature]).to_string();
    for input in [&bytes, &seq] {
        let row: ReleaseHead = serde_json::from_str(input).unwrap();
        case("head", input, &serde_json::to_string(&row).unwrap());
    }
    case("message", &bytes, &format!("exact-toolchain-head-v2\n{}\n{}\n{}\n{}\n{}\n{}\n",
         head.sequence, head.signed_at, head.target, head.commit, head.record_sha256, head.core_sha256));
}

fn names_and_refusals() {
    for remedy in [None, Some(""), Some("fix \"it\"\n")] {
        let reason = "a\0\t\r\n\\\"' café\u{301}\u{2028}\u{1e6c0}";
        let e = match remedy {
            None => Refusal::new("e",reason),
            Some(r) => Refusal::with_remedy("e",reason,r),
        };
        let t=json!([e.code,e.reason,e.remedy]).to_string();
        case("display",&t,&e.to_string());
        case("debug",&t,&format!("{e:?}"));
    }
    let tags: Vec<_> = Target::ALL.into_iter().map(ArtifactTarget::Host)
        .chain([ArtifactTarget::IosArm64,ArtifactTarget::IosSimArm64,ArtifactTarget::AndroidArm64,ArtifactTarget::Any]).collect();
    for tag in &tags {
        case("tag",tag.tag(),tag.tag());
    }
    for name in ["core","javascript","browser","web-motion","web-bake","ios-host","ios-dev-host",
                 "ios-sim-host","android-host","game-engine","managed-rust","debug-symbols"] {
        let c=Component::from_part_name(name).unwrap();
        let mut bits=String::new();
        for t in &tags {
            bits.push(if c.validate_pack_target(t.tag()).is_ok() {'1'} else {'0'});
            for h in Target::ALL {
                bits.push(if c.accepts_host_target(t.tag(),h.tag()).is_ok() {'1'} else {'0'});
            }
        }
        case("component",name,&format!("{c:?}{bits}"));
    }
}

fn manifests() {
    let file=r#"{"sha256":"file","bytes":18446744073709551615,"executable":true}"#;
    let part=r#"{"sha256":"part","archive_bytes":4294967297}"#;
    let bytes=format!(r#"{{"files":{{"z":{file},"a":[ "a1",2,false],"z":{file}}},"target":"any","version":2,"commit":"c","parts":{{"ios-host":{part},"browser":["b",1]}},"component":"core"}}"#);
    for input in [
        bytes.clone(),
        "".into(),
        " {".into(),
        "{\"version\"".into(),
        "{\"version\":".into(),
        "{\"version\":42".into(),
        "{\"version\":42,}".into(),
        "{\"version\" 1}".into(),
        "{version:2}".into(),
        "{\"version\":1 \"files\":{}}".into(),
        "{\"version\":01}".into(),
        "{\"version\":-}".into(),
        "{\"version\":1.}".into(),
        "{\"version\":1e}".into(),
        "{\"version\":truX}".into(),
        "{\"version\":tru".into(),
        "{\"version\":x}".into(),
        "{\"version\":}".into(),
        "{\"commit\":\"x".into(),
        "{\"commit\":\"\\g\"}".into(),
        "{\"commit\":\"\\u0z00\"}".into(),
        "{\"commit\":\"\\uDE00\"}".into(),
        "{\"commit\":\"\\uD800\"}".into(),
        "{\"commit\":\"x\ty\"}".into(),
        "[1,]".into(),
        "[1 2]".into(),
        "[1".into(),
        "[1,".into(),
        "[1,\"\",\"\",{},\"core\",{},1234]".into(),
        "[1,\"\",\"\",{},\"core\",{}]  x".into(),
        "{\"component\": {\"core\":true}}".into(),
        "{\"component\": {\"core\":null,\"core\":null}}".into(),
        "{\"component\": {}}".into(),
        "{\"component\":false}".into(),
        "{\"component\": {\"test\":true}}".into(),
        "{\"version\":-0}".into(),
        "{\"version\":1e500}".into(),
        "{\"version\":1.01}".into(),
        "{\"version\":3,\"version\":}".into(),
        "{\"files\":{\"a\":[ \"a1\",2,false,12]}}".into(),
        "{\"commit\":\"\\uD800\\u1234\"}".into(),
        "{\"commit\":\"\\u0".into(),
        "{\"commit\":\"\\".into(),
        "{\"version\":1,".into(),
        "[".into(),
        "{\"version\":1e".into(),
        "{\"version\":1.".into(),
        "{\"version\":-".into(),
        "{\"component\":[]}".into(),
        "{\"files\":{\"a\":{".into(),

        r#"[2,"c","any",{},"core",{}]"#.into(),
        r#"{}"#.into(), r#"{"version":1,"version":2}"#.into(),
        "{\n \"version\":2,\n \"versi\\u006fn\":3}".into(),
        r#"{"extra":42}"#.into(),r#"{"target":5}"#.into(),
        r#"{"version":4294967296}"#.into(),r#"{"version":-1}"#.into(),
        r#"{"files":[]}"#.into(), r#"{"component":"unknown"}"#.into(),
        r#"{"files":{"x":{"sha256":"a","sha256":"b"}}}"#.into(),
        r#"{"files":{"x":{"sha256":"a"}}}"#.into(),
        r#"{"parts":{"browser":{"archive_bytes":1,"archive_bytes":0}}}"#.into(),
        r#"{"parts":{"x":{"extra":0}}}"#.into(),
        r#"{"files":{"x":{"executable":0}}}"#.into(),
        r#"{"files":{"x":{"bytes":"xx"}}}"#.into(),
        r#"{"files":{"x":{"bytes":18446744073709551616}}}"#.into(),
        r#"{"files":{"x":{"bytes":null}}}"#.into(),
        r#"{"component": {"core":null}}"#.into(),
        r#"{"commit":false}"#.into(),r#"{"commit":[]}"#.into(),
        r#"{"component":"web-motion"}"#.into(),
        r#"{"files":{"x":{"bytes":1,"x":null}}}"#.into(),
        r#"{"files":{"x":[]}}"#.into(), r#"{"version":2,"files":{"x":1}}"#.into(),
        r#"{"parts":{"x":null}}"#.into(),
        r#"{"parts":{},"files":{},"version":2,"target":"any","commit":"c","component":{"core":null}}"#.into(),
        r#"{"version":0,"files":{},"target":"","parts":{},"commit":"","component":"android-host"}"#.into(),
    ] {
        match serde_json::from_str::<Manifest>(&input) {
            Ok(m)=>case("manifest",&input,&serde_json::to_string(&m).unwrap()),
            Err(e)=>case("error",&input,&e.to_string()),
        }
    }
}

fn results() {
    use api::cohort::*;
    let packed=Packed{hash:"h".into(),raw_bytes:u64::MAX,archive_bytes:5,
        files:[("z".into(),(u64::MAX,2)),("a".into(),(7,3))].into()};
    case("packed", "h", &serde_json::to_string(&packed).unwrap());
    for bytes in [0,u64::MAX] {
        let v=Installed{directory:"a/\"b".into(),fetched_bytes:bytes};
        case("installed",&bytes.to_string(),&serde_json::to_string(&v).unwrap());
    }
    let mut row=CatalogReleasePin{sequence:u64::MAX,signed_at:17,commit:"a".into(),version:None,
        status:CatalogReleaseStatus::Active,record_sha256:"record".into(),core_sha256:"core".into(),
        core_bytes:4294967296,parts:Default::default()};
    case("catalog","active",&serde_json::to_string(&row).unwrap());
    row.status=CatalogReleaseStatus::Withdrawn;
    row.version=Some("v".into());
    for (name,n) in [("z",u64::MAX),("a",5)] {
        row.parts.insert(name.into(),CatalogPartPin{sha256:name.into(),archive_bytes:n});
    }
    case("catalog","withdrawn",&serde_json::to_string(&row).unwrap());
    for release in [true,false] {
        let mode=HostBuildMode::LocalAndroidSdk;
        let result=json!({"target":"android","release":release,"profile":"direct","build_mode":mode,
            "bundle":"dir/app.apk","signing":"local-test","permits_native_code_ota":DistributionProfile::Direct.permits_native_code_ota(),
            "privacy_manifest":null,"symbol_archive":null});
        case("android",if release {"1"} else {"0"},&result.to_string());
    }
    for input in [r#"{"signed_at":18446744073709551615,"head_sha256":"a\"\\","sequence":0}"#,
                  r#"[18446744073709551615,"🌍",7]"#,r#"{"sequence":1,"sequence":2,"signed_at":1,"head_sha256":"s"}"#,
                  r#"[18446744073709551616,"x",5]"#, r#"[1,"",0,null]"#,r#"[1,"s",-1]"#, r#"[1,null,2]"#] {
        let answer=serde_json::from_str::<ReleaseReceipt>(input).ok().map(|r| serde_json::to_string(&r).unwrap());
        case("receipt",input,answer.as_deref().unwrap_or(""));
    }
}
