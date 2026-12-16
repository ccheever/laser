#[allow(dead_code, unused_imports)]
mod k {
    include!(concat!(env!("QUEUE_BUILD"), "/abi/queue.rs"));
}

fn text(mut writer: impl FnMut(&mut [u8]) -> Result<u64, k::LaserError>) -> String {
    let mut data = vec![0; 256];
    let n = writer(&mut data).unwrap();
    assert!(n <= u32::MAX as u64, "queue output too large");
    if n > data.len() as u64 {
        data.resize(n as usize, 0);
        assert_eq!(writer(&mut data).unwrap(), n);
    }
    data.truncate(n as usize);
    String::from_utf8(data).unwrap()
}

fn render(code: u32, fields: &[&str]) -> String {
    let arg = |i: usize| fields.get(i).copied().unwrap_or("").as_bytes();
    text(|dst| k::lo_queue_render(code, arg(0), arg(1), arg(2), arg(3), dst))
}

fn args(code: u32, fields: &[&str]) -> Result<Vec<String>, String> {
    if fields.iter().any(|x| x.contains('\0')) {
        return Err(std::io::Error::from(std::io::ErrorKind::InvalidInput).to_string());
    }
    Ok(render(code, fields)
        .split('\0')
        .map(str::to_owned)
        .collect())
}

fn trimmed(s: &str, both: bool) -> &str {
    let span = k::lo_queue_trim(s.as_bytes()).unwrap();
    let start = (span >> 32) as usize;
    let end = start + (span as u32 as usize);
    let end = if start == s.len() { 0 } else { end };
    if both && start == s.len() {
        return "";
    }
    &s[if both { start } else { 0 }..end]
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let command: Vec<_> = std::iter::once("git").chain(args.iter().copied()).collect();
    capture(root, &command, &[], None).map(|s| trimmed(&s, false).to_owned())
}

fn invoke(root: &Path, code: u32, fields: &[&str]) -> Result<String, String> {
    let words = args(code, fields)?;
    git(root, &words.iter().map(String::as_str).collect::<Vec<_>>())
}

fn options_input(o: &SubmitOptions, tip: bool) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    let fields = [
        Some(o.root.as_os_str().as_bytes()),
        Some(o.branch.as_bytes()),
        Some(o.message.as_bytes()),
        Some(o.owner.as_bytes()),
        o.owner_override.as_deref().map(str::as_bytes),
        Some(o.cache.as_os_str().as_bytes()),
        o.deny.as_ref().map(|p| p.as_os_str().as_bytes()),
    ];
    let mut words = [0u64; 22];
    words[7] = tip as u64;
    let mut pool = Vec::new();
    for (i, v) in fields.into_iter().enumerate() {
        words[i] = if v.is_some() {
            i as u64
        } else {
            u32::MAX as u64
        };
        let bytes = v.unwrap_or_default();
        words[8 + 2 * i] = pool.len() as u64;
        words[9 + 2 * i] = bytes.len() as u64;
        pool.extend_from_slice(bytes);
    }
    words
        .into_iter()
        .flat_map(u64::to_le_bytes)
        .chain(pool)
        .collect()
}

fn paths(mode: u32, list: &str) -> impl Iterator<Item = (u32, &str, usize)> {
    let mut cursor = [0; 5];
    std::iter::from_fn(move || {
        let tag = k::lo_queue_walk(mode, list.as_bytes(), &mut cursor).unwrap();
        assert_ne!(tag, u32::MAX);
        let start = cursor[2] as usize;
        (tag != 0).then(|| {
            (
                tag,
                &list[start..start + cursor[3] as usize],
                cursor[4] as usize,
            )
        })
    })
}

fn revision_text(root: &Path, revision: &str, path: &str) -> Result<String, String> {
    if invoke(root, 51, &[revision, path])?.is_empty() {
        return Ok(String::new());
    }
    let words = args(52, &[revision, path])?;
    capture(root, &["git", &words[0], &words[1]], &[], None)
}

