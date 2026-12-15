use crate::k;
use std::{io::Write, time::Instant};
mod value {
    include!(env!("HOST_VALUE"));
}

pub fn start() -> Option<Instant> {
    let enabled = std::env::var_os("EXACT_WEB_EDIT_TIMING").is_some();
    (k::host_timing(enabled, 0, true).unwrap() == 1).then(Instant::now)
}

pub fn finish(start: Option<Instant>, stage: &str, work: serde_json::Value) {
    let mut request = k::host_timing(start.is_some(), 1, true).unwrap();
    let (mut elapsed, mut epoch) = (0., 0.);
    let mut path = None;
    let mut file = None;
    let mut failure = None;
    while request != 0 {
        match request {
            2 => elapsed = start.unwrap().elapsed().as_secs_f64(),
            3 => {
                path = std::env::var_os("EXACT_WEB_EDIT_TIMING");
                if path.is_none() {
                    failure = Some("edit timing path".to_owned());
                }
            }
            4 => match std::time::SystemTime::UNIX_EPOCH.elapsed() {
                Ok(time) => epoch = time.as_secs_f64(),
                Err(e) => failure = Some(format!("system clock: {e:?}")),
            },
            5 => match std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path.as_ref().unwrap())
            {
                Ok(output) => file = Some(output),
                Err(e) => failure = Some(format!("open edit timing output: {e:?}")),
            },
            6 => {
                let mut src = Vec::new();
                value::pack(&mut src, &work);
                let mut json = vec![0; src.len() * 6 + 64];
                let size = k::host_work(&src, &mut json).unwrap();
                assert!(size >= 0);
                json.truncate(size as usize);
                let mut row = vec![0; json.len() + stage.len() * 6 + 200];
                let n =
                    k::host_timing_json(stage.as_bytes(), &json, elapsed, epoch, &mut row).unwrap();
                assert!(n >= 0);
                if let Err(e) = file.as_mut().unwrap().write_all(&row[..n as usize]) {
                    failure = Some(format!("write edit timing row: {e:?}"));
                }
            }
            7 => panic!("{}", failure.unwrap()),
            _ => unreachable!(),
        }
        request = k::host_timing(true, request, failure.is_none()).unwrap();
    }
}
