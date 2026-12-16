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
