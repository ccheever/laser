use exact_module_receipts::*;
const ROUNDS: usize = 100000;
fn once(laser: bool) -> bool {
    let pin = ExternalPackagePin {
        package_id: "acme-map-view".into(),
        source_registry: "npm".into(),
        pinned_sha256: "a".repeat(64),
        publisher_signature: None,
    };
    let actual = "a".repeat(64);
    if laser {
        k::rc_pin(pin.pinned_sha256.as_bytes(), actual.as_bytes()).unwrap() == 0
    } else {
        verify_decentralized_digest_pin(&pin, &actual).is_ok()
    }
}
