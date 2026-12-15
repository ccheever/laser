use crate::{bridge::library as k, parse::Reader};
use exact_op::{Outcome, Request};
use exact_static_web::build_record;

fn select(
    root: Option<&[u8]>,
    source: Option<&str>,
    load: impl FnOnce() -> std::io::Result<Vec<u8>>,
) -> Result<String, String> {
    let mut reply = 0;
    let mut bytes = Vec::new();
    let mut load = Some(load);
    let mut packet = vec![0; 128];
    loop {
        let n = k::xcli_revision(
            root.unwrap_or_default(),
            source.unwrap_or_default().as_bytes(),
            &bytes,
            root.is_some(),
            source.is_some(),
            reply,
            &mut packet,
        )
        .unwrap();
        if n == -1 {
            packet.resize(packet.len() * 2, 0);
            continue;
        }
        let mut r = Reader(&packet[..usize::try_from(n).unwrap()]);
        match r.num() {
            1 => return Ok(String::from_utf8(r.0.to_vec()).unwrap()),
            2 => return Err(String::from_utf8(r.0.to_vec()).unwrap()),
            3 => match load.take().unwrap()() {
                Ok(b) => {
                    reply = 1;
                    bytes = b;
                }
                Err(error) => {
                    reply = 2;
                    bytes = error.to_string().into_bytes();
                }
            },
            _ => unreachable!(),
        }
    }
}

pub fn revision() -> Result<String, String> {
    let root = std::env::var_os("EXACT_TOOLCHAIN_ROOT");
    select(
        root.as_deref().map(|p| p.as_encoded_bytes()),
        option_env!("EXACT_SOURCE_REVISION"),
        || std::fs::read(std::env::current_exe()?),
    )
}

fn route(subject: &str, host: bool, property: bool) -> Option<(String, String)> {
    let mut buf = vec![0; subject.len() + 32];
    let n = k::xcli_why(subject.as_bytes(), host, property, &mut buf).unwrap();
    if n == 0 {
        return None;
    }
    let mut r = Reader(&buf[..usize::try_from(n).unwrap()]);
    let result = (r.text(), r.text());
    assert!(r.0.is_empty());
    Some(result)
}

fn finish(subject: &str, answer: Result<Vec<u8>, String>) -> Outcome {
    let ok = answer.is_ok();
    let data = answer.unwrap_or_else(String::into_bytes);
    let mut packed = vec![0; data.len() + 128];
    let mut text = vec![0; data.len() * 2 + 256];
    let mut out = vec![0; subject.len() + data.len() * 4 + 1024];
    loop {
        let n = k::xcli_why_result(
            subject.as_bytes(),
            &data,
            ok,
            &mut packed,
            &mut text,
            &mut out,
        )
        .unwrap();
        if n == -1 {
            packed.resize(packed.len() * 2, 0);
            text.resize(text.len() * 2, 0);
            out.resize(out.len() * 2, 0);
            continue;
        }
        let mut r = Reader(&out[..usize::try_from(n).unwrap()]);
        if !ok {
            return Outcome::refused(vec![serde_json::from_slice(r.0).unwrap()]);
        }
        let message = r.text();
        return Outcome::new(serde_json::from_slice(r.0).unwrap(), message);
    }
}

pub fn why(request: &Request) -> Outcome {
    let subject = request.target.as_deref().unwrap_or_default();
    let Some((path, test)) = route(
        subject,
        request.host.is_some(),
        request.string("property").is_some(),
    ) else {
        #[cfg(unix)]
        return exact_session::cli::why(request);
        #[cfg(not(unix))]
        return crate::ops::session_unavailable(request);
    };
    let out = request.cwd.join(path);
    let app = request
        .cwd
        .join(test)
        .is_file()
        .then_some(request.cwd.as_path());
    finish(
        subject,
        revision()
            .and_then(|revision| build_record::why(&out, app, &revision))
            .map(|record| serde_json::to_vec(&record).unwrap()),
    )
}