fn union(
    root: &Path,
    list: &str,
    revisions: [&str; 4],
    refusals: &mut Payload,
) -> Result<(), String> {
    let mut words = args(50, &[revisions[1]])?;
    words.extend(paths(2, list).map(|(_, p, _)| p.to_owned()));
    let attrs = git(root, &words.iter().map(String::as_str).collect::<Vec<_>>())?;
    let work = Default::default();
    for (kind, path, _) in paths(3, &attrs) {
        let responses = revisions.map(|rev| match kind {
            2 | 3 => [RECORD_PATHS, REPLAY_PATHS][kind as usize - 2]
                .in_revision(root, rev, false, &work, None)
                .map(|(_, t)| t),
            _ => revision_text(root, rev, path),
        });
        let parts = match responses.into_iter().collect::<Result<Vec<_>, _>>() {
            Ok(x) => x,
            Err(e) => {
                refusals.push(e);
                continue;
            }
        };
        let [base, main, tip, output]: [&str; 4] = std::array::from_fn(|i| parts[i].as_str());
        let pool = parts.concat();
        let a = base.len() as u32;
        let b = a + main.len() as u32;
        let c = b + tip.len() as u32;
        let reason = text(|dst| k::lo_queue_union(pool.as_bytes(), a, b, c, dst));
        if !reason.is_empty() {
            refusals.push(render(76, &[path, &reason]));
        } else if k::lo_queue_timing_conflict(
            kind,
            base.as_bytes(),
            main.as_bytes(),
            tip.as_bytes(),
        )
        .unwrap()
        {
            for reason in
                crate::hourly::timings::concurrent_conflicts(base, main, tip, output, path)
            {
                refusals.push(render(76, &[path, &reason]));
            }
        }
    }
    Ok(())
}

fn interrupted(e: &str) -> bool {
    k::lo_queue_kind(e.as_bytes()).unwrap() == 2
}

#[derive(Default)]
struct Packages {
    rows: Vec<u64>,
    pool: Vec<u8>,
}

impl Packages {
    fn get(&self, name: &str) -> Option<String> {
        let span = k::lo_queue_package(&self.rows, &self.pool, name.as_bytes()).unwrap();
        if span == u64::MAX {
            return None;
        }
        let start = (span >> 32) as usize;
        Some(String::from_utf8(self.pool[start..start + span as u32 as usize].to_vec()).unwrap())
    }
    fn add(&mut self, directory: &str, doc: &str) -> Result<(), String> {
        let mut size = 256;
        loop {
            self.rows.resize(self.rows.len().max(size), 0);
            self.pool.resize(self.pool.len().max(size), 0);
            let mut dst = vec![0; size];
            let status = k::lo_queue_manifest(
                doc.as_bytes(),
                directory.as_bytes(),
                &mut vec![0; size],
                &mut vec![0; size],
                &mut self.rows,
                &mut self.pool,
                &mut dst,
            )
            .unwrap();
            match status {
                0..=2 => return Ok(()),
                3 => {
                    assert!(size < u32::MAX as usize);
                    size = (size * 2).min(u32::MAX as usize);
                }
                _ => {
                    dst.truncate(status as u32 as usize);
                    return Err(String::from_utf8(dst).unwrap());
                }
            }
        }
    }
}

fn manifests(root: &Path, rev: &str, refusals: &mut Payload) -> Result<Packages, String> {
    let mut map = Packages::default();
    let listing = invoke(root, 53, &[rev])?;
    for (_, file, n) in paths(4, &listing) {
        let directory = if n == u32::MAX as usize {
            "."
        } else {
            &file[..n]
        };
        if let Err(e) = invoke(root, 52, &[rev, file]).and_then(|s| {
            map.add(directory, &s)
                .map_err(|e| render(85, &[file, rev, &e]))
        }) {
            if interrupted(&e) {
                return Err(e);
            }
            refusals.push(e);
        }
    }
    Ok(map)
}

fn authorize(
    root: &Path,
    main: &str,
    tree: &str,
    tip: &str,
    owner: &str,
    refusals: &mut Payload,
) -> Result<(), String> {
    let changed = invoke(root, 14, &[main, tree])?;
    let mut units = false;
    for (tag, file, _) in paths(1, &changed) {
        units |= tag == 3;
        let result = revision_text(root, tree, file).and_then(|s| {
            if s.is_empty() {
                Ok(())
            } else if tag == 1 {
                crate::checks::check_schema(file, &s)
            } else {
                crate::units::check_schema(file, &s)
            }
        });
        if let Err(e) = result {
            if interrupted(&e) {
                return Err(e);
            }
            refusals.push(e);
        }
    }
    let read_owners = |rev: &str| Owners::parse(&invoke(root, 54, &[rev])?);
    let owners = match read_owners(main) {
        Ok(o) => o,
        Err(e) if interrupted(&e) => return Err(e),
        Err(e) => {
            refusals.push(e);
            return Ok(());
        }
    };
    let merged = read_owners(tree).map_err(|e| refusals.push(e)).ok();
    let packages = if units {
        [
            manifests(root, main, refusals)?,
            manifests(root, tree, refusals)?,
        ]
    } else {
        Default::default()
    };
    for (_, path, _) in paths(2, &changed) {
        let read = |rev: &str| revision_text(root, rev, path);
        let texts = if owners.shared_file(path) {
            [read(main), read(tree)]
        } else {
            [Ok(String::new()), Ok(String::new())]
        };
        for row in owners.authorize(
            path,
            texts,
            merged.as_ref(),
            || read(tip),
            |name, old| packages[usize::from(!old)].get(name),
        ) {
            let failed = row.is_err();
            let (label, allowed) = row.unwrap_or_else(|e| (e, String::new()));
            match k::lo_queue_row(
                failed,
                false,
                label.as_bytes(),
                allowed.as_bytes(),
                owner.as_bytes(),
            )
            .unwrap()
            {
                0 => refusals.add(1, &label, false),
                1 => refusals.add(2, &render(69, &[&label, owner]), false),
                2 => refusals.push(label),
                3 => return Err(label),
                _ => unreachable!(),
            }
        }
    }
    Ok(())
}
// The backing stays initialized between effects. All row and byte counts,
// classification, ordering, timing and writes are owned by K.
struct Payload {
    rows: Vec<u64>,
    pool: Vec<u8>,
}

