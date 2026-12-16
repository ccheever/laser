use crate::hex;
use std::path::PathBuf;
include!(concat!(env!("S"), "/store/libraries.rs"));
pub fn vectors() {
    use exact_gpu_manifest::{MetalMathMode, MetalTarget};
    let root = PathBuf::from(env!("S")).join("instruments");
    let env = |key: &str| {
        Some(
            if key == "EXACT_METAL_TOOLCHAIN" {
                root.clone()
            } else {
                root.join("calls")
            }
            .into_os_string(),
        )
    };
    let (_, libs) = crate::compiler::compile_in(
        &["source".into()],
        MetalTarget::MacOs,
        MetalMathMode::Safe,
        &env,
    )
    .unwrap();
    println!("payload {}", hex(&libs[0]));
}
pub fn run(n: usize) {
    let mut session = host::Session::new(2).unwrap();
    let mut seed = 7151301u32;
    for i in 0..n {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        session.restart();
        session.create(0).unwrap();
        session.create(1).unwrap();
        let mut bytes = Vec::new();
        for j in 0..(seed >> 13) % 10 {
            bytes.extend(seed.rotate_left(j).to_le_bytes());
        }
        if i % 5 == 0 {
            bytes.extend(b"\r\n");
        }
        if i % 3 == 0 {
            bytes.push((i / 3) as u8);
        }
        let mid = seed as usize % (bytes.len() + 1);
        assert!(session.gb_save(0, 0, &bytes[..mid], false, u32::MAX).unwrap());
        assert!(session.gb_save(0, 0, &bytes[mid..], true, u32::MAX).unwrap());
        assert_eq!(session.gb_size(0, 2).unwrap(), u64::MAX);
        assert!(session.gb_save(1, 1, &[], true, u32::MAX).unwrap());
        let mut actual = vec![0; session.gb_size(0, 2).unwrap() as usize];
        assert!(session.gb_load(0, 2, 0, &mut actual[..mid]).unwrap());
        assert!(
            session
                .gb_load(0, 2, mid as u32, &mut actual[mid..])
                .unwrap()
        );
        assert_eq!(bytes, actual, "{i} {mid}");
        let mut text = vec![0; 3 * bytes.len()];
        let used = crate::ffi::gb_output(0, &[], &[], &[], &bytes, &mut text).unwrap();
        let rust = String::from_utf8_lossy(&bytes);
        assert_eq!(&text[..used as usize], rust.as_bytes(), "{bytes:?}");
        let line = rust.lines().next().map_or(u32::MAX, |s| s.len() as u32);
        assert_eq!(
            crate::ffi::gb_version(rust.as_bytes()).unwrap(),
            line,
            "{bytes:?}"
        );
    }
    println!("pending_libraries {n}\ncompiler_output {n}\ncompiler_version {n}");
}
