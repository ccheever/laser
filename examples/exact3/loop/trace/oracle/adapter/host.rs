fn snapshot(
    root: &Path,
    scratch: &Path,
    id: &[u8],
    store: &mut native::host::Session,
) -> Result<(), String> {
    use std::os::unix::fs::MetadataExt;
    let mut dirs = vec![Some(root.join("target"))];
    let mut pending = vec![0; 16];
    let mut action = k::lo_trace_directory(0, 0, &mut pending).unwrap();
    while action != 0 {
        assert_eq!(action, 1);
        let dir = dirs[pending[1] as usize].take().unwrap();
        for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            let inside = path.strip_prefix(scratch).ok();
            let relative = inside
                .unwrap_or_else(|| path.strip_prefix(root).unwrap())
                .to_string_lossy();
            let mut buf = vec![0; space(relative.len() + id.len() + 32)];
            let n =
                k::lo_trace_snapshot(inside.is_some(), relative.as_bytes(), id, &mut buf).unwrap();
            if n == u32::MAX {
                continue;
            }
            let meta = entry
                .metadata()
                .map_err(|e| format!("{}: {e}", path.display()))?;
            let event = if meta.is_dir() { 2 } else { 3 };
            let handle = u32::try_from(dirs.len()).unwrap();
            let mut next = k::lo_trace_directory(event, handle, &mut pending).unwrap();
            if next == 4 {
                pending.resize(space(pending.len() * 2), 0);
                next = k::lo_trace_directory(event, handle, &mut pending).unwrap();
            }
            if next == 2 {
                dirs.push(Some(path));
            } else {
                assert_eq!(next, 3);
                meta.modified().map_err(|e| e.to_string())?;
                append(store, &buf[..n as usize]);
                assert!(store
                    .observe(0, meta.mtime() as u64, meta.mtime_nsec() as u64, meta.len())
                    .unwrap());
            }
        }
        action = k::lo_trace_directory(1, 0, &mut pending).unwrap();
    }
    Ok(())
}

const PAGE: usize = 1 << 20;
fn append(store: &mut native::host::Session, data: &[u8]) {
    for chunk in data.chunks(PAGE) {
        assert!(store.append(0, chunk).unwrap());
    }
}
fn read_text(store: &mut native::host::Session, n: usize) -> Vec<u8> {
    let mut bytes = vec![0; n];
    for (i, chunk) in bytes.chunks_mut(PAGE).enumerate() {
        assert!(store.read_text(0, (i * PAGE) as u32, chunk).unwrap());
    }
    bytes
}

pub(super) struct Capture {
    scratch: PathBuf,
    store: native::host::Session,
}

impl Capture {
    pub fn begin(
        root: &Path,
        guard: &mut Guard,
        id: String,
        (command, build_prepare): (String, Option<&str>),
    ) -> Result<Self, String> {
        let scratch = guard.directory().to_path_buf();
        let mut store = native::host::Session::new(1).unwrap();
        store.create(0).unwrap();
        append(&mut store, id.as_bytes());
        append(&mut store, command.as_bytes());
        append(&mut store, build_prepare.unwrap_or_default().as_bytes());
        assert!(store
            .begin(
                0,
                id.len().try_into().unwrap(),
                command.len().try_into().unwrap(),
                build_prepare.is_some()
            )
            .unwrap());
        step(3, &[], |phase| {
            match phase {
                16 => {
                    let path = scratch.join("simctl-trace");
                    fs::File::create(&path).map_err(|e| e.to_string())?;
                    guard.simctl_trace = Some(path);
                }
                17 => snapshot(root, &scratch, id.as_bytes(), &mut store)?,
                _ => unreachable!(),
            }
            Ok((0, 0))
        })?;
        assert!(store.boundary(0).unwrap());
        Ok(Self { scratch, store })
    }
    pub fn finish(mut self, root: &Path, reserved: Option<usize>) -> Result<Observation, String> {
        let mut events = String::new();
        step(4, &[], |phase| {
            match phase {
                18 => {
                    let n = self.store.id_size(0).unwrap();
                    let id = read_text(&mut self.store, n as usize);
                    snapshot(root, &self.scratch, &id, &mut self.store)?
                }
                19 => {
                    events = fs::read_to_string(self.scratch.join("simctl-trace"))
                        .map_err(|e| e.to_string())?
                }
                _ => unreachable!(),
            }
            Ok((0, 0))
        })?;
        let size = self.store.size(0).unwrap();
        let mut meta = vec![0; 4 + 4 * (size >> 32) as usize];
        assert!(self.store.finish(0, &mut meta[..4]).unwrap());
        for (i, chunk) in meta[4..].chunks_mut(PAGE).enumerate() {
            assert!(self
                .store
                .read_stats(0, (i * (PAGE / 4)) as u32, chunk)
                .unwrap());
        }
        let mut text = read_text(&mut self.store, size as u32 as usize);
        let offset = text.len() as u32;
        text.extend(events.as_bytes());
        let mut w = vec![0; space(19 + (size >> 32) as usize + events.len())];
        let mut scratch = vec![0; space(128 + text.len() * 6 + w.len() * 3)];
        let mut hash = [0; 64];
        let n = k::lo_trace_seal(
            &meta,
            &text,
            offset,
            reserved.is_some(),
            reserved.unwrap_or_default() as u64,
            &mut w,
            &mut scratch,
            &mut hash,
        )
        .unwrap();
        assert_ne!(n, 0);
        text.extend(hash);
        w.truncate(n as usize);
        #[cfg(test)]
        return Ok(Observation::unpack(&w, &text));
        #[cfg(not(test))]
        Ok(Observation(w, text))
    }
}

