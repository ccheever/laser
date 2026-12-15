use exact_macos::MacosAppConfig;
include!("names.rs");
include!("emit.rs");
include!("links.rs");
include!("private.rs");
include!("config_cases.rs");
include!("extra.rs");

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    links();
    config_cases();
    permission_cases();
    stock::collect();
    emit_cases(&mut std::fs::File::create("emit.tsv").unwrap());
    for slug in names(Path::new(&dir)) {
        let config = MacosAppConfig::defaults_for(&slug);
        println!("{}\t{}", hex(slug.as_bytes()), hex(config.executable_name().as_bytes()));
    }
}
