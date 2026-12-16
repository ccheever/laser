// Only translate the K manifest to the crate's module syntax. All eight
// projections are emitted so Cargo can select the active configuration.
include!(env!("TUI_ABI"));

fn main() {
    for bits in 0..8 {
        let unix = bits & 1 != 0;
        let dev = bits & 2 != 0;
        let builder = bits & 4 != 0;
        let n = ffi::tui_facade(unix, dev, builder, &mut []).unwrap();
        let mut bytes = vec![0; n as usize];
        assert_eq!(ffi::tui_facade(unix, dev, builder, &mut bytes).unwrap(), n);
        let cfg = ["unix", "feature = \"dev-reload\"", "feature = \"builder\""]
            .iter()
            .zip([unix, dev, builder])
            .map(|(key, enabled)| {
                if enabled {
                    key.to_string()
                } else {
                    format!("not({key})")
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        let manifest = String::from_utf8(bytes).unwrap();
        eprintln!("{bits} {manifest:?}");
        for entry in manifest.lines() {
            let item = match &entry[..1] {
                "+" => format!("pub mod {}", &entry[1..]),
                "-" => format!("mod {}", &entry[1..]),
                "=" => format!("pub use {}", entry[1..].replace('/', "::")),
                _ => unreachable!(),
            };
            println!("#[cfg(all({cfg}))]\n{item};");
        }
    }
}
