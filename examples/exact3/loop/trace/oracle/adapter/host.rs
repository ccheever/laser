#[derive(Default)]
struct Snapshot {
    text: Vec<u8>,
    files: Vec<u64>,
}

fn snapshot(root: &Path, scratch: &Path, id: &str, files: &mut Snapshot) -> Result<(), String> {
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
            let n = k::lo_trace_snapshot(
                inside.is_some(),
                relative.as_bytes(),
                id.as_bytes(),
                &mut buf,
            )
            .unwrap();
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
                let name = put(&mut files.text, &sized(buf, n));
                files.files.extend([
                    name,
                    meta.mtime() as u64,
                    meta.mtime_nsec() as u64,
                    meta.len(),
                ]);
            }
        }
        action = k::lo_trace_directory(1, 0, &mut pending).unwrap();
    }
    Ok(())
}

pub(super) struct Capture {
    row: Observation,
    scratch: PathBuf,
    before: Snapshot,
}

impl Capture {
    pub fn begin(
        root: &Path,
        guard: &mut Guard,
        id: String,
        (command, build_prepare): (String, Option<&str>),
    ) -> Result<Self, String> {
        let scratch = guard.directory().to_path_buf();
        let mut before = Snapshot::default();
        step(3, &[], |phase| {
            match phase {
                16 => {
                    let path = scratch.join("simctl-trace");
                    fs::File::create(&path).map_err(|e| e.to_string())?;
                    guard.simctl_trace = Some(path);
                }
                17 => snapshot(root, &scratch, &id, &mut before)?,
                _ => unreachable!(),
            }
            Ok((0, 0))
        })?;
        Ok(Self {
            row: Observation {
                id,
                command,
                build_prepare: build_prepare.map(str::to_owned),
                ..Default::default()
            },
            scratch,
            before,
        })
    }
    pub fn finish(mut self, root: &Path, reserved: Option<usize>) -> Result<Observation, String> {
        let before = self.before.files.len() / 4;
        let mut events = String::new();
        step(4, &[], |phase| {
            match phase {
                18 => snapshot(root, &self.scratch, &self.row.id, &mut self.before)?,
                19 => {
                    events = fs::read_to_string(self.scratch.join("simctl-trace"))
                        .map_err(|e| e.to_string())?
                }
                _ => unreachable!(),
            }
            Ok((0, 0))
        })?;
        let mut writes = vec![0; self.before.files.len() / 4];
        let n = k::lo_trace_delta(
            &self.before.text,
            &self.before.files,
            before as u32,
            &mut writes,
        )
        .unwrap();
        self.row.writes = writes[..n as usize]
            .iter()
            .map(|&s| get(&self.before.text, s))
            .collect();
        let mut result = vec![0; space(events.len() + 3)];
        assert!(k::lo_trace_events(
            events.as_bytes(),
            reserved.is_some(),
            reserved.unwrap_or_default() as u64,
            &mut result
        )
        .unwrap());
        self.row.slots = (result[0] != 0).then_some(result[1] as usize);
        self.row.simctl = (result[2] != 0).then(|| {
            result[3..3 + result[2] as usize]
                .iter()
                .map(|&s| get(events.as_bytes(), s))
                .collect()
        });
        self.row.recording = self.row.recording();
        Ok(self.row)
    }
}

pub fn refresh_apple_trace(root: &Path, ids: &[String]) -> Result<Value, String> {
    let mut root = root.to_path_buf();
    let mut lock = None;
    let mut text = None;
    let mut observations = Vec::new();
    let mut units = None;
    let mut commands = vec![];
    let mut timings = None;
    let mut start = None;
    let mut failures = vec![];
    let mut refreshed = vec![];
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
                    observations = parse(t.as_bytes())?;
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
                for cmd in commands.drain(..) {
                    let mut buf = vec![];
                    let ids: Vec<_> = observations.iter().map(|r| put(&mut buf, &r.id)).collect();
                    let id = cmd.apple_trace.as_ref().map_or(0, |r| put(&mut buf, &r.id));
                    let mut action = [0; 2];
                    let mut reason = vec![0; 128];
                    let n = k::lo_trace_outcome(
                        cmd.status.as_bytes(),
                        cmd.apple_trace.is_some(),
                        cmd.apple_trace_request.is_some(),
                        cmd.log_tail.is_some(),
                        &buf,
                        &ids,
                        id,
                        &mut action,
                        &mut reason,
                    )
                    .unwrap();
                    match action[0] {
                        0=>(),
                        1|2=>{
                            let why=if action[0]==1{cmd.status}else{cmd.log_tail.unwrap()};
                            failures.push(json!({"unit":cmd.units.join(", "),"command":cmd.command,"reason":why}));
                        }
                        3=>{
                            let row=cmd.apple_trace.unwrap();
                            refreshed.push(json!({"id":row.id,"writes":row.writes.len(),"simctl":row.simctl,"slots":row.slots,"seconds":cmd.seconds,"build_seconds":cmd.build_seconds,"processor_seconds":cmd.processor_seconds}));
                            let i=action[1] as usize;
                            if i==observations.len(){observations.push(row)}else{observations[i]=row}
                        }
                        4=>failures.push(json!({"unit":cmd.apple_trace_request.unwrap(),"command":cmd.command,"reason":sized(reason,n)})),
                        _=>unreachable!(),
                    }
                }
                return Ok((failures.len() as u64, 0));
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
                let file = file.as_mut().unwrap();
                let mut write = |s: &[u8]| -> Result<(), String> {
                    file.write_all(s).map_err(|e| e.to_string())?;
                    written += s.len() as u64;
                    Ok(())
                };
                let count = u32::try_from(observations.len()).unwrap();
                let mut sep = [0; 3];
                for i in 0..=count {
                    let n = k::lo_trace_frame(i, count, &mut sep).unwrap();
                    write(&sep[..n as usize])?;
                    if let Some(row) = observations.get(i as usize) {
                        write(&row.pretty())?;
                    }
                }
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
    Ok(
        json!({"schema":1,"passed":failures.is_empty(),"failures":failures,"seconds":start.unwrap().elapsed().as_secs_f64(),"observations":refreshed}),
    )
}
