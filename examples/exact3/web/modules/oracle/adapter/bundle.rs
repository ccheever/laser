// Directory operations stay with the reference's platform handle. The K job
// chooses the reads, checks completions and returns asset order and addresses.
pub(super) fn publish(
    app: &Path,
    dir: &str,
    late: bool,
    inputs: &mut Files,
    assets: &mut Files,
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
                0 => return Ok(None),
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
            -1 => topics.resize(topics.len() * 2, 0),
            -10 => return Err("bridge.json must list embed.mjs".into()),
            n if n < 0 => return Err(format!("{dir}/bridge.json: invalid game manifest ({n})")),
            _ => {
                ends.truncate(n as usize);
                names.truncate(meta[0] as usize);
                topics.truncate(meta[1] as usize);
                break;
            }
        }
    }
    let messages =
        serde_json::from_slice(&topics).map_err(|e| format!("{dir}/bridge.json: {e}"))?;
    let item = |i: usize| {
        let start = if i == 0 { 0 } else { ends[i - 1] as usize };
        std::str::from_utf8(&names[start..ends[i] as usize]).unwrap()
    };
    let mut contents = Vec::new();
    let mut offsets = Vec::new();
    let mut status = Vec::new();
    for i in 0..ends.len() {
        let name = item(i);
        let read = next(i as u32 + 1, &names, &ends, name)?;
        let file = read
            .as_ref()
            .or_else(|| (name == "bridge.json").then_some(&manifest));
        if let Some(bytes) = file {
            inputs.insert(format!("{dir}/{name}"), bytes.clone());
            contents.extend_from_slice(bytes);
        }
        status.push(file.is_none().into());
        offsets.push(contents.len().try_into().unwrap());
    }
    let mut order = vec![0; ends.len()];
    let mut bounds = [0; 4];
    let mut out = [0; 256];
    let n = k::web_world_bundle_emit(
        dir.as_bytes(),
        &manifest,
        &names,
        &ends,
        &contents,
        &offsets,
        &status,
        late.into(),
        &mut order,
        &mut bounds,
        &mut out,
    )
    .unwrap();
    assert_eq!(n, i64::from(bounds[2]));
    let url = String::from_utf8(out[..bounds[0] as usize].to_vec()).unwrap();
    if bounds[1] != bounds[0] {
        let marker =
            String::from_utf8(out[bounds[0] as usize..bounds[1] as usize].to_vec()).unwrap();
        assets.insert(marker, out[bounds[1] as usize..bounds[2] as usize].to_vec());
    }
    for &index in &order[..bounds[3] as usize] {
        let i = index as usize;
        let start = if i == 0 { 0 } else { offsets[i - 1] as usize };
        let prefix = url[1..].strip_suffix("embed.mjs").unwrap();
        assets.insert(
            format!("{prefix}{}", item(i)),
            contents[start..offsets[i] as usize].to_vec(),
        );
    }
    inputs.insert(format!("{dir}/bridge.json"), manifest);
    kw::observed("world_bundle");
    Ok(Delivery { url, messages })
}
