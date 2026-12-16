use super::world::{self, k};
use crate::{root, Result};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
type Product = Option<(PathBuf, BTreeMap<String, String>)>;

pub fn build_target_world_archive(app: &Path, target: &str, out: &Path) -> Result<Product> {
    build_target_world_archive_with_options(app, target, out, false, false)
}
pub fn build_target_world_archive_with_options(
    app: &Path,
    target: &str,
    out: &Path,
    debug: bool,
    snapshot: bool,
) -> Result<Product> {
    let mut job = [0u64; 17];
    job[0] = 1;
    let mut c = [0u64; 8];
    let mut data = vec![];
    let mut manifest = PathBuf::new();
    let mut product = None;
    let mut failure = None;
    loop {
        let reply = k::tape(data.len(), |e, t, d| {
            k::at_build_target_world_archive(&mut job, &c, &data, debug, snapshot, e, t, d)
        });
        if let Some(err) = failure {
            return Err(err);
        }
        let bytes = reply?;
        c = [0; 8];
        c[..4].copy_from_slice(&job[9..13]);
        data.clear();
        match job[11] {
            0 => return Ok(product),
            4 => {
                manifest = app.join(k::as_text(bytes));
                c[4] = manifest.is_file() as u64;
            }
            8 => match fs::read_to_string(&manifest) {
                Ok(s) => data = s.into_bytes(),
                Err(e) => {
                    c[5] = 1;
                    data = e.to_string().into_bytes();
                }
            },
            19 => {
                // K returns ordered surface/package frames. Leave the Rust
                // result map unallocated until the archive is published.
                let mut pairs = k::Storage::default();
                for field in k::frames(&bytes) {
                    pairs.capture(field)?;
                }
                match world::archive_from_pairs(
                    &root(),
                    app,
                    &pairs,
                    target,
                    out,
                    job[16] & 1 != 0,
                    job[16] & 2 != 0,
                ) {
                    Ok(archive) => {
                        let worlds = k::strings(pairs.lend())
                            .chunks_exact(2)
                            .map(|p| (p[0].clone(), p[1].clone()))
                            .collect();
                        product = Some((archive, worlds));
                    }
                    Err(err) => {
                        c[5] = 1;
                        failure = Some(err);
                    }
                }
            }
            _ => unreachable!(),
        }
        c[7] = data.len() as u64;
    }
}
