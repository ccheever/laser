use exact_gpu_manifest::{MetalMathMode, MetalTarget::*};
use std::{env, fs, io::Write, path::PathBuf};

// The oracle is also the recording tool at the platform boundary.
// No real SDK is needed to observe the Rust command line.
pub fn tool() -> bool {
    let name = PathBuf::from(env::args().next().unwrap());
    let tool = name.file_name().unwrap().to_str().unwrap();
    if !matches!(tool, "metal" | "metallib") {
        return false;
    }
    let args = env::args().skip(1).collect::<Vec<_>>();
    if PathBuf::from(env::var_os("SDKROOT").unwrap()).ends_with("compiler-reject") {
        std::io::stderr().write_all(b"bad \xff\xe2\x82").unwrap();
        std::process::exit(7);
    }
    let mut log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(env::var_os("SDKROOT").unwrap())
        .unwrap();
    writeln!(log, "{tool}\0{}", args.join("\0")).unwrap();
    if tool == "metallib" {
        fs::write(&args[2], b"test").unwrap();
    }
    println!("tool version\r\nother line");
    true
}

pub fn vectors() {
    let dir = PathBuf::from(env!("S")).join("instruments");
    fs::create_dir_all(&dir).unwrap();
    for tool in ["metal", "metallib"] {
        let path = dir.join(tool);
        let _ = fs::remove_file(&path);
        std::os::unix::fs::symlink(env::current_exe().unwrap(), path).unwrap();
    }
    outputs(&dir);
    let log = dir.join("calls");
    for target in [
        MacOs,
        Ios,
        IosSimulator,
        Tvos,
        TvosSimulator,
        VisionOs,
        VisionOsSimulator,
    ] {
        for mode in [MetalMathMode::Safe, MetalMathMode::DefaultFast] {
            let sdk = std::cell::RefCell::new(String::new());
            let env = |key: &str| {
                if key == "EXACT_METAL_TOOLCHAIN" {
                    return Some(dir.clone().into_os_string());
                }
                *sdk.borrow_mut() = key.strip_prefix("EXACT_METAL_SDK_").unwrap().to_lowercase();
                Some(log.clone().into_os_string())
            };
            fs::write(&log, []).unwrap();
            let (abi, libs) =
                crate::compiler::compile_in(&["a".into(), "b".into()], target, mode, &env).unwrap();
            assert_eq!(libs, [b"test", b"test"]);
            if mode == MetalMathMode::Safe {
                let missing = |key: &str| {
                    (key == "EXACT_METAL_TOOLCHAIN").then(|| dir.clone().into_os_string())
                };
                let refusal =
                    crate::compiler::compile_in(&["a".into()], target, mode, &missing).unwrap_err();
                println!(
                    "route {} {}",
                    crate::hex(sdk.borrow().as_bytes()),
                    crate::hex(refusal.as_bytes())
                );
                if target == MacOs {
                    let mut fixed = abi.manifest_version.to_le_bytes().to_vec();
                    fixed.extend([
                        abi.msl_version.0,
                        abi.msl_version.1,
                        abi.preserve_invariance as u8,
                    ]);
                    fixed.extend(abi.bounds_check_policy.as_bytes());
                    fixed.push(0);
                    fixed.extend(abi.translator_version.as_bytes());
                    println!("abi {}", crate::hex(&fixed));
                }
            }
            let calls = fs::read_to_string(&log).unwrap();
            let mut calls = calls.lines();
            for (op, index) in [(2, 0), (4, 0), (5, 0), (5, 1), (8, 0)] {
                let packet = if op == 8 {
                    abi.min_os.clone()
                } else {
                    format!("{}\0{}", sdk.borrow(), calls.next().unwrap())
                };
                println!(
                    "command {op} {} {} {index} 2 {}",
                    target as u32,
                    mode as u32,
                    crate::hex(packet.as_bytes())
                );
            }
            assert!(calls.next().is_none());
        }
    }
}

fn outputs(dir: &std::path::Path) {
    for text in [
        b"".as_slice(),
        b"version\r\n",
        b"\xff\xff",
        b"a\xe2\x82",
        b"\xe2\x82x",
        b"\xf0\x90\x80w",
        b"\xe0\x80\x80",
        b"\xc2\xa2\xf0\x9f\x98\x80",
    ] {
        println!(
            "output 0 - - - {} {}",
            crate::hex(text),
            crate::hex(String::from_utf8_lossy(text).as_bytes())
        );
    }
    for missing in [false, true] {
        let tools = if missing {
            dir.join("absent")
        } else {
            dir.into()
        };
        let env = |key: &str| {
            Some(
                if key == "EXACT_METAL_TOOLCHAIN" {
                    tools.clone()
                } else {
                    dir.join("compiler-reject")
                }
                .into_os_string(),
            )
        };
        let err = crate::compiler::compile_in(&["test".into()], MacOs, MetalMathMode::Safe, &env)
            .unwrap_err();
        let (mode, status, bytes) = if missing {
            (1, fs::metadata(&tools).unwrap_err().to_string(), &[][..])
        } else {
            (2, "exit status: 7".into(), b"bad \xff\xe2\x82".as_slice())
        };
        println!(
            "output {mode} {} {} {} {} {}",
            crate::hex(b"macosx"),
            crate::hex(b"metal\0--version"),
            crate::hex(status.as_bytes()),
            crate::hex(bytes),
            crate::hex(err.as_bytes())
        );
    }
}
