include!("common.rs");
mod k {
    include!(env!("K_ABI"));
}
fn main() {
    let s = "Add IP address: café?✨/192.0.2.1&-._~".repeat(8);
    compare(
        "encoded",
        5000,
        || panel_monitor::flipper::encoded(black_box(&s)),
        || {
            let bytes = black_box(s.as_bytes());
            let mut buf = vec![0; 3 * bytes.len()];
            let n = k::panel_encode(bytes, &mut buf).unwrap();
            buf.truncate(n.try_into().unwrap());
            String::from_utf8(buf).unwrap()
        },
    );
}
