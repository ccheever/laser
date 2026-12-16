// Feed raw JSON directly to the derived visitors so duplicate keys survive.
use api::*;
use serde_json::json;

fn case(op: &str, input: &str, answer: &str) {
    println!("{}", json!([op, input, answer]));
}

pub fn vectors() {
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
