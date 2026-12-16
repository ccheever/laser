mod delegate;
mod dev_preflight;
mod session;
mod static_web;
mod tui;

use exact_cli::launch_abi as k;
use exact_toolchain::{Refusal, Use};
use std::ffi::{OsStr, OsString};
use std::os::unix::{ffi::OsStrExt, fs::PermissionsExt};
use std::path::{Path, PathBuf};

fn lookup(key: u32) -> String {
    let mut data = [0; 128];
    let n = k::xcli_part_text(key, &mut data).unwrap();
    std::str::from_utf8(&data[..n as usize]).unwrap().to_owned()
}
fn parse(args: &[String]) -> Option<exact_op::Request> {
    let cwd = std::env::current_dir().ok()?;
    exact_cli::parse::parse(&exact_cli::grammar(), args, &cwd)
        .ok()
        .map(|(_, r)| r)
}
fn main() {
    let raw = std::env::args_os().skip(1).collect::<Vec<_>>();
    let (argv, valid, json) = k::native(&raw);
    let args = &argv[1..];
    let line = k::line(args);
    let mut state = [0; 11];
    let mut op = k::xcli_entry(&line, valid, cfg!(unix), &mut state).unwrap();
    let mut request = None;
    let mut root = None;
    let mut core = None;
    let mut chrome = OsString::new();
    let mut path = OsString::new();
    let mut failure: Option<Refusal> = None;
    let mut envelope = None;
    loop {
        let mut permission = 0;
        let mut reply = 1;
        match op {
            1 | 13 => {
                request = parse(args);
                if request.is_none() {
                    reply = 2
                }
            }
            2 => {
                if !request.as_ref().unwrap().flags["plan"] {
                    reply = 2
                }
            }
            3 => {
                if !request.as_ref().unwrap().cwd.join(lookup(1)).is_file() {
                    reply = 2
                }
            }
            4 => {
                root = std::env::var_os(lookup(2)).map(PathBuf::from);
                if root.is_none() {
                    reply = 2
                }
            }
            5 => match exact_toolchain::manifest(root.as_deref().unwrap()) {
                Ok(v) => core = Some(v),
                Err(e) => {
                    failure = Some(e);
                    reply = 2
                }
            },
            6 => {
                if static_web::parse(&args[1..]).is_err() {
                    reply = 2
                }
            }
            7 => match std::env::var_os(lookup(3)) {
                Some(v) => chrome = v,
                None => reply = 2,
            },
            8 => path = std::env::var_os(lookup(4)).unwrap_or_default(),
            10 => {
                let candidate = if state[8] != 0 {
                    PathBuf::from(&chrome)
                } else {
                    Path::new(OsStr::from_bytes(
                        &path.as_bytes()[state[6] as usize..state[7] as usize],
                    ))
                    .join(&chrome)
                };
                match candidate.metadata() {
                    Ok(m) if m.is_file() => permission = m.permissions().mode(),
                    _ => reply = 2,
                }
            }
            11 => {
                let usage = match state[3] {
                    0 => Use::Hostless,
                    1 => Use::WebBuild,
                    4 => Use::Browser,
                    _ => unreachable!(),
                };
                let own = if state[4] != 0 {
                    request.as_ref().unwrap().cwd.as_path()
                } else {
                    Path::new("")
                };
                if let Err(e) = exact_toolchain::install_core_parts(
                    root.as_deref().unwrap(),
                    core.as_ref().unwrap(),
                    usage,
                    own,
                ) {
                    failure = Some(e);
                    reply = 2
                }
            }
            12 => failure = Some(Refusal::new("toolchain.browser-missing", lookup(state[9]))),
            14 => {
                let error = failure.as_ref().unwrap().to_string();
                let d = match state[10] {
                    1 => exact_diag::Diagnostic::new(exact_diag::ids::CLI_HOST_UNSUPPORTED, error)
                        .lost(lookup(7))
                        .host_fact(lookup(8), lookup(9)),
                    0 => exact_cli::internal(&error, None),
                    _ => unreachable!(),
                };
                envelope = Some(k::refused(request.as_ref(), argv.clone(), d));
            }
            15 => {
                let code = exact_cli::emit(
                    envelope.as_ref().unwrap(),
                    json,
                    &mut std::io::stdout().lock(),
                    &mut std::io::stderr().lock(),
                );
                std::process::exit(code)
            }
            20 => std::process::exit(exact_cli::main(raw)),
            21 => return session::main(),
            22 => return static_web::main(),
            23 => return dev_preflight::main(),
            24 => return tui::main(),
            _ => unreachable!("invalid toolchain completion"),
        }
        let (verb, host) = request
            .as_ref()
            .map(|r| (r.verb, r.host.unwrap_or_default()))
            .unwrap_or_default();
        let key = failure.as_ref().map_or("", |e| e.code);
        let bytes = if op == 7 {
            chrome.as_bytes()
        } else {
            path.as_bytes()
        };
        op = k::xcli_parts(
            op,
            reply,
            permission,
            verb.as_bytes(),
            host.as_bytes(),
            bytes,
            key.as_bytes(),
            &mut state,
        )
        .unwrap();
    }
}
