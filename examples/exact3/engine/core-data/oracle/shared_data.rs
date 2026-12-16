use exact_core_data::{
    host_facts::HostFacts,
    kept::{KeptEntry, KeptImage},
};
use exact_plan::{builder::PlanBuilder, TypeKind, Value};

fn literal(bytes: &[u8]) -> String {
    let body: String = bytes.iter().map(|byte| format!("\\x{byte:02x}")).collect();
    format!("b\"{body}\"")
}

fn main() {
    let mut b = PlanBuilder::new(0, 0);
    let ty = b.primitive(TypeKind::Number);
    let source = b.source("load", &[], ty);
    b.fetch(source, "GET", "/foo", "", &[], &[], "", "", "");
    let row = b.resource("feed", "load", &[], ty, None);
    b.set_resource_keep(row);
    let mut image = KeptImage::for_account("A".into());
    image.entries.insert(
        "feed".into(),
        KeptEntry {
            key: [36; 32],
            value: Value::Number(-0.),
            etag: Some(" tag ".into()),
            last_modified: Some("now".into()),
        },
    );
    let wire = image.encode();
    let decoded = KeptImage::decode_for_account(b.plan(), &wire, Some("A")).unwrap();
    let (name, entry) = decoded.entries.first_key_value().unwrap();
    let f = HostFacts::default();
    println!("pub fn test_cd_shared_rust() -> bool:");
    println!("\treturn shared_boot(locale: {}, zone: {}, stream: {}, s: {}, name: {}, key: {}, value: {}, tag: {}, modified: {})",
        literal(f.locale.as_bytes()), literal(f.time_zone.as_bytes()), literal(f.delivery.stream.as_bytes()),
        literal(&wire), literal(name.as_bytes()), literal(&entry.key), literal(&entry.value.to_bytes()),
        literal(entry.etag.as_ref().unwrap().as_bytes()), literal(entry.last_modified.as_ref().unwrap().as_bytes()));
}