#[derive(Default)]
struct Output {
    text: Vec<u8>,
    bytes: Vec<u8>,
    result: Vec<u64>,
}
impl Output {
    fn publish(&mut self, mut table: Table, commands: &[Command]) -> u64 {
        let mut labels = vec![];
        let mut dispatch = vec![];
        for c in commands {
            let names = span(labels.len(), c.units.len());
            labels.extend(c.units.iter().map(|s| put(&mut table.text, s)));
            let (first, base) = if let Some(obs) = &c.apple_trace {
                let position = (table.words.len() as u64, table.text.len() as u64);
                #[cfg(test)]
                let (words, text) = obs.pack();
                #[cfg(not(test))]
                let (words, text) = (&obs.0, &obs.1);
                table.words.extend(words);
                table.text.extend(text);
                position
            } else {
                (u64::MAX, 0)
            };
            dispatch.extend([
                put(&mut table.text, &c.status),
                put(&mut table.text, &c.command),
                names,
                c.apple_trace_request
                    .as_deref()
                    .map_or(u64::MAX, |v| put(&mut table.text, v)),
                c.log_tail
                    .as_deref()
                    .map_or(u64::MAX, |v| put(&mut table.text, v)),
                first,
                base,
                c.seconds.to_bits(),
                c.build_seconds.to_bits(),
                c.processor_seconds.to_bits(),
            ]);
        }
        self.text = table.text;
        let mut ids = vec![0; table.count as usize + commands.len()];
        self.bytes.resize(
            space(256 + self.text.len() * 6 + table.words.len() * 12 + 128 * commands.len()),
            0,
        );
        self.result
            .resize(space(32 + 48 * commands.len() + 2 * table.words.len()), 0);
        assert!(k::lo_trace_publish_table(
            &table.words,
            table.count,
            &dispatch,
            &labels,
            &self.text,
            &mut ids,
            &mut self.result,
            &mut self.bytes
        )
        .unwrap());
        self.result[0]
    }
    fn file(&self) -> &[u8] {
        let span = self.result[1];
        let start = (span >> 32) as usize;
        &self.bytes[start..start + span as u32 as usize]
    }
    // Value constructors mirror K's tokens. The schema, key strings,
    // null policy and array order are supplied by K.
    fn value(&self, cursor: &mut usize, elapsed: f64) -> Value {
        let tag = self.result[*cursor];
        *cursor += 1;
        let mut word = || {
            let w = self.result[*cursor];
            *cursor += 1;
            w
        };
        match tag {
            0 => Value::Null,
            1 | 2 => Value::Bool(tag == 1),
            3 => Value::from(word()),
            4 => Value::from(f64::from_bits(word())),
            5 => Value::String(get(&self.text, word())),
            6 => Value::String(get(&self.bytes, word())),
            7 => {
                let mut map = serde_json::Map::new();
                while self.result[*cursor] != 9 {
                    let Value::String(key) = self.value(cursor, elapsed) else {
                        unreachable!()
                    };
                    map.insert(key, self.value(cursor, elapsed));
                }
                *cursor += 1;
                Value::Object(map)
            }
            8 => {
                let mut list = vec![];
                while self.result[*cursor] != 9 {
                    list.push(self.value(cursor, elapsed))
                }
                *cursor += 1;
                Value::Array(list)
            }
            10 => Value::from(elapsed),
            _ => unreachable!(),
        }
    }
}
pub fn refresh_apple_trace(root: &Path, ids: &[String]) -> Result<Value, String> {
    let mut root = root.to_path_buf();
    let mut lock = None;
    let mut text = None;
    let mut observations = Table::default();
    let mut units = None;
    let mut commands = vec![];
    let mut timings = None;
    let mut start = None;
    let mut report = Output::default();
    let mut file = None;
    let mut written = 0;
    let input = [
        (cfg!(target_os = "macos") as u64).to_le_bytes(),
        (ids.len() as u64).to_le_bytes(),
    ]
    .concat();
    step(5, &input, |phase| {
        match phase {
            1 => root = root.canonicalize().map_err(|e| e.to_string())?,
            2 => lock = Some(super::storage::lock(&root)?),
            3 => {
                text = crate::units::read(&root, FILE)?;
                if let Some(t) = &text {
                    observations = decode(t.as_bytes())?;
                }
            }
            4 => {
                let u = Units::load(&root, None)?;
                commands = commands_in(&u, Platform::Macos, Tier::All);
                units = Some(u);
            }
            5 => timings = Some(timings::Timings::load(&root)?),
            6 => {
                let u = units.as_ref().unwrap();
                let jobs = jobs_with_timings(u, &commands, timings.as_ref().unwrap());
                let requested: Vec<_> = request(u, &mut commands, ids)?
                    .into_iter()
                    .map(|v| v as u32)
                    .collect();
                let mut edges = vec![];
                let mut parents = vec![];
                for j in jobs {
                    edges.push(span(parents.len(), j.after.len()));
                    parents.extend(j.after.iter().map(|&i| i as u32));
                }
                let mut selected = vec![0; commands.len()];
                assert!(k::lo_trace_needed(&requested, &edges, &parents, &mut selected).unwrap());
                commands = commands
                    .drain(..)
                    .zip(selected)
                    .filter_map(|(mut cmd, flag)| {
                        if flag == 0 {
                            return None;
                        }
                        cmd.status = "not_started".into();
                        Some(cmd)
                    })
                    .collect();
            }
            7 => {
                let now = Instant::now();
                start = Some(now);
                let u = units.as_ref().unwrap();
                let layout = Dispatch::with_timings(&root, u, &commands, timings.take().unwrap());
                dispatch(
                    &root,
                    u,
                    &mut commands,
                    now,
                    (1, 1),
                    ProcessorClass::Uncalibrated,
                    layout,
                );
            }
            8 => {
                return Ok((
                    report.publish(std::mem::take(&mut observations), &commands),
                    0,
                ))
            }
            9 => {
                let fresh = crate::units::read(&root, FILE)?;
                let mut err = vec![0; 256];
                let n = k::lo_trace_unchanged(
                    text.is_some(),
                    fresh.is_some(),
                    text.as_deref().unwrap_or("").as_bytes(),
                    fresh.as_deref().unwrap_or("").as_bytes(),
                    &mut err,
                )
                .unwrap();
                if n != 0 {
                    return Err(sized(err, n));
                }
            }
            10 => {
                file = Some(
                    tempfile::NamedTempFile::new_in(root.join(FILE).parent().unwrap())
                        .map_err(|e| e.to_string())?,
                )
            }
            11 => {
                let bytes = report.file();
                file.as_mut()
                    .unwrap()
                    .write_all(bytes)
                    .map_err(|e| e.to_string())?;
                written = bytes.len() as u64;
            }
            12 => {
                file.take()
                    .unwrap()
                    .persist(root.join(FILE))
                    .map_err(|e| e.to_string())?;
                return Ok((0, written));
            }
            13 => drop(file.take()),
            14 => drop(lock.take()),
            _ => unreachable!(),
        }
        Ok((0, 0))
    })?;
    let mut cursor = 3;
    let value = report.value(&mut cursor, start.unwrap().elapsed().as_secs_f64());
    assert_eq!(cursor, 3 + report.result[2] as usize);
    Ok(value)
}
