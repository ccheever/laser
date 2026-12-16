// Feed raw JSON directly to the derived visitors so duplicate keys survive.
use api::*;
use serde_json::json;

fn case(op: &str, input: &str, answer: &str) {
    println!("{}", json!([op, input, answer]));
}

pub fn vectors() {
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
