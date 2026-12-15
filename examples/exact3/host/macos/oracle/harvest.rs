use exact_macos::MacosAppConfig;
include!("names.rs");

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    for slug in names(Path::new(&dir)) {
        let config = MacosAppConfig::defaults_for(&slug);
        println!("{}\t{}", hex(slug.as_bytes()), hex(config.executable_name().as_bytes()));
    }
}
