impl Stamp {
    fn wire(&self) -> [u64; 6] {
        let (dev, ino, s, n) = self.key;
        [dev, ino, s as u64, n as u64, self.len, self.is_dir as u64]
    }
    pub fn read(path: &Path, follow: bool) -> io::Result<Self> {
        #[cfg(unix)]
        let raw = {
            use std::os::unix::fs::MetadataExt;
            let m = if follow {
                fs::metadata(path)
            } else {
                fs::symlink_metadata(path)
            }?;
            [
                m.dev(),
                m.ino(),
                m.mtime() as u64,
                m.mtime_nsec() as u64,
                m.len(),
                m.is_dir() as u64,
            ]
        };
        #[cfg(windows)]
        let raw = {
            use std::os::windows::fs::MetadataExt;
            let (m, (dev, ino)) = exact_filesystem::metadata_with_identity(path, follow)?;
            [dev, ino, m.last_write_time(), 0, m.len(), m.is_dir() as u64]
        };
        let mut stamp = [0; 6];
        assert!(k::web_assets_stamp(&raw, cfg!(windows), &mut stamp).unwrap());
        let [dev, ino, s, n, len, dir] = stamp;
        Ok(Self {
            key: (dev, ino, s as i64, n as i64),
            len,
            is_dir: dir != 0,
        })
    }
}

impl Fingerprint {
    pub fn reuse(&self, to: &Path) -> io::Result<(u64, Option<usize>)> {
        let e = self.emitted.as_ref();
        let old = e.map(|v| v.stamp.wire()).unwrap_or_default();
        let mut current = [0; 6];
        let mut job = [0; 6];
        let mut message = [0; 48];
        let mut error = None;
        loop {
            let code = k::web_assets_link(
                job[0],
                1,
                e.is_some() as u32,
                error.is_some() as u32,
                &old,
                &current,
                &mut job,
                &mut message,
            )
            .unwrap();
            match code {
                0 => return Ok((job[5], e.unwrap().brotli)),
                5 if job[4] == 3 => return Err(error.unwrap()),
                5 => {
                    return Err(io::Error::other(
                        std::str::from_utf8(&message[..job[5] as usize])
                            .unwrap()
                            .to_owned(),
                    ))
                }
                3 => {}
                _ => unreachable!(),
            }
            let path = &e.unwrap().path;
            error = match job[2] {
                1 => Stamp::read(path, false).map(|s| current = s.wire()),
                2 => fs::hard_link(path, to),
                _ => unreachable!(),
            }
            .err();
        }
    }

    pub fn installed(
        &mut self,
        staged: &Path,
        published: PathBuf,
        brotli: Option<usize>,
    ) -> io::Result<()> {
        let stamp = Stamp::read(staged, true)?;
        let mut row = [0; 9];
        assert_eq!(
            k::web_assets_install(
                1,
                &stamp.wire(),
                brotli.is_some(),
                brotli.unwrap_or_default() as u64,
                &mut row
            )
            .unwrap(),
            0
        );
        let [dev, ino, s, n, len, dir, path, present, size] = row;
        assert_eq!(path, 1);
        self.emitted = Some(Emitted {
            stamp: Stamp {
                key: (dev, ino, s as i64, n as i64),
                len,
                is_dir: dir != 0,
            },
            path: published,
            brotli: (present != 0).then_some(size.try_into().unwrap()),
        });
        crate::image_call("install");
        Ok(())
    }
}

