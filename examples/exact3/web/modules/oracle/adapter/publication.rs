// The shared converter owns the wire layout. No Rust insertion or key selection.
use super::{files, k};

pub fn publish(assets: &mut files::Files, kind: u8, path: &str, content: &[u8]) {
    let prior = files::flat(assets);
    let mut dst = vec![0; prior.len() + path.len() + content.len() + 32];
    let n = k::web_modules_publish(&prior, kind, path.as_bytes(), content, &mut dst).unwrap();
    *assets = files::unflat(&dst[..usize::try_from(n).expect("module publication")]);
}

pub fn apply(target: &mut files::Files, delivery: &[u8]) {
    let prior = files::flat(target);
    let mut dst = vec![0; prior.len() + delivery.len()];
    let n = k::web_world_files(&prior, delivery, &mut dst).unwrap();
    *target = files::unflat(&dst[..usize::try_from(n).expect("world publication")]);
}

pub fn local(assets: &mut files::Files, slug: &str, code: &str, api: &str) -> String {
    let prior = files::flat(assets);
    let mut asset = vec![0; code.len() + api.len() + 32];
    let mut path = vec![0; slug.len() + 96];
    let mut dst = vec![0; prior.len() + asset.len() + path.len() + 8];
    let mut info = [0];
    let n = k::web_modules_local_files(
        &prior,
        slug.as_bytes(),
        code.as_bytes(),
        api.as_bytes(),
        &mut asset,
        &mut path,
        &mut info,
        &mut dst,
    )
    .unwrap();
    *assets = files::unflat(&dst[..usize::try_from(n).expect("local publication")]);
    path.truncate(info[0] as usize);
    String::from_utf8(path).unwrap()
}

pub fn bundle(
    dir: &str,
    manifest: &[u8],
    names: &[u8],
    ends: &[u32],
    contents: &[u8],
    offsets: &[u32],
    status: &[u8],
    late: bool,
    inputs: &mut Vec<u8>,
    assets: &mut Vec<u8>,
) -> String {
    let mut order = vec![0; ends.len()];
    let mut bounds = [0; 5];
    let mut descriptor = [0; 256];
    let capacity = names.len() + contents.len() + 2 * manifest.len();
    inputs.resize(capacity + (dir.len() + 32) * (ends.len() + 1), 0);
    assets.resize(capacity + 96 * ends.len() + 256, 0);
    let n = k::web_world_bundle_files(
        dir.as_bytes(),
        manifest,
        names,
        ends,
        contents,
        offsets,
        status,
        late.into(),
        &mut order,
        &mut bounds,
        &mut descriptor,
        inputs,
        assets,
    )
    .unwrap();
    assets.truncate(usize::try_from(n).expect("game publication"));
    inputs.truncate(bounds[4] as usize);
    String::from_utf8(descriptor[..bounds[0] as usize].to_vec()).unwrap()
}

pub fn preview(assets: &mut files::Files, head: &str, live: bool) {
    let prior = files::flat(assets);
    let mut dst = vec![0; prior.len() + 4096 + 32];
    let n = k::web_preview_files(
        &prior,
        head.len().try_into().unwrap(),
        live.into(),
        &mut dst,
    )
    .unwrap();
    if n != 0 {
        *assets = files::unflat(&dst[..usize::try_from(n).expect("preview publication")]);
    }
}
