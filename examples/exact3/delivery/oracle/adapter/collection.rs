use super::*;
use crate::{assets::PIN, directory::is_leaf};
use delivery_k::collection as k;
use std::io;

#[derive(Default)]
struct Kept(Vec<(Vec<u8>,[u32;2])>);
impl Kept {
    fn extend(&mut self, hashes: impl Iterator<Item = BlobDigest>) -> Result<()> {
        self.extend_pages(hashes, u32::MAX as usize / 32)
    }

    fn extend_pages(&mut self, mut hashes: impl Iterator<Item = BlobDigest>, cap: usize) -> Result<()> {
        loop {
            if self.0.last().map_or(true,|page| page.1[0] as usize==cap) {
                self.0.push(Default::default());
            }
            let (bytes,state)=self.0.last_mut().unwrap();
            let used=state[0] as usize;
            let src:Vec<u8>=hashes.by_ref().take(cap-used).flatten().collect();
            if src.is_empty() { return Ok(()); }
            bytes.resize(used*32+src.len(),0);
            if k::del_union(bytes,state,&src).unwrap()!=1 {
                return Err(crate::directory::invalid("invalid retention digest storage"));
            }
            if src.len()/32<cap-used {return Ok(());}
        }
    }

    fn unreferenced(&mut self, name:&[u8]) -> u32 {
        let mut pages=self.0.iter_mut().peekable();
        loop {
            let (data,state)=pages.next().expect("retention initialized before sweep");
            let missing=k::del_unreferenced(name,data,state[0]).unwrap();
            let answer=k::del_sweep_page(missing,pages.peek().is_some()).unwrap();
            if answer!=2 {return answer;}
        }
    }
}

#[derive(Default)]
struct RetentionCheckpoint {
    activation: u64,
    hashes: Vec<u8>,
    sizes: Vec<u64>,
}
impl PartialEq for RetentionCheckpoint {
    fn eq(&self, other: &Self) -> bool {
        k::del_checkpoint_equal(
            &self.hashes,
            &other.hashes,
            &self.sizes,
            &other.sizes,
            self.activation,
            other.activation,
        )
        .unwrap()
    }
}
impl Eq for RetentionCheckpoint {}

impl Delivery {
    fn retention_checkpoint(&self) -> Result<RetentionCheckpoint> {
        let mut checkpoint = RetentionCheckpoint::default();
        let mut boot = None;
        let mut stage = None;
        let mut error = None;
        let (mut op, mut status) = (0, 0);
        loop {
            op = k::del_checkpoint_step(op, status).unwrap();
            match op {
                4 => return Ok(checkpoint),
                5 => return Err(Error::ManifestLength),
                6 => return Err(error.unwrap()),
                _ => {}
            }
            let answer = (|| -> Result<u32> {
                match op {
                    1 => boot = Some(self.boot_record()?),
                    2 => stage = self.read_stage_for(boot.as_ref().unwrap())?,
                    3 => {
                        let b = boot.as_ref().unwrap();
                        let slots = [
                            b.active
                                .as_ref()
                                .map(|r| (r.id.manifest_sha256, r.manifest_bytes)),
                            b.healthy
                                .as_ref()
                                .map(|r| (r.id.manifest_sha256, r.manifest_bytes)),
                            stage
                                .as_ref()
                                .map(|(r, _)| (r.id.manifest_sha256, r.manifest_bytes)),
                        ];
                        let mut sizes = [0; 3];
                        let mut hashes = [0; 96];
                        let mut mask = 0;
                        let mut order = [0; 3];
                        for (i, item) in slots.into_iter().enumerate() {
                            if let Some((hash, size)) = item {
                                mask |= 1 << i;
                                hashes[32 * i..32 * i + 32].copy_from_slice(&hash);
                                sizes[i] = size;
                            }
                        }
                        let n = k::del_roots(&mut order, &hashes, &sizes, mask).unwrap();
                        if n > 3 {
                            return Ok(n);
                        }
                        checkpoint.activation = b.activation;
                        for &at in &order[..n as usize] {
                            let i = at as usize;
                            checkpoint.hashes.extend(&hashes[32 * i..32 * i + 32]);
                            checkpoint.sizes.push(sizes[i]);
                        }
                    }
                    _ => unreachable!(),
                }
                Ok(0)
            })();
            status = answer.unwrap_or_else(|e| {
                error = Some(e);
                1
            });
        }
    }