pub(crate) fn collect(
    plan: &Plan,
    app: &Path,
    installed: Option<&Cache>,
    emit: bool,
    resolve: &mut crate::ResolveInput,
) -> Result<Collected, String> {
    let mut sources = Vec::new();
    let mut dynamic = Vec::new();
    for (site, node) in plan.view_nodes() {
        for bid in node.bindings.iter() {
            let b = plan.binding(bid);
            if !k::web_assets_binding(node.node_type as u32, b.kind as u32, b.id as u32).unwrap() {
                continue;
            }
            match crate::lowering::lower(plan, b.expr) {
                Ok(crate::lowering::Body {
                    value: crate::lowering::Expr::Text(s),
                    ..
                }) => sources.push(s),
                _ => dynamic.push((
                    b.expr,
                    crate::projection::enclosing_arm(plan, NodesId(site as u32)),
                )),
            }
        }
    }
    if !dynamic.is_empty() {
        sources.extend(dynamic_asset_sources(plan, &dynamic));
    }
    sources.extend(plan.faces.iter().map(|f| plan.str(f.source).to_owned()));
    let mut pool = String::new();
    let mut ends = vec![];
    for s in sources {
        pool.push_str(&s);
        ends.push(pool.len().try_into().unwrap());
    }
    let mut names = vec![0; 2 * ends.len()];
    let count = k::web_assets_collect(pool.as_bytes(), &ends, &mut names).unwrap();
    crate::image_call("collect");
    let mut result = Collected::default();
    let mut draft = Vec::new();
    let mut totals = [0; 2];
    for (index, pair) in names
        .chunks_exact(2)
        .take(count.try_into().unwrap())
        .enumerate()
    {
        let name = &pool[pair[0] as usize..][..pair[1] as usize];
        let prior = installed.and_then(|m| m.get(name));
        let old = prior.map(|a| a.stamp.wire()).unwrap_or_default();
        let known = prior.and_then(|a| a.dims).is_some();
        let emitted = prior.and_then(|a| a.emitted.as_ref()).is_some();
        let mut job = [0; 12];
        let mut path = PathBuf::new();
        let mut bytes = Vec::new();
        let mut stamp = None;
        let mut detail = String::new();
        let mut status =
            k::web_assets_begin(1, index as u32 + 1, name.as_bytes(), &mut job).unwrap();
        while status == 3 {
            let op = job[2];
            let effect = match op {
                1 => resolve(&app.join(name)).map(|p| path = p),
                2 | 4 => Stamp::read(&path, true).map(|s| stamp = Some(s)),
                3 => fs::read(&path).map(|b| bytes = b),
                _ => unreachable!(),
            };
            let failed = effect.is_err();
            if let Err(e) = effect {
                detail = e.to_string();
            }
            let row = stamp.map(|s| s.wire()).unwrap_or_default();
            status = k::web_assets_advance(
                job[0],
                job[1],
                job[3] as u32,
                failed as u32,
                bytes.len() as u64,
                app.as_os_str().as_encoded_bytes(),
                path.as_os_str().as_encoded_bytes(),
                &row,
                &old,
                known,
                emitted,
                emit,
                &mut job,
            )
            .unwrap();
        }
        if status == 5 {
            let mut msg = vec![0; name.len() + detail.len() + 200];
            let n =
                k::web_assets_error(job[4] as u32, name.as_bytes(), detail.as_bytes(), &mut msg)
                    .unwrap();
            msg.truncate(n.try_into().unwrap());
            return Err(String::from_utf8(msg).unwrap());
        }
        assert_eq!(status, 0);
        let save = k::web_assets_commit(emit, &mut totals, &job).unwrap();
        let fingerprint = match job[2] {
            5 => prior.unwrap().clone(),
            6 => {
                let mut facts = [0; 2];
                let mut buf = vec![0; name.len() + 77];
                let old = prior.map_or("", |a| &*a.digest);
                let len = if bytes.len() <= 1 << 20 {
                    k::web_assets_inspect(
                        name.as_bytes(),
                        &bytes,
                        old.as_bytes(),
                        &mut buf,
                        &mut facts,
                    )
                } else {
                    let mut state = [0; 8];
                    let mut offset = 0;
                    for window in bytes.chunks(1 << 20) {
                        let last = offset + window.len() == bytes.len();
                        assert_eq!(
                            crate::image_plan::web_assets_chunk(
                                window,
                                offset as u64,
                                last,
                                &mut state,
                                &mut buf
                            )
                            .unwrap(),
                            0
                        );
                        offset += window.len();
                    }
                    k::web_assets_finish(
                        name.as_bytes(),
                        old.as_bytes(),
                        crate::img_dims::decode_pair(&bytes),
                        &mut buf,
                        &mut facts,
                    )
                }
                .unwrap();
                crate::image_call("inspect");
                let (hex, published) = buf[..usize::try_from(len).unwrap()].split_at(64);
                let digest = String::from_utf8(hex.into()).unwrap();
                let published_path = String::from_utf8(published.into()).unwrap();
                let [pair, retain] = facts;
                assert_ne!(pair, u64::MAX, "invalid character boundary in SVG");
                let dims = Some((pair != 0).then_some(((pair >> 32) as u32, pair as u32)));
                let emitted = prior
                    .filter(|_| retain != 0)
                    .and_then(|a| a.emitted.clone());
                if save == 1 {
                    result.files.insert(published_path.clone(), bytes);
                }
                Fingerprint {
                    stamp: stamp.unwrap(),
                    digest,
                    published_path,
                    dims,
                    emitted,
                }
            }
            _ => unreachable!(),
        };
        draft.push(Some((name.into(), fingerprint)));
    }
    result.fingerprints = Cache::publish(pool, &names[..draft.len() * 2], draft);
    result.reads = totals[0].try_into().unwrap();
    result.hashed = totals[1].try_into().unwrap();
    Ok(result)
}
pub(crate) fn fingerprint(digest: &mut Sha256, assets: &Cache, inputs: &BTreeMap<String, Vec<u8>>) {
    for (name, asset) in assets {
        let mut frame = vec![0; name.len() + asset.digest.len() + 35];
        let n = k::web_assets_fingerprint(
            name.as_bytes(),
            asset.stamp.len,
            asset.digest.as_bytes(),
            inputs.contains_key(name),
            &mut frame,
        )
        .unwrap();
        digest.update(&frame[..n as usize]);
    }
}

impl Collected {
    fn table(&self) -> (Vec<(&String, &Fingerprint)>, Vec<u32>) {
        let data: Vec<_> = self.fingerprints.iter().collect();
        let mut rows = vec![];
        for (i, (_, fp)) in data.iter().enumerate() {
            let id = u32::try_from(i + 1).unwrap();
            let (state, w, h) = match fp.dims {
                None => (0, 0, 0),
                Some(None) => (1, 0, 0),
                Some(Some((w, h))) => (2, w, h),
            };
            rows.extend([id, id, state, w, h]);
        }
        (data, rows)
    }
    pub(crate) fn dims(&self) -> BTreeMap<String, (u32, u32)> {
        let (data, rows) = self.table();
        let mut out = vec![0; data.len() * 3];
        let n = usize::try_from(k::web_assets_dims(&rows, &mut out).unwrap()).unwrap();
        crate::image_call("dims");
        out[..3 * n]
            .chunks_exact(3)
            .map(|p| (data[p[0] as usize - 1].0.clone(), (p[1], p[2])))
            .collect()
    }
    pub(crate) fn urls(&self) -> BTreeMap<String, String> {
        let (data, rows) = self.table();
        let mut out = vec![0; data.len() * 2];
        let n = usize::try_from(k::web_assets_urls(&rows, &mut out).unwrap()).unwrap();
        crate::image_call("urls");
        out[..2 * n]
            .chunks_exact(2)
            .map(|p| {
                (
                    data[p[0] as usize - 1].0.clone(),
                    data[p[1] as usize - 1].1.published_path.clone(),
                )
            })
            .collect()
    }
}
