// Feed raw JSON directly to the derived visitors so duplicate keys survive.
use api::*;
use serde_json::json;

fn case(op: &str, input: &str, answer: &str) {
    println!("{}", json!([op, input, answer]));
}

pub fn vectors() {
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
