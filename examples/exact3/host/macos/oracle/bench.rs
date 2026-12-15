use std::hint::black_box;
use std::time::Instant;
include!("names.rs");
include!("stock.rs");
#[allow(unused_imports)]
mod k {
    include!("abi/mac.rs");
}

fn laser(cfg: &MacosAppConfig) -> String {
    let mut buf = vec![0; cfg.name.len().max(8)];
    let n = k::mac_executable(cfg.name.as_bytes(), &mut buf).unwrap();
    buf.truncate(usize::try_from(n).unwrap());
    String::from_utf8(buf).unwrap()
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let inputs: Vec<_> = names(Path::new(&args[1]))
        .into_iter()
        .map(|name| MacosAppConfig { name })
        .collect();
    let mut seed = 1252u32;
    if args[2] == "verify" {
        for cfg in &inputs {
            assert_eq!(cfg.executable_name(), laser(cfg));
        }
        let mut compared=0;
        for i in 0..1_000_000 {
            let mut name = String::new();
            for _ in 0..(i % 45) {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let c = if seed & 3 == 0 { seed % 0x110000 } else { seed >> 25 };
                name.push(char::from_u32(c).unwrap_or('\u{fffd}'));
            }
            let cfg = MacosAppConfig { name };
            assert_eq!(cfg.executable_name(), laser(&cfg), "{:?}", cfg.name);
            compared+=1;
        }
        println!("{compared}");
        return;
    }
    let f = if args[2] == "K" { laser } else { MacosAppConfig::executable_name };
    let start = Instant::now();
    let mut bytes = 0usize;
    for _ in 0..5000 {
        for cfg in &inputs {
            bytes += black_box(f(black_box(cfg))).len();
        }
    }
    println!("{} {} {}", inputs.len() * 5000, bytes, start.elapsed().as_nanos());
}