fn grow<T: Copy + Default>(dst: &mut Vec<T>) {
    let next = dst.len().saturating_mul(2).max(256).min(u32::MAX as usize);
    assert!(next > dst.len(), "queue projection exhausted");
    dst.resize(next, T::default());
}

impl Payload {
    fn new() -> Self {
        Self {
            rows: vec![0; 16],
            pool: Vec::new(),
        }
    }

    fn add(&mut self, kind: u32, value: &str, overridden: bool) {
        loop {
            match k::lo_queue_add(
                kind,
                overridden,
                value.as_bytes(),
                &mut self.rows,
                &mut self.pool,
            )
            .unwrap()
            {
                0 => return,
                1 => grow(&mut self.rows),
                2 => grow(&mut self.pool),
                _ => panic!("invalid payload projection"),
            }
        }
    }

    fn push(&mut self, reason: String) {
        self.add(0, &reason, false);
    }

    fn summary(&self) -> Option<String> {
        let s = text(|dst| k::lo_queue_summary(self.rows[2] as u32, dst));
        (!s.is_empty()).then_some(s)
    }

    fn items(&self, kind: u32) -> impl Iterator<Item = String> + '_ {
        let mut cursor = [0u32];
        std::iter::from_fn(move || {
            let mut dst = vec![0; 256];
            loop {
                let n =
                    k::lo_queue_next(kind, &self.rows, &self.pool, &mut cursor, &mut dst).unwrap();
                if n == u64::MAX {
                    return None;
                }
                assert!(n <= u32::MAX as u64);
                if n <= dst.len() as u64 {
                    dst.truncate(n as usize);
                    return Some(String::from_utf8(dst).unwrap());
                }
                dst.resize(n as usize, 0);
            }
        })
    }

    fn json(&self, code: u32, value: &str) -> Vec<u8> {
        let mut dst = vec![0; 256];
        loop {
            let n =
                k::lo_queue_json(code, &self.rows, &self.pool, value.as_bytes(), &mut dst).unwrap();
            if n <= dst.len() as u64 {
                dst.truncate(n as usize);
                return dst;
            }
            assert!(n <= 1u64 << 32);
            grow(&mut dst);
        }
    }

    fn stamp(&mut self, phase: &mut Instant, tag: u32) {
        let elapsed = phase.elapsed();
        assert!(k::lo_queue_stamp(
            tag,
            elapsed.as_secs(),
            elapsed.subsec_nanos(),
            &mut self.rows
        )
        .unwrap());
        *phase = Instant::now();
    }

    fn qualification(
        &self,
        o: &SubmitOptions,
        v: &QueueVerdict,
        main: &str,
        candidate: &str,
        submitted: &str,
        wall: u64,
    ) -> Result<String, String> {
        // Gate-owned report, costs and misses still cross the missing gate codec.
        let fields = [
            self.json(1, ""),
            serde_json::to_vec(&serde_json::json!(v.budget_misses)).map_err(|e| e.to_string())?,
            serde_json::to_vec(&serde_json::json!(v.cost)).map_err(|e| e.to_string())?,
            serde_json::to_vec(&serde_json::json!(v.gate)).map_err(|e| e.to_string())?,
            self.json(4, std::env::consts::ARCH),
            self.json(4, std::env::consts::OS),
            self.json(2, ""),
            self.json(4, &o.owner),
            o.owner_override
                .as_deref()
                .map_or_else(|| self.json(5, ""), |s| self.json(4, s)),
            self.json(4, main),
            self.json(3, ""),
            self.json(4, candidate),
            self.json(4, submitted),
        ];
        let mut values = Vec::new();
        let spans = fields.map(|field| {
            let word = ((values.len() as u64) << 32) | field.len() as u64;
            values.extend_from_slice(&field);
            word
        });
        Ok(text(|dst| k::lo_queue_record(&values, &spans, wall, dst)))
    }
}
