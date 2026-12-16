mod parts {
    use super::k;
    include!(concat!(env!("EXACT_ORACLE"), "/adapter/parts.rs"));
}
use crate::k;
use std::{io::Write, time::Instant};
mod value {
    include!(env!("HOST_VALUE"));
}

fn label(code: u32) -> String {
    let mut buf = [0; 32];
    let n = k::host_timing_label(code, &mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}

pub fn start() -> Option<Instant> {
    let enabled = std::env::var_os(label(0)).is_some();
    (k::host_timing(enabled, 0, true).unwrap() == 1).then(Instant::now)
}

pub fn finish(start: Option<Instant>, stage: &str, work: serde_json::Value) {
    let mut request = k::host_timing(start.is_some(), 1, true).unwrap();
    let (mut elapsed, mut epoch) = (0., 0.);
    let mut path = None;
    let mut file = None;
    let mut row = vec![];
    let mut failure = None;
    while request != 0 {
        match request {
            2 => elapsed = start.unwrap().elapsed().as_secs_f64(),
            3 => {
                path = std::env::var_os(label(0));
                if path.is_none() {
                    failure = Some(label(request));
                }
            }
            4 => match std::time::SystemTime::UNIX_EPOCH.elapsed() {
                Ok(time) => epoch = time.as_secs_f64(),
                Err(e) => failure = Some(format!("{}: {e:?}", label(request))),
            },
            5 => match std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path.as_ref().unwrap())
            {
                Ok(output) => file = Some(output),
                Err(e) => failure = Some(format!("{}: {e:?}", label(request))),
            },
            8 => {
                let mut src = Vec::new();
                let mut fields = parts::Fields::default();
                let stage = fields.lend(stage);
                value::pack_with(&mut src, &work, &mut |s| fields.lend(s));
                let mut json = vec![0; (src.len() * 6 + 64).min(u32::MAX as usize)];
                let size = k::host_work(&src, &mut json).unwrap();
                assert!(size >= 0);
                json.truncate(size as usize);
                row.resize(
                    (json.len() + stage.len() * 6 + 200).min(u32::MAX as usize),
                    0,
                );
                let n =
                    k::host_timing_json(stage.as_bytes(), &json, elapsed, epoch, &mut row).unwrap();
                assert!(n >= 0);
                row.truncate(n as usize);
                row = fields.expand(&row);
            }
            6 => {
                if let Err(e) = file.as_mut().unwrap().write_all(&row) {
                    failure = Some(format!("{}: {e:?}", label(request)));
                }
            }
            7 => panic!("{}", failure.unwrap()),
            _ => unreachable!(),
        }
        request = k::host_timing(true, request, failure.is_none()).unwrap();
    }
}
