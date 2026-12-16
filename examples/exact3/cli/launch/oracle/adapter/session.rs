use exact_cli::launch_abi as k;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

pub fn main() {
    let args: Vec<_> = std::env::args_os().skip(2).map(PathBuf::from).collect();
    let mut state = [0; 4];
    let mut op = 0;
    let mut reply = 0;
    let mut hosts = exact_session::Hosts::default();
    let mut handle = None;
    let mut error = String::new();
    let mut dst = vec![0; 128];
    let mut out = std::io::stdout();
    loop {
        dst.resize(error.len() + 128, 0);
        op = k::xcli_session(
            args.len().try_into().unwrap(),
            op,
            reply,
            error.as_bytes(),
            &mut state,
            &mut dst,
        )
        .unwrap();
        let data = &dst[..state[3] as usize];
        let name = std::str::from_utf8(data).unwrap();
        reply = 1;
        match op {
            1 => {
                hosts = hosts.carrier_with_candidate_style(
                    name,
                    Arc::new(|a, d| {
                        Ok(Box::new(exact_session_host_engine::Interim::launch(a, d)?))
                    }),
                )
            }
            2 => {
                hosts = hosts.carrier_with_in_place_style(
                    name,
                    Arc::new(|a, d| Ok(Box::new(exact_session_web::Web::launch_at(a, d)?))),
                )
            }
            3 => {
                hosts = hosts.carrier_with_staged_style(
                    name,
                    Arc::new(|a, d| Ok(Box::new(exact_session_ios::Ios::launch_at(a, d)?))),
                )
            }
            4 => {
                let verifier: exact_session::Verifier = Arc::new(exact_session_verify::served);
                match exact_session::start_app_verifying(
                    &args[1],
                    &args[0],
                    std::mem::take(&mut hosts),
                    exact_session::built_carrier(),
                    Some(verifier),
                ) {
                    Ok(exact_session::Started::New(h)) => handle = Some(h),
                    Ok(exact_session::Started::Attached) => reply = 2,
                    Err(e) => {
                        reply = 3;
                        error = e.to_string()
                    }
                }
            }
            5 => {
                if state[1] == 0 {
                    print!("{name}")
                } else if out.write_all(data).is_err() {
                    reply = 2
                }
            }
            6 => {
                if out.flush().is_err() {
                    reply = 2
                }
            }
            7 => handle.take().unwrap().join(),
            8 => return,
            9 => std::process::exit(state[2] as i32),
            _ => unreachable!(),
        }
    }
}
