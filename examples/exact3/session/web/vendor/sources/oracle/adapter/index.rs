use ses_bindings as k;

#[derive(Clone, Debug)]
struct Index {
    index: k::SesSourceIndex,
    paths: Vec<k::SesSourcePath>,
    path_bytes: Vec<u8>,
    rows: Vec<u32>,
    bytes: Vec<u8>,
}

impl Index {
    fn new() -> Self {
        Self {
            index: Default::default(),
            paths: vec![],
            path_bytes: vec![],
            rows: vec![0; 2],
            bytes: vec![],
        }
    }
    fn insert(&mut self, name: &str, path: PathBuf, bytes: &[u8]) -> Option<PathBuf> {
        let count = self.rows[0];
        let p = loop {
            let at = k::ses_sources_accept(
                &mut self.rows,
                &mut self.bytes,
                name.as_bytes(),
                bytes,
                is_contract(&path),
            )
            .unwrap();
            if at != -1 {
                break usize::try_from(at).unwrap();
            }
            // Supply a new row only if all current row slots are live.
            if self.rows.len() < 2 + (count as usize + 1) * 7 {
                self.rows.resize(self.rows.len() * 2 + 7, 0);
            } else {
                let cap = (self.bytes.len() * 2 + 32).min(u32::MAX as usize);
                assert!(cap > self.bytes.len(), "graph exceeds a single K byte loan");
                self.bytes.resize(cap, 0);
            }
        };
        let rank = (p - 2) / 7;
        let replacing = count == self.rows[0];
        let previous = replacing.then(|| self.path_at(rank).to_owned());
        let key = path.as_os_str().as_encoded_bytes();
        self.paths.resize(self.rows[0] as usize, Default::default());
        self.path_bytes
            .resize(self.index.used as usize + key.len(), 0);
        assert!(k::ses_sources_path_add(
            &mut self.index,
            &mut self.paths,
            &mut self.path_bytes,
            rank.try_into().unwrap(),
            replacing,
            key
        )
        .unwrap());
        previous
    }
    fn path_rank(&self, path: &Path) -> Option<usize> {
        let id = k::ses_sources_path_rank(
            self.index,
            &self.paths,
            &self.path_bytes,
            path.as_os_str().as_encoded_bytes(),
        )
        .unwrap();
        id.checked_sub(1).map(|id| id as usize)
    }
    fn path_at(&self, rank: usize) -> &Path {
        use std::os::unix::ffi::OsStrExt;
        let r = self.paths[rank];
        Path::new(std::ffi::OsStr::from_bytes(
            &self.path_bytes[r.start as usize..(r.start + r.size) as usize],
        ))
    }
    fn lookup(&self, name: &str) -> Option<usize> {
        let row = k::ses_sources_find(&self.rows, &self.bytes, name.as_bytes()).unwrap();
        (row != 0).then_some(row as usize)
    }
    fn path(&self, name: &str) -> Option<&Path> {
        Some(self.path_at((self.lookup(name)? - 2) / 7))
    }
    fn name(&self, rank: usize) -> &str {
        let row = 2 + 7 * rank;
        let off = self.rows[row] as usize;
        std::str::from_utf8(&self.bytes[off..off + self.rows[row + 1] as usize]).unwrap()
    }
    fn revision(&self, name: &str) -> Option<&str> {
        let at = k::ses_sources_file(&self.rows, &self.bytes, name.as_bytes()).unwrap();
        if at < 0 {
            return Some("builtin");
        }
        if at == 0 {
            return None;
        }
        let off = self.rows[at as usize + 6] as usize;
        Some(std::str::from_utf8(&self.bytes[off..off + 16]).unwrap())
    }
    fn contracts(&self) -> impl Iterator<Item = (&str, &Path, Option<&str>)> {
        let mut cursor = 0;
        std::iter::from_fn(move || {
            cursor = k::ses_sources_contract(&self.rows, &self.bytes, cursor).unwrap();
            if cursor == 0 {
                return None;
            }
            let rank = (cursor as usize - 2) / 7;
            let name = self.name(rank);
            Some((name, self.path_at(rank), self.text(name)))
        })
    }
    fn digest(&self, only: bool) -> String {
        let mut dst = [0; 16];
        assert!(k::ses_sources_revision(&self.rows, &self.bytes, only, &mut dst).unwrap());
        String::from_utf8(dst.to_vec()).unwrap()
    }
    fn text(&self, file: &str) -> Option<&str> {
        let p = self.lookup(file)?;
        if self.rows[p + 4] == 0 {
            return None;
        }
        let start = self.rows[p + 2] as usize;
        let end = start + self.rows[p + 3] as usize;
        Some(std::str::from_utf8(&self.bytes[start..end]).unwrap())
    }
    fn check(
        &self,
        name: &str,
        path: &Path,
        edited: Option<&str>,
        design: Option<&str>,
    ) -> Result<(), String> {
        let mut result = Vec::new();
        let mut completed = false;
        let mut ok = false;
        loop {
            let mut dst = vec![0; name.len() + result.len() + 96];
            let code = k::ses_sources_check(
                &self.rows,
                &self.bytes,
                name.as_bytes(),
                edited.unwrap_or("").as_bytes(),
                design.unwrap_or("").as_bytes(),
                edited.is_some(),
                design.is_some(),
                path.extension().is_some_and(|e| e == "forma"),
                completed,
                ok,
                &result,
                &mut dst,
            )
            .unwrap();
            match code {
                -1 if !completed => {
                    let bytes = std::fs::read(path);
                    completed = true;
                    ok = bytes.is_ok();
                    result = bytes.unwrap_or_else(|e| e.to_string().into_bytes());
                }
                0 => return Ok(()),
                n if n > 0 => {
                    dst.truncate(n as usize);
                    return Err(String::from_utf8(dst).unwrap());
                }
                _ => panic!("invalid snapshot loan {code}"),
            }
        }
    }
}

