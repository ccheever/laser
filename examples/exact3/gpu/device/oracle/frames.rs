use exact_gpu_device::*;
include!(concat!(env!("S"), "/abi/device.rs"));
fn main() {
    let mut dst = vec![0; 200000];
    for (name, expected) in [
        ("frame-schema.mjs", frame_schema()),
        ("reply-schema.mjs", reply_schema()),
        ("tests/frame-cases.hex", frame_corpus()),
    ] {
        let n = if name.starts_with("tests") {
            ffi::gd_corpus(&mut vec![0; 32768], &mut vec![0; 32768], &mut dst).unwrap()
        } else {
            ffi::gd_schema(&mut dst, name.starts_with("reply")).unwrap()
        };
        let got = &dst[..n as usize];
        if expected.as_bytes() != got {
            let at = expected
                .as_bytes()
                .iter()
                .zip(got)
                .position(|(a, b)| a != b)
                .unwrap_or(n as usize);
            panic!(
                "{name} at {at}, len {n}: {:?}",
                String::from_utf8_lossy(&got[at.saturating_sub(30)..got.len().min(at + 30)])
            );
        }
        let pinned = std::fs::read(format!("{}/../ring/{name}", env!("R"))).unwrap();
        assert_eq!(got, pinned);
        assert_ne!(got, &pinned[1..]);
        let path = format!("{}/ring/{name}", env!("S"));
        std::fs::create_dir_all(std::path::Path::new(&path).parent().unwrap()).unwrap();
        std::fs::write(path, got).unwrap();
        println!("{name}: {n} bytes");
    }
}
