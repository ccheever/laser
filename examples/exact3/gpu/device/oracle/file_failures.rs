use std::{fs, path::Path, process::Command};
include!(concat!(env!("S"), "/abi/device.rs"));

fn main() {
    let root = Path::new(env!("S")).join("file-trace");
    let ring = root.join("ring");
    let files = [
        "frame-schema.mjs",
        "reply-schema.mjs",
        "tests/frame-cases.hex",
    ];
    fs::create_dir_all(root.join("device")).unwrap();
    // Give each producer the same host completion for the generator.
    for stop in 1..=5 {
        let mut reference = Vec::new();
        for rust in [true, false] {
            if ring.exists() {
                fs::remove_dir_all(&ring).unwrap();
            }
            fs::create_dir_all(ring.join("tests")).unwrap();
            if stop <= 3 {
                fs::create_dir(ring.join(files[stop - 1])).unwrap();
            }
            fs::write(
                root.join("device/generate-reader.mjs"),
                if stop == 4 {
                    "process.exit(1)"
                } else {
                    "process.exit(0)"
                },
            )
            .unwrap();
            if rust {
                let output = Command::new(concat!(env!("S"), "/stock-frames"))
                    .output()
                    .unwrap();
                assert_eq!(output.status.success(), stop == 5);
                if stop != 5 {
                    assert!(String::from_utf8_lossy(&output.stderr).contains("panicked"));
                }
            } else {
                let mut state = [0];
                let mut request = ffi::gd_files(&mut state, 0).unwrap();
                while (1..=4).contains(&request) {
                    let mut name = [0; 80];
                    let n = ffi::gd_file_name(request, &mut name).unwrap();
                    let path = ring.join(std::str::from_utf8(&name[..n as usize]).unwrap());
                    let ok = if request == 4 {
                        Command::new("bun").arg(path).status().unwrap().success()
                    } else {
                        let mut out = vec![0; 200000];
                        let n = ffi::gd_file_bytes(
                            &mut vec![0; 4096],
                            &mut vec![0; 4096],
                            &mut out,
                            request,
                        )
                        .unwrap();
                        fs::write(path, &out[..n as usize]).is_ok()
                    };
                    request = ffi::gd_files(&mut state, if ok { 1 } else { 2 }).unwrap();
                }
                assert_eq!(request, if stop == 5 { 5 } else { 6 });
            }
            let trace = files.map(|name| fs::read(ring.join(name)).ok());
            if rust {
                reference = trace.to_vec()
            } else {
                assert_eq!(trace.as_slice(), reference);
            }
        }
    }
    println!("5 matched file traces");
}
