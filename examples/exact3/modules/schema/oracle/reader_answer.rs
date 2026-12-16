// Isolate the two public readers. A helper such as pinned_declaration
// can use the same binding without executing the public method.
use exact_module_schema::{ModuleSchema,ProtocolSchema};
fn main() {
    let text="package_id = 'local/one'\nkind = 'app-local'\nslices = []\nproviders = []\n";
    let answer=match std::env::args().nth(1).as_deref() {
        Some("module_schema_from_toml")=>ModuleSchema::from_toml(text).unwrap().package_id,
        Some("protocol_schema_from_toml")=>ProtocolSchema::from_toml(text).unwrap().schema.package_id,
        _=>panic!("missing reader name"),
    };
    println!("{answer}");
}