    pub fn prune_unreferenced(&mut self) -> Result<usize> {
        let mut job = [0; 7];
        let (mut op, mut status, mut reply) = (0, 0, 0);
        let mut error = None;
        let mut lock = None;
        let mut checkpoint = RetentionCheckpoint::default();
        let (mut root, mut releases, mut blobs) = (None, None, None);
        let mut keep = Kept::default();
        let mut current = None;
        let mut digest = [0; 32];
        let mut trash = None;
        let mut retired = None;
        let mut names = Vec::new();
        let mut removed = 0;
        loop {
            op = k::del_prune(&mut job, op, status, reply).unwrap();
            match op {
                21 => return Ok(removed),
                22 => return Err(Error::StaleRelease),
                23 => return Err(error.unwrap()),
                _ => {}
            }
            let at = job[3] as usize;
            let index = job[5] as usize;
            let answer = (|| -> Result<u32> {
                match op {
                    1 => lock = Some(self.transaction()?),
                    2 => {
                        checkpoint = self.retention_checkpoint()?;
                        return Ok(crate::packet::count32(checkpoint.sizes.len())?);
                    }
                    3 => drop(lock.take()),
                    4 => root = Some(Directory::open(&self.root)?),
                    5 => {
                        releases = root.as_ref().unwrap().child("releases")?;
                        return Ok(releases.is_some() as u32);
                    }
                    6 =>
                    {
                        #[cfg(test)]
                        if let Some(hook) = &self.hooks.after_release_open {
                            hook();
                        }
                    }
                    7 => {
                        blobs = root.as_ref().unwrap().child("blobs")?;
                        return Ok(blobs.is_some() as u32);
                    }
                    8 => keep.extend(blob_index(self.embedded_assets.entries())?.into_keys())?,
                    9 => {
                        digest.copy_from_slice(&checkpoint.hashes[32 * at..32 * at + 32]);
                        current = releases.as_ref().unwrap().child(hex(digest))?;
                        return Ok(current.is_some() as u32);
                    }
                    10 => retain_manifest(
                        &mut keep,
                        current.as_ref().unwrap(),
                        digest,
                        Some(checkpoint.sizes[at]),
                    )?,
                    11 => drop(current.take()),
                    12 => trash = Some(Transfer::new(&self.root)?),
                    13 => self.collect_temps(trash.as_ref().unwrap())?,
                    14 => retired = Some(trash.as_ref().unwrap().dir.ensure("releases")?),
                    15 => {
                        names = releases.as_ref().unwrap().names()?;
                        return Ok(crate::packet::count32(names.len())?);
                    }
                    16 =>
                    {
                        #[cfg(test)]
                        if let Some(hook) = &self.hooks.after_release_listing {
                            hook();
                        }
                    }
                    17 => {
                        return Ok(k::del_unreferenced(
                            names[index].as_encoded_bytes(),
                            &mut checkpoint.hashes,
                            crate::packet::count32(checkpoint.sizes.len())?,
                        )
                        .unwrap() as u32)
                    }
                    18 => {
                        let name = &names[index];
                        let digest = crate::decode_hex(name.to_str().unwrap()).unwrap();
                        let releases = releases.as_ref().unwrap();
                        let retired = retired.as_ref().unwrap();
                        let mut _lock = None;
                        let mut directory = None;
                        let mut file = None;
                        let mut pin = None;
                        let mut error = None;
                        let (mut op, mut status) = (0, 0);
                        loop {
                            op = delivery_k::collection::del_retire(op, status).unwrap();
                            if op == 9 {
                                break;
                            }
                            if op == 10 {
                                return Err(Error::StaleRelease);
                            }
                            if op == 11 {
                                return Err(error.unwrap());
                            }
                            let completion = (|| -> Result<u32> {
                                match op {
                                    1 => _lock = Some(self.transaction()?),
                                    2 => {
                                        return Ok(
                                            (self.retention_checkpoint()? != checkpoint) as u32
                                        )
                                    }
                                    3 => {
                                        directory = releases.child(&name)?;
                                        return Ok(directory.is_none() as u32);
                                    }
                                    4 => {
                                        file = directory.as_ref().unwrap().open_file(PIN, true)?;
                                        return Ok(file.is_none() as u32);
                                    }
                                    5 => {
                                        pin = record::try_lock(file.take().unwrap(), false)?;
                                        return Ok(pin.is_none() as u32);
                                    }
                                    6 => releases.rename(&name, &retired, &name)?,
                                    7 => releases.sync()?,
                                    8 => retain_manifest(
                                        &mut keep,
                                        directory.as_ref().unwrap(),
                                        digest,
                                        None,
                                    )?,
                                    _ => unreachable!(),
                                }
                                Ok(0)
                            })();
                            status = completion.unwrap_or_else(|e| {
                                error = Some(e);
                                2
                            });
                        }
                        drop(pin);
                    }
                    19 => {}
                    20 => {
                        drop(retired.take());
                        removed = self.sweep(&blobs.take().unwrap(), &checkpoint, &mut keep)?;
                    }
                    _ => unreachable!(),
                }
                Ok(0)
            })();
            reply = answer.unwrap_or_else(|e| {
                error = Some(e);
                status = 1;
                0
            });
        }
    }

