// A build-host bridge. K chooses the commands and watches and generates
// the declarations. The host returns the individual read results.
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{self, Command},
};
mod k {
    include!(env!("XCLI_BINDINGS"));
}

fn expand<F: FnMut(&mut [u8]) -> i64>(mut call: F) -> Vec<u8> {
    let mut out = vec![0; 4096];
    loop {
        let n = call(&mut out);
        if n >= 0 {
            out.truncate(n.try_into().unwrap());
            return out;
        }
        assert_eq!(n, -1);
        grow(&mut out);
    }
}

fn grow<T: Default + Clone>(buf: &mut Vec<T>) {
    let len = buf.len().saturating_mul(2).min(u32::MAX as usize);
    assert!(len > buf.len(), "catalog loan reached ABI limit");
    buf.resize(len, T::default());
}

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let dir = root.to_str().unwrap();
    let windows = env::var_os("CARGO_CFG_WINDOWS").is_some();
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let mut log = vec![];
    loop {
        let packet =
            expand(|dst| k::xcli_metadata(dir.as_bytes(), windows, msvc, &log, dst).unwrap());
        let tag = u32::from_le_bytes(packet[..4].try_into().unwrap());
        let arg = std::str::from_utf8(&packet[4..]).unwrap();
        let reply = match tag {
            0 => {
                print!("{arg}");
                break;
            }
            1 => Command::new("git")
                .args(arg.split('\0'))
                .current_dir(&root)
                .output()
                .ok()
                .filter(|p| p.status.success())
                .map(|p| expand(|dst| k::xcli_git_text(&p.stdout, dst).unwrap())),
            2 => Path::new(arg).is_file().then(Vec::new),
            _ => unreachable!(),
        };
        log.push(u8::from(reply.is_some()));
        let value = reply.unwrap_or_default();
        log.extend(u32::try_from(value.len()).unwrap().to_le_bytes());
        log.extend(value);
    }
    let src = fs::read_to_string(root.join("tables/operations.toml"))
        .unwrap()
        .into_bytes();
    let mut events = vec![0; 65536];
    let mut text = vec![0; src.len()];
    let mut dst = vec![0; 131072];
    let mut failure = vec![0; 4096];
    let unix = env::var_os("CARGO_CFG_UNIX").is_some();
    loop {
        let n = k::xcli_build_table(&src, unix, &mut events, &mut text, &mut failure, &mut dst)
            .unwrap();
        if n == -1 {
            grow(&mut events);
            grow(&mut text);
            grow(&mut failure);
            grow(&mut dst);
            continue;
        }
        let n = usize::try_from(n).unwrap();
        let code = u32::from_le_bytes(dst[..4].try_into().unwrap());
        let payload = &dst[4..n];
        if code != 0 {
            io::stderr().write_all(payload).unwrap();
            process::exit(code.try_into().unwrap())
        }
        fs::write(
            PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("table.rs"),
            payload,
        )
        .unwrap();
        break;
    }
}
