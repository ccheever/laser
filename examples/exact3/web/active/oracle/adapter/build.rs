extern crate active_bindings as k;
use std::{env, path::PathBuf, process::Command};

struct Trace;
impl Drop for Trace {
    fn drop(&mut self) {
        if let Some(file) = env::var_os("ACTIVE_BUILD_TRACE") {
            std::fs::write(file, k::finish()).unwrap();
        }
    }
}
fn main() {
    let _trace = Trace;
    k::trace("");
    let mode = env::args().nth(1).unwrap().parse::<u32>().unwrap();
    let root = PathBuf::from(env!("ACTIVE_DIR"));
    let module = root.join("webactive.lsrk");
    let shim = root.join("reader.c");
    let mut state = [0; 3];
    let mut req = [0; 6];
    loop {
        assert_eq!(
            k::web_active_build(mode, 0, 1, &[], &mut state, &mut req).unwrap(),
            2
        );
        let payload = k::text(|d| k::web_active_build_payload(mode, req[4].try_into().unwrap(), d));
        let mut io = String::new();
        let status = if req[2] == 1 {
            println!(
                "{}",
                payload
                    .replace("@module", &module.to_string_lossy())
                    .replace("@shim", &shim.to_string_lossy())
            );
            0
        } else {
            let tool = match req[2] {
                2 => "RUSTC",
                3 => "LASER",
                _ => panic!(),
            };
            let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output"));
            let library = out.join("libexact_markdown.rlib");
            let argument = |s: &str| -> std::ffi::OsString {
                match s {
                    "@library" => library.clone().into_os_string(),
                    "exact_markdown=@library" => {
                        format!("exact_markdown={}", library.display()).into()
                    }
                    "@wasm" => out.join("reader.wasm").into_os_string(),
                    "@module" => module.clone().into_os_string(),
                    "@shim" => shim.clone().into_os_string(),
                    _ => s.into(),
                }
            };
            match Command::new(env::var_os(tool).expect("Cargo compiler"))
                .args(payload.split('\0').map(argument))
                .status()
            {
                Err(err) => {
                    io = format!("{err:?}");
                    1
                }
                Ok(s) if !s.success() => 2,
                _ => 0,
            }
        };
        let reply = [req[0], req[1], status, req[3], 0, 0, req[4]];
        match k::web_active_build(mode, 1, 1, &reply, &mut state, &mut req).unwrap() {
            0 => return,
            1 => continue,
            e => panic!(
                "{}",
                k::text(|d| k::web_active_build_error(e, io.as_bytes(), d))
            ),
        }
    }
}
