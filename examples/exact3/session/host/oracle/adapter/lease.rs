mod parts {
    use crate::k;
    include!(concat!(env!("EXACT_ORACLE"), "/adapter/parts.rs"));
}
use crate::k;

fn encode(row: &Stored) -> Vec<u8> {
    let v = &row.lease;
    let h = &v.holder;
    let mut bytes = vec![0; 256];
    let mut fields = parts::Fields::default();
    loop {
        let n = k::host_store(
            fields.lend(&v.resource).as_bytes(),
            fields.lend(&h.session).as_bytes(),
            fields.lend(&h.app).as_bytes(),
            h.pid,
            fields.lend(&h.process).as_bytes(),
            v.taken_at_ms,
            v.expires_at_ms.is_some(),
            v.expires_at_ms.unwrap_or_default(),
            v.alive,
            fields.lend(&row.token).as_bytes(),
            &mut bytes,
        )
        .unwrap();
        if n == -1 {
            assert!(bytes.len() < u32::MAX as usize, "K output exceeds one loan");
            bytes.resize((bytes.len() * 2).min(u32::MAX as usize), 0);
            continue;
        }
        assert!(n >= 0);
        bytes.truncate(n as usize);
        return fields.expand(&bytes);
    }
}

fn reorder(items: &mut Vec<Lease>) {
    let mut keys = vec![];
    let mut offsets = vec![0];
    for v in items.iter() {
        keys.extend(v.resource.as_bytes());
        offsets.push(u32::try_from(keys.len()).unwrap());
    }
    let mut order = vec![0; items.len()];
    assert!(k::host_lease_order(&keys, &offsets, &mut order).unwrap());
    let mut slots: Vec<_> = items.drain(..).map(Some).collect();
    items.extend(order.into_iter().map(|i| slots[i as usize].take().unwrap()));
}

impl Registry {
    fn drive(
        &self,
        op: u32,
        resource: &str,
        mut holder: Option<Holder>,
        ttl: Option<u64>,
        token: &str,
        released: bool,
    ) -> Result<(Option<Stored>, bool, Vec<Lease>), String> {
        let path = self.path(resource);
        let next = path.with_extension("next");
        let mut lock: Option<File> = None;
        let mut current: Option<Stored> = None;
        let mut exists = false;
        let mut items = vec![];
        let mut entries: Option<fs::ReadDir> = None;
        let mut entry = PathBuf::new();
        let mut failure = None;
        let mut request = k::host_registry(op, 0, released as u32, true).unwrap();
        let error = |e: std::io::Error| e.to_string();
        loop {
            match request {
                0 => return Ok((current, exists, items)),
                90 => return Err(failure.unwrap()),
                91 => return Err("lease key collision; use another resource name".into()),
                92 => return Err(current.unwrap().lease.contention()),
                _ => {}
            }
            let completion = (|| -> Result<u32, String> {
                match request {
                    1 => fs::create_dir_all(&self.0).map_err(error)?,
                    2 => {
                        lock = Some(
                            OpenOptions::new()
                                .create(true)
                                .truncate(false)
                                .read(true)
                                .write(true)
                                .open(self.0.join("lock"))
                                .map_err(error)?,
                        )
                    }
                    3 => lock.as_ref().unwrap().lock().map_err(error)?,
                    4 => {
                        exists = path.exists();
                        return Ok(exists as u32);
                    }
                    5 => current = Some(Self::read(&path)?),
                    6 => current.as_mut().unwrap().lease.alive()?,
                    7 => {
                        let stored = current.as_ref().unwrap();
                        let old = &stored.lease;
                        return Ok(if op == 1 {
                            k::host_release(
                                released,
                                exists,
                                token.as_bytes(),
                                stored.token.as_bytes(),
                                false,
                                false,
                            )
                            .unwrap()
                        } else {
                            k::host_claim(
                                exists,
                                old.resource.as_bytes(),
                                resource.as_bytes(),
                                old.alive,
                                old.expires_at_ms.is_some(),
                                old.expires_at_ms.unwrap_or_default(),
                                now_ms(),
                            )
                            .unwrap()
                        });
                    }
                    8 => {
                        let taken_at_ms = now_ms();
                        let token = format!("{}-{:?}", std::process::id(), SystemTime::now());
                        current = Some(Stored {
                            token,
                            lease: Lease {
                                resource: resource.into(),
                                holder: holder.take().unwrap(),
                                taken_at_ms,
                                expires_at_ms: ttl.map(|t| k::host_expiry(taken_at_ms, t).unwrap()),
                                alive: true,
                            },
                        });
                    }
                    9 => fs::write(&next, encode(current.as_ref().unwrap())).map_err(error)?,
                    10 => fs::rename(&next, &path).map_err(error)?,
                    11 => fs::remove_file(&path).map_err(error)?,
                    12 => entries = Some(fs::read_dir(&self.0).map_err(error)?),
                    13 => {
                        if let Some(item) = entries.as_mut().unwrap().next() {
                            entry = item.map_err(error)?.path();
                            return Ok(k::host_lease_entry(
                                entry.extension().unwrap_or_default().as_encoded_bytes(),
                            )
                            .unwrap());
                        }
                    }
                    14 => current = Some(Self::read(&entry)?),
                    15 => {
                        let mut item = current.take().unwrap().lease;
                        item.alive()?;
                        items.push(item)
                    }
                    16 => reorder(&mut items),
                    _ => unreachable!(),
                }
                Ok(0)
            })();
            let code = completion.as_ref().copied().unwrap_or(0);
            failure = completion.err();
            request = k::host_registry(op, request, code, failure.is_none()).unwrap();
        }
    }
}

fn decode(path: &Path, bytes: &[u8]) -> Result<Stored, String> {
    let mut text = vec![0; bytes.len()];
    let mut slots = [0; 10];
    if k::host_load(bytes, &mut text, &mut slots).unwrap() < 0 {
        // Only the diagnostic for the flattened serde visitor remains Rust.
        // A Rust success here is a decoder discrepancy and must fail the run.
        let e = serde_json::from_slice::<Stored>(bytes).unwrap_err();
        let path = path.display().to_string();
        let message = e.to_string();
        let mut dst = vec![0; path.len() + message.len() + 32];
        let n = k::host_repair(path.as_bytes(), message.as_bytes(), &mut dst).unwrap();
        dst.truncate(usize::try_from(n).unwrap());
        return Err(String::from_utf8(dst).unwrap());
    }
    let field = |i: usize| {
        let at = (slots[i] >> 32) as usize;
        let n = slots[i] as u32 as usize;
        String::from_utf8(text[at..at + n].to_vec()).unwrap()
    };
    Ok(Stored {
        token: field(1),
        lease: Lease {
            resource: field(0),
            holder: Holder {
                session: field(2),
                app: field(3),
                process: field(4),
                pid: slots[5] as u32,
            },
            taken_at_ms: slots[6],
            expires_at_ms: (slots[9] != 0).then_some(slots[7]),
            alive: slots[8] != 0,
        },
    })
}