    fn sweep(
        &self,
        blobs: &Directory,
        checkpoint: &RetentionCheckpoint,
        keep: &mut Kept,
    ) -> Result<usize> {
        let mut job = [0; 5];
        let (mut op, mut status, mut reply) = (0, 0, 0);
        let mut names = Vec::new();
        let mut lock = None;
        let mut error = None;
        loop {
            op = delivery_k::collection::del_collect(&mut job, op, status, reply).unwrap();
            if op == 10 {
                return Ok(job[3] as usize);
            }
            if op == 11 {
                return Err(error.unwrap());
            }
            if op == 12 {
                return Err(Error::StaleRelease);
            }
            let index = job[1] as usize;
            reply = 0;
            let completion = (|| -> Result<u32> {
                match op {
                    1 => {
                        names = blobs.names()?;
                        reply = crate::packet::count32(names.len())?;
                    }
                    2 => lock = Some(self.transaction()?),
                    3 => reply = (self.retention_checkpoint()? == *checkpoint) as u32,
                    4 => {
                        let name = &names[index];
                        reply = keep.unreferenced(name.as_encoded_bytes());
                    }
                    5 => match blobs.unlink_file(&names[index]) {
                        Ok(()) => {}
                        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(1),
                        Err(e) => return Err(e.into()),
                    },
                    6 => blobs.sync()?,
                    7 => drop(lock.take()),
                    _ => unreachable!(),
                }
                Ok(0)
            })();
            status = completion.unwrap_or_else(|e| {
                error = Some(e);
                2
            });
        }
    }

    fn collect_temps(&self, trash: &Transfer) -> Result<()> {
        let tmp = trash.parent();
        let mut dst = None;
        let mut names = Vec::new();
        let mut index = [0];
        let mut error = None;
        let mut cmd = 0;
        loop {
            cmd = k::del_temps(
                &mut index,
                cmd,
                crate::packet::count32(names.len())?,
                error.is_some(),
            )
            .unwrap();
            match cmd {
                4 => return Ok(()),
                5 => return Err(error.unwrap()),
                _ => {}
            }
            let answer = (|| -> Result<()> {
                match cmd {
                    1 => {
                        dst = Some(trash.dir.ensure("tmp")?);
                        return Ok(());
                    }
                    2 => {
                        names = tmp.names()?;
                        return Ok(());
                    }
                    3 => {}
                    _ => unreachable!(),
                }
                let retired = dst.as_ref().unwrap();
                let name = &names[index[0] as usize];
                let mut _lock = None;
                let mut dir = None;
                let mut pin = None;
                let mut lease = None;
                let mut error = None;
                let (mut op, mut status) = (0, 0);
                loop {
                    op = delivery_k::collection::del_temp_action(op, status).unwrap();
                    if op == 7 {
                        break;
                    }
                    if op == 8 {
                        return Err(error.unwrap());
                    }
                    let completion = (|| -> Result<u32> {
                        match op {
                            1 => _lock = Some(self.transaction()?),
                            2 => match tmp.child(&name) {
                                Ok(entry) => {
                                    dir = entry;
                                    return Ok(dir.is_none() as u32);
                                }
                                Err(Error::Io(e)) if is_leaf(&e) => return Ok(2),
                                Err(e) => return Err(e),
                            },
                            3 => {
                                pin = dir.as_ref().unwrap().open_file(PIN, true)?;
                                return Ok(pin.is_none() as u32);
                            }
                            4 => {
                                lease = record::try_lock(pin.take().unwrap(), false)?;
                                return Ok(lease.is_none() as u32);
                            }
                            5 => {
                                drop(dir.take());
                                match tmp.rename(&name, &retired, &name) {
                                    Ok(()) => {}
                                    Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(1),
                                    Err(e) => return Err(e.into()),
                                }
                            }
                            6 => tmp.sync()?,
                            _ => unreachable!(),
                        }
                        Ok(0)
                    })();
                    status = completion.unwrap_or_else(|e| {
                        error = Some(e);
                        3
                    });
                }
                drop(lease);
                Ok(())
            })();
            error = answer.err();
        }
    }
}

fn retain_manifest(
    keep: &mut Kept,
    directory: &Directory,
    digest: BlobDigest,
    signed: Option<u64>,
) -> Result<()> {
    let mut length = None;
    let mut manifest = None;
    let mut error = None;
    let mut op = 0;
    loop {
        op = k::del_retain(
            op,
            error.is_some(),
            length.is_some(),
            signed.is_some(),
            length.unwrap_or_default(),
            signed.unwrap_or_default(),
        )
        .unwrap();
        match op {
            4 => return Ok(()),
            5 => return Err(Error::ManifestLength),
            6 => return Err(error.unwrap()),
            _ => {}
        }
        let answer = (|| -> Result<()> {
            match op {
                1 => length = recorded_length(directory, PIN)?,
                2 => manifest = Some(Delivery::manifest_in(directory, digest, length.unwrap())?),
                3 => keep.extend(
                    manifest
                        .take()
                        .unwrap()
                        .assets
                        .into_values()
                        .map(|blob| blob.sha256),
                )?,
                _ => unreachable!(),
            }
            Ok(())
        })();
        error = answer.err();
    }
}
