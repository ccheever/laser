mod handoff;
use exact_delivery::Error;
type Result<T,E=Error>=std::result::Result<T,E>;
mod lifecycle;
mod startup;
mod files;
mod boot_bytes;
include!(env!("MAX_BOOT"));
mod manifest;
mod faults;
mod assets;
mod host;
mod trust;
mod collection;
#[path="boot.rs"] mod boot_oracle;
include!(env!("STORE_TYPES"));
mod store;
#[allow(dead_code)]
mod common { include!(env!("COMMON")); }
#[path="record.rs"] mod record_oracle;
mod transfer;
mod packet { include!("adapter/packet.rs"); }
mod evolution;
use std::fmt::Write as _;
use std::fs;

fn literal(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for &byte in bytes {
        match byte {
            b' '..=b'!' | b'#'..=b'[' | b']'..=b'~' => s.push(byte as char),
            _ => write!(s, "\\x{byte:02x}").unwrap(),
        }
    }
    s + "\""
}

fn sha_vectors() {
    for data in [b"".as_slice(), b"abc", &[b'a';64], &[b'a';200]] {
        let digest=exact_trust::sha256_bytes(data);
        for split in (0..=data.len()).step_by(64) {
            println!("del_expect_sha(data: {},digest: {},split: {split})",literal(data),literal(&digest));
        }
    }
}

fn tags() {
    let source = fs::read_to_string("delivery/tests/faults.rs").unwrap();
    let mut keys: Vec<String> = source.split("validate_telemetry_tag_key(\"").skip(1)
        .map(|s| s.split_once('"').unwrap().0.to_owned()).collect();
    assert_eq!(keys.len(), 3);
    let mut seed = 41u32;
    keys.extend(["", "İP", "πUSER_ID", "zipcode", "ip", "_i_p"].map(str::to_string));
    for term in ["email","phone","token","secret","password","cookie","ip","user_id"] {
        for _ in 0..3 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            keys.push(format!("{seed}{}_field", term.to_ascii_uppercase()));
        }
    }
    for key in keys {
        let ok = exact_delivery::validate_telemetry_tag_key(&key).is_ok();
        println!("del_tag({})=={ok}", literal(key.as_bytes()));
    }
}

fn main() {
    match std::env::args().nth(1).unwrap().as_str() {
        "faults" => {tags(); faults::replay()},
        "record" => record_oracle::replay(),
        "host" => host::replay(),
        "assets" => assets::replay(),
        "manifest" => manifest::replay(),
        "files" => files::replay(),
        "handoff" => handoff::replay(),
        "lifecycle" => lifecycle::replay(),
        "startup" => startup::replay(),
        "boot_bytes" => boot_bytes::replay(),
        "trust" => {trust::replay(); sha_vectors()},
        "signature" => trust::signatures(),
        "collection" => {collection::replay();collection::directory()},
        "boot" => boot_oracle::replay(),
        "store" => store::replay(),
        "transfer" => {transfer::replay(); sha_vectors()},
        "evolution" => evolution::replay(),
        _ => panic!(),
    }
}
