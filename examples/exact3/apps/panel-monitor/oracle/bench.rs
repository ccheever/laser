include!("common.rs");
mod k {
    include!(env!("K_ABI"));
}
fn encode(s: &str) -> String {
    let mut buf = vec![0; 3 * s.len()];
    let n = k::panel_encode(s.as_bytes(), &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    String::from_utf8(buf).unwrap()
}
// Same storage and UTF-8 boundary as the K entry, including final validation.
fn direct(bytes: &[u8]) -> String {
    const HEX: &[u8] = b"0123456789ABCDEF";
    std::str::from_utf8(bytes).unwrap();
    let mut buf = vec![0; 3 * bytes.len()];
    let mut pos = 0;
    for &b in bytes {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            buf[pos] = b;
            pos += 1;
        } else {
            buf[pos..pos + 3].copy_from_slice(&[
                37,
                HEX[(b >> 4) as usize],
                HEX[(b & 15) as usize],
            ]);
            pos += 3;
        }
    }
    buf.truncate(pos);
    String::from_utf8(buf).unwrap()
}
#[path = "adapter/lib.rs"]
mod port;
macro_rules! frame {
    ($app:ident) => {{
        let machine = $app::Machine {
            root: std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/machine"),
            history: Default::default(),
        };
        let plan = exact_plan::Plan::decode($app::PLAN).unwrap();
        let mut host =
            exact_linux::Host::boot(plan, "/", machine, (), $app::flipper::PANEL).unwrap();
        host.frame().unwrap().ppm()
    }};
}
fn main() {
    let s = "Add IP address: café?✨/192.0.2.1&-._~".repeat(8);
    compare(
        "encoded",
        5000,
        || panel_monitor::flipper::encoded(black_box(&s)),
        || encode(black_box(&s)),
    );
    compare(
        "direct",
        5000,
        || direct(black_box(s.as_bytes())),
        || encode(black_box(&s)),
    );

    compare("frame", 1, || frame!(panel_monitor), || frame!(port));
}
