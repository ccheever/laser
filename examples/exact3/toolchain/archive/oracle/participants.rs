use crate::*;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub(crate) fn run(
    f: &Fetch,
    core: &Manifest,
    usage: Use,
    requested: &[&str],
    app: &Path,
) -> Result<BTreeMap<String, Installed>> {
    let mut job = [0; 12];
    let mut reason = [0; 80];
    let mut reply = [0; 4];
    let mut action = 0;
    let mut name = "";
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let mut failed: Option<Refusal> = None;
    let mut deadline = None;
    let mut named: Option<PathBuf> = None;
    let mut pending: Option<Installed> = None;
    let mut started = None;
    let mut installed = BTreeMap::new();
    let mut keys = Vec::new();
    let mut ends = Vec::new();
    let mut rows = Vec::new();
    let lookup = |keys: &[u8], ends: &[u32], name: &str| {
        let slot = xtc::xtc_part_lookup(keys, ends, name.as_bytes()).unwrap();
        assert_ne!(slot, u32::MAX);
        slot.checked_sub(1).map(|i| i as usize)
    };
    loop {
        let op = xtc::xtc_parts_install(
            action,
            usage as u32,
            requested.len().try_into().unwrap(),
            name.as_bytes(),
            &left,
            &right,
            &mut job,
            &reply,
            &mut reason,
        )
        .unwrap();
        if op == 0 {
            let message = std::str::from_utf8(&reason[..job[11] as usize]).unwrap();
            return match job[2] {
                0 => Ok(installed),
                1 => Err(refuse("toolchain.unused-part", message)),
                2 => Err(refuse("toolchain.manifest-mismatch", message)),
                3 => Err(refuse("toolchain.unpinned-part", message)),
                4 => Err(refuse("toolchain.part-mismatch", message)),
                5 => Err(failed.take().unwrap()),
                6 => Err(of_entry(
                    &pending.as_ref().unwrap().directory,
                    OPEN,
                    failed.take().unwrap(),
                )),
                tag => panic!("bad part status {tag}"),
            };
        }
        let i = job[4] as usize;
        action = 1;
        reply = [job[1], 1, 0, 0];
        name = requested.get(i).copied().unwrap_or("");
        left.clear();
        right.clear();
        let observed: Result<()> = (|| {
            match op {
                1 => (),
                2 => {
                    validate_manifest(core, &f.target)?;
                    for (key, part) in &core.parts {
                        keys.extend_from_slice(key.as_bytes());
                        ends.push(u32::try_from(keys.len()).unwrap());
                        rows.push(part);
                    }
                    reply[2] = core.component as u64;
                }
                3 => {
                    if let Some(slot) = lookup(&keys, &ends, name) {
                        let part = rows[slot];
                        reply[2] = 1;
                        reply[3] = part.archive_bytes;
                    }
                }
                4 => {
                    named = std::env::var_os("EXACT_TOOLCHAIN_APP").map(PathBuf::from);
                    reply[2] = u64::from(named.is_some());
                    if let Some(value) = std::env::var_os(AIRGAPPED_ORIGIN) {
                        reply[3] = 1;
                        left.extend_from_slice(value.as_encoded_bytes());
                    }
                    right.extend_from_slice(f.origin.as_bytes());
                }
                5 => {
                    let fetch = Fetch {
                        hash: rows[lookup(&keys, &ends, name).unwrap()].sha256.clone(),
                        ..f.clone()
                    };
                    started = Some(std::time::Instant::now());
                    let owner = if job[10] & 1 != 0 {
                        named.as_deref().unwrap()
                    } else {
                        app
                    };
                    pending = Some(install_as(
                        &fetch,
                        owner,
                        false,
                        OPEN,
                        Some(job[8 + i]),
                        &mut deadline,
                        job[10] & 2 != 0,
                    )?);
                }
                6 => {
                    let m = manifest_for(&pending.as_ref().unwrap().directory, &f.target)?;
                    reply[2] = m.component as u64;
                    left.extend_from_slice(m.commit.as_bytes());
                    right.extend_from_slice(core.commit.as_bytes());
                }
                7 => reply[2] = cache::archive_bytes(&pending.as_ref().unwrap().directory)?,
                8 => {
                    let result = pending.take().unwrap();
                    eprintln!(
                        "toolchain: part={name} fetched_bytes={} elapsed_ns={}",
                        result.fetched_bytes,
                        started.take().unwrap().elapsed().as_nanos()
                    );
                    installed.insert(name.to_owned(), result);
                }
                _ => panic!("bad part operation {op}"),
            }
            Ok(())
        })();
        if let Err(error) = observed {
            reply[1] = 0;
            left.extend_from_slice(error.code.as_bytes());
            failed = Some(error);
        }
    }
}
