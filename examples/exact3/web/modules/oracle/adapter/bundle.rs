// Directory operations stay with the reference's platform handle. The K job
// chooses the reads, checks completions and returns asset order and addresses.
pub(super) fn publish(
    app: &Path,
    dir: &str,
    late: bool,
    inputs: &mut Files,
    assets: &mut Files,
) -> Result<Delivery, String> {
    let mut reads = Vec::new();
    let mut writes = Vec::new();
    let result = publish_flat(app, dir, late, &mut reads, &mut writes);
    crate::kw::publication::apply(inputs, &reads);
    crate::kw::publication::apply(assets, &writes);
    result
}

fn publish_flat(
    app: &Path,
    dir: &str,
    late: bool,
    inputs: &mut Vec<u8>,
    assets: &mut Vec<u8>,
) -> Result<Delivery, String> {
    use crate::kw::{self, k};
    let root = Directory::root(app.to_str().ok_or("app path must be UTF-8")?, false)
        .map_err(|e| e.to_string())?;
    let (parent, leaf) = root.parent(dir, false).map_err(|e| format!("{dir}: {e}"))?;
    let bundle = parent
        .child(&leaf, false)
        .map_err(|e| format!("{dir}: {e}"))?;
    let mut req = k::WebRequest::default();
    let mut next =
        |index: u32, data: &[u8], ends: &[u32], name: &str| -> Result<Option<Vec<u8>>, String> {
            let job = k::web_world_request(
                1,
                u64::from(index) + 1,
                1,
                index,
                u32::MAX,
                1,
                data,
                ends,
                &mut req,
            )
            .unwrap();
            match job.status {
                0 => return Ok(Some(Vec::new())), // K reuses its bridge bytes
                3 => (),
                5 if job.detail == 0 => return Err(format!("bridge.json lists {name} twice")),
                5 => return Err(format!("{dir}/{name}: not a relative filesystem path")),
                _ => return Err("invalid game delivery request".into()),
            }
            let result = bundle
                .parent(name, false)
                .and_then(|(p, leaf)| p.read(&leaf));
            let (status, count) = match &result {
                Ok(bytes) => (0, bytes.len().try_into().unwrap()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (1, 0),
                Err(_) => (2, 0),
            };
            let reply = k::WebCompletion {
                epoch: req.epoch,
                serial: req.serial,
                handle: req.handle,
                payload: req.payload,
                count,
                bytes: count.into(),
                status,
            };
            let done = k::web_world_complete(&mut req, &reply, false, late, job.remaining).unwrap();
            if done.status != 0 {
                return Err(format!("{dir}/{name}: {}", result.unwrap_err()));
            }
            Ok(result.ok())
        };
    let manifest = next(0, &[], &[], "bridge.json")?.unwrap();
    let mut meta = [0; 2];
    let mut names = vec![0; manifest.len()];
    let mut ends = vec![0; manifest.len()];
    let mut tape = vec![0; manifest.len()];
    let mut topics = vec![0; manifest.len() + 16];
    loop {
        let n = k::web_world_bridge(
            &manifest,
            &mut tape,
            &mut ends,
            &mut meta,
            &mut names,
            &mut topics,
        )
        .unwrap();
        match n {
            -1 => topics.resize(crate::kw::grow(topics.len()), 0),
            n if n < 0 => return Err(bridge_error(dir, &manifest, n, &mut names)),
            _ => {
                ends.truncate(n as usize);
                names.truncate(meta[0] as usize);
                topics.truncate(meta[1] as usize);
                break;
            }
        }
    }
    let messages = String::from_utf8(topics).unwrap();
    let item = |i: usize| {
        let start = if i == 0 { 0 } else { ends[i - 1] as usize };
        std::str::from_utf8(&names[start..ends[i] as usize]).unwrap()
    };
    let mut contents = Vec::new();
    let mut offsets = Vec::new();
    let mut status = Vec::new();
    let mut failure = None;
    for i in 0..ends.len() {
        match next(i as u32 + 1, &names, &ends, item(i)) {
            Ok(read) => {
                status.push(read.is_none().into());
                if let Some(bytes) = read {
                    contents.extend_from_slice(&bytes);
                }
                offsets.push(contents.len().try_into().unwrap());
            }
            Err(e) => {
                failure = Some(e);
                break;
            }
        }
    }
    let url = kw::publication::bundle(
        dir, &manifest, &names, &ends, &contents, &offsets, &status, late, inputs, assets,
    );
    if let Some(e) = failure {
        return Err(e);
    }
    Ok(Delivery { url, messages })
}
