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
            why_grow(&mut packet);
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
    let mut buf = vec![0; subject.len().saturating_add(32).min(u32::MAX as usize)];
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
    let mut packed = vec![0; (data.len() + 128).min(u32::MAX as usize)];
    let mut text = vec![0; (data.len() * 2 + 256).min(u32::MAX as usize)];
    let mut out = vec![0; (subject.len() + data.len() * 4 + 1024).min(u32::MAX as usize)];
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
            why_grow(&mut packed);
            why_grow(&mut text);
            why_grow(&mut out);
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

fn build_data(loan: &k::XcliReceiptLookup, answer: exact_session_api::Why) -> Vec<u8> {
    let exact_session_api::Why::Build(r) = answer else {
        unreachable!()
    };
    let mut dst = vec![0; 256];
    let mut state = [0; 4];
    let mut append = |op: u32, a: &str, b: &str, c: &str, flags: u32, numbers: [u64; 4]| loop {
        match k::xcli_record_append(
            op,
            a.as_bytes(),
            b.as_bytes(),
            c.as_bytes(),
            flags,
            &numbers,
            &mut state,
            &mut dst,
        )
        .unwrap()
        {
            0 => break,
            -1 => why_grow(&mut dst),
            _ => unreachable!(),
        }
    };
    let steps = u32::try_from(r.steps.len()).unwrap();
    #[cfg(not(target_os = "ios"))]
    let publication = r.publication.as_ref();
    #[cfg(not(target_os = "ios"))]
    let mut selection = publication.map(|p| p.selection.iter());
    #[cfg(not(target_os = "ios"))]
    let (parts, present, replaced, revision) = publication.map_or((0, false, false, None), |p| {
        (
            u32::try_from(p.selection.len()).unwrap(),
            true,
            p.plan_replaced_in_place.is_some(),
            p.live_plan_revision,
        )
    });
    #[cfg(target_os = "ios")]
    let (parts, present, replaced, revision) = (0, false, false, None);
    let mut cursor = [0; 5];
    loop {
        let inputs = r
            .steps
            .get(cursor[1] as usize)
            .map_or(0, |s| u32::try_from(s.inputs.len()).unwrap());
        let op = k::xcli_receipt_field(
            loan,
            steps,
            inputs,
            parts,
            present,
            replaced,
            revision.is_some(),
            &mut cursor,
        )
        .unwrap();
        let step = || &r.steps[cursor[1] as usize];
        match op {
            0 => append(
                op,
                &r.target,
                &r.key,
                r.previous_key.as_deref().unwrap_or_default(),
                r.previous_key.is_some() as u32,
                [0; 4],
            ),
            1 => append(op, &step().name, "", "", step().status as u32, [0; 4]),
            2 | 7 => {
                let input = match op {
                    2 => &step().inputs[(cursor[2] - 1) as usize],
                    #[cfg(not(target_os = "ios"))]
                    7 => publication
                        .unwrap()
                        .plan_replaced_in_place
                        .as_ref()
                        .unwrap(),
                    _ => unreachable!(),
                };
                append(
                    op,
                    &input.file,
                    "",
                    "",
                    input.range.is_some() as u32,
                    input.range.unwrap_or_default().map(u64::from),
                );
            }
            #[cfg(not(target_os = "ios"))]
            3 => append(
                op,
                step().reason.as_deref().unwrap_or_default(),
                "",
                "",
                step().reason.is_some() as u32 | ((step().elapsed_ms.is_some() as u32) << 1),
                [step().elapsed_ms.unwrap_or_default(), 0, 0, 0],
            ),
            #[cfg(target_os = "ios")]
            3 => append(op, "", "", "", 0, [0; 4]),
            4 => append(op, "", "", "", 0, [0; 4]),
            #[cfg(not(target_os = "ios"))]
            5 => {
                let (key, value) = selection.as_mut().unwrap().next().unwrap();
                append(op, key, value, "", 0, [0; 4]);
            }
            #[cfg(not(target_os = "ios"))]
            6 => {
                let p = publication.unwrap();
                let flags = p.open_reused.is_some() as u32
                    | ((p.open_reused.unwrap_or_default() as u32) << 1)
                    | ((p.reinstalled as u32) << 2);
                append(
                    op,
                    &p.cache_key,
                    "",
                    "",
                    flags,
                    [p.executable_bytes, p.bundle_bytes, 0, 0],
                );
            }
            8 => {
                append(
                    op,
                    "",
                    "",
                    "",
                    cursor[4],
                    [revision.unwrap_or_default(), 0, 0, 0],
                );
                break;
            }
            _ => unreachable!(),
        }
    }
    dst.truncate(state[0] as usize);
    dst
}

fn why_grow(bytes: &mut Vec<u8>) {
    let cap = bytes.len().saturating_mul(2).min(u32::MAX as usize);
    assert!(cap > bytes.len());
    bytes.resize(cap, 0);
}

fn receipt(
    subject: &str,
    app: bool,
    revision: Result<String, String>,
    lookup: impl FnOnce(&str, bool) -> Result<exact_session_api::Why, String>,
) -> Outcome {
    let mut loan = k::XcliReceiptLookup::default();
    let op = k::xcli_lookup(&mut loan, app, revision.is_err(), 12).unwrap();
    let reply = match op {
        1 => lookup(&revision.unwrap(), loan.app != 0),
        3 => return finish(subject, Err(revision.unwrap_err())),
        _ => unreachable!(),
    };
    match k::xcli_lookup(&mut loan, app, reply.is_err(), 16).unwrap() {
        2 => finish(subject, Ok(build_data(&loan, reply.unwrap()))),
        3 => finish(subject, Err(reply.unwrap_err())),
        _ => unreachable!(),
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
    let app = request.cwd.join(test).is_file();
    receipt(subject, app, revision(), |rev, use_app| {
        build_record::why(&out, use_app.then_some(request.cwd.as_path()), rev)
            .map(exact_session_api::Why::Build)
    })
}
