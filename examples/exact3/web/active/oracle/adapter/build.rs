extern crate active_bindings as k;
use std::{env, path::PathBuf, process::Command};

fn main() {
    let mode = env::args().nth(1).unwrap().parse::<u32>().unwrap();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let root = PathBuf::from(env!("ACTIVE_DIR"));
    let path = |s: &str| {
        s.replace(
            "@library",
            out.join("libexact_markdown.rlib").to_str().unwrap(),
        )
        .replace("@wasm", out.join("reader.wasm").to_str().unwrap())
        .replace("@module", root.join("webactive.lsrk").to_str().unwrap())
        .replace("@shim", root.join("reader.c").to_str().unwrap())
    };
    let mut state = [0; 3];
    let mut req = [0; 6];
    loop {
        assert_eq!(
            k::web_active_build(mode, 0, 1, &[], &mut state, &mut req).unwrap(),
            2
        );
        let payload = k::text(|d| k::web_active_build_payload(mode, req[4].try_into().unwrap(), d));
        let status = if req[2] == 1 {
            println!("{}", path(&payload));
            0
        } else {
            let tool = match req[2] {
                2 => "RUSTC",
                3 => "LASER",
                _ => panic!(),
            };
            match Command::new(env::var_os(tool).unwrap())
                .args(payload.split('\0').map(path))
                .status()
            {
                Err(_) => 1,
                Ok(s) if !s.success() => 2,
                _ => 0,
            }
        };
        let reply = [req[0], req[1], status, req[3], 0, 0, req[4]];
        match k::web_active_build(mode, 1, 1, &reply, &mut state, &mut req).unwrap() {
            0 => return,
            1 => continue,
            e => panic!("{}", k::text(|d| k::web_active_build_error(e, d))),
        }
    }
}
