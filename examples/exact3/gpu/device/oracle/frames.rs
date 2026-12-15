use exact_gpu_device::*;
include!(concat!(env!("S"), "/abi/device.rs"));
fn main() {
    let mut dst = vec![0; 200000];
    let mut state = [0];
    let mut op = ffi::gd_files(&mut state, 0).unwrap();
    for (name, expected) in [
        ("frame-schema.mjs", frame_schema()),
        ("reply-schema.mjs", reply_schema()),
        ("tests/frame-cases.hex", frame_corpus()),
    ] {
        let mut path = [0; 80];
        let len = ffi::gd_file_name(op, &mut path).unwrap();
        assert_eq!(&path[..len as usize], name.as_bytes());
        let n = ffi::gd_file_bytes(&mut vec![0; 32768], &mut vec![0; 32768], &mut dst, op).unwrap();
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
        op = ffi::gd_files(&mut state, 1).unwrap();
    }
    assert_eq!(op, 4);
    let mut path = [0; 80];
    let len = ffi::gd_file_name(op, &mut path).unwrap();
    let script = std::str::from_utf8(&path[..len as usize]).unwrap();
    let ok = std::process::Command::new("bun")
        .arg(format!("{}/../ring/{script}", env!("R")))
        .arg("--check")
        .status()
        .unwrap()
        .success();
    assert_eq!(
        ffi::gd_files(&mut state, if ok { 1 } else { 2 }).unwrap(),
        5
    );
}