impl Sources {
    pub fn check_files_except(&self, edited: Option<&str>) -> Result<(), String> {
        for rank in 0..self.index.index.count as usize {
            let path = self.index.path_at(rank);
            let name = self.index.name(rank);
            self.index
                .check(name, path, edited, self.design.as_deref())?;
        }
        Ok(())
    }
    pub fn verify(&self, revision: &str, file: &str) -> Result<(), String> {
        let mut dst = vec![0; file.len() + revision.len() + self.revision.len() + 128];
        let n = k::ses_sources_verify(
            revision.as_bytes(),
            self.revision.as_bytes(),
            file.as_bytes(),
            &mut dst,
        )
        .unwrap();
        if n == 0 {
            return Ok(());
        }
        dst.truncate(n.try_into().unwrap());
        Err(String::from_utf8(dst).unwrap())
    }
    pub fn text(&self, file: &str) -> Option<&str> {
        self.index.text(file)
    }
    pub fn resolve(&self, id: &Identity) -> Result<Place, StaleSelection> {
        let call = id.call.as_ref();
        let current = call
            .map(|c| self.file_revision(&c.place.file).unwrap_or("missing"))
            .unwrap_or("");
        let prior = call.map(|c| c.revision.as_str()).unwrap_or("");
        let revision = self.file_revision(&id.place.file).unwrap_or("missing");
        let mut unique = 0;
        let mut literal = 0;
        let mut found = None;
        loop {
            match k::ses_sources_resolve(
                call.is_some(),
                id.use_id.is_some(),
                current.as_bytes(),
                prior.as_bytes(),
                call.and_then(|c| c.slice.as_ref()).is_some(),
                unique,
                revision.as_bytes(),
                id.revision.as_bytes(),
                id.anchor.is_some(),
                literal,
            )
            .unwrap()
            {
                1 => {
                    let c = call.unwrap();
                    unique = 1 + u32::from(self.unique_slice(&c.place) == c.slice.as_deref());
                }
                2 => {
                    return Err(StaleSelection::use_changed(
                        &call.unwrap().place,
                        prior,
                        current,
                    ))
                }
                3 => return Err(StaleSelection::new(id, "caller identity unavailable")),
                4 => return Ok(id.place.clone()),
                5 => {
                    let (name, kind) = id.anchor.as_ref().unwrap();
                    found = self.literal(name);
                    literal =
                        1 + u32::from(found.as_ref().is_some_and(|(_, actual)| actual == kind));
                }
                6 => return Ok(found.unwrap().0),
                7 => return Err(StaleSelection::new(id, revision)),
                _ => unreachable!(),
            }
        }
    }
}

impl Sources {
    pub fn mounted_identity(&self, found: &Found) -> Result<Identity, String> {
        let node = &found.node;
        let instance = found.site.instance.as_ref();
        let file = instance.and_then(|i| i.file.as_deref());
        let mut dst = [0; 96];
        let n = k::ses_sources_mounted(
            &self.index.rows,
            &self.index.bytes,
            found.file.as_bytes(),
            node.keys.is_some(),
            node.use_id.is_some(),
            node.use_id.unwrap_or_default(),
            instance.is_some(),
            instance.map_or(0, |i| i.use_id),
            file.is_some(),
            file.unwrap_or_default().as_bytes(),
            &mut dst,
        )
        .unwrap();
        if n != 0 {
            return Err(String::from_utf8(dst[..usize::try_from(n).unwrap()].to_owned()).unwrap());
        }
        let mut id = self
            .identity(
                found.place(),
                node.keys.clone().unwrap(),
                node.test_id.as_deref(),
            )
            .unwrap();
        if let Some(call) = instance {
            let place = Place {
                file: file.unwrap().into(),
                start: call.source.start,
                end: call.source.end,
            };
            id.use_id = Some(call.use_id);
            id.call = Some(self.caller(place).unwrap());
        }
        Ok(id)
    }
}
