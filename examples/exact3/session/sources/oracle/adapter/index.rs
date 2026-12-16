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
            self.index.check(name, path, edited, self.design())?;
        }
        Ok(())
    }
    pub fn verify(&self, revision: &str, file: &str) -> Result<(), String> {
        let mut dst = vec![0; file.len() + revision.len() + self.revision().len() + 128];
        let n = k::ses_sources_verify(
            revision.as_bytes(),
            self.revision().as_bytes(),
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

impl Sources {
    pub fn publication_contract_revision(&self) -> Result<String, String> {
        let mut dst = vec![0; 73];
        loop {
            let n = k::ses_sources_publish(&self.index.rows, &self.index.bytes, &mut dst).unwrap();
            if n == 0 {
                let cap = (self.index.rows[1] as usize + 64).min(u32::MAX as usize);
                assert!(cap > dst.len(), "publication allocation refused");
                dst.resize(cap, 0);
                continue;
            }
            dst.truncate(n.unsigned_abs() as usize);
            let text = String::from_utf8(dst).unwrap();
            return if n > 0 { Ok(text) } else { Err(text) };
        }
    }

    pub(crate) fn slice(&self, place: &Place) -> Option<&str> {
        let text = self.text(&place.file)?;
        k::ses_sources_slice(text.as_bytes(), place.start, place.end)
            .unwrap()
            .then(|| &text[place.start as usize..place.end as usize])
    }
}

fn same_path(left: &Path, right: &Path) -> bool {
    k::ses_sources_alias(
        left.as_os_str().as_encoded_bytes(),
        right.as_os_str().as_encoded_bytes(),
    )
    .unwrap()
}

#[derive(Clone, Debug)]
pub struct Sources {
    snapshot: k::SesSources,
    meta: Vec<u8>,
    index: Index,
}

impl Sources {
    fn open(root: &Path) -> Self {
        let raw = root.as_os_str().as_encoded_bytes();
        let mut meta = vec![0; raw.len() + 32];
        let mut snapshot = Default::default();
        assert!(k::ses_sources_open(&mut snapshot, &mut meta, raw).unwrap());
        Self {
            snapshot,
            meta,
            index: Index::new(),
        }
    }
    fn seal(&mut self, selected: u32, inserted: u32) {
        assert!(k::ses_sources_seal(
            &mut self.snapshot,
            &mut self.meta,
            &self.index.rows,
            &self.index.bytes,
            selected,
            inserted
        )
        .unwrap());
    }
    pub fn root(&self) -> &Path {
        use std::os::unix::ffi::OsStrExt;
        Path::new(std::ffi::OsStr::from_bytes(
            &self.meta[self.snapshot.root as usize - 1..],
        ))
    }
    fn design(&self) -> Option<&str> {
        self.snapshot
            .design
            .checked_sub(1)
            .map(|i| self.index.name(i as usize))
    }
    pub fn app_design(&self) -> Result<Option<(&Path, &str)>, String> {
        let Some(name) = self.design() else {
            return Ok(None);
        };
        let text = self.text(name).ok_or_else(|| source_problem(2, name, ""))?;
        Ok(Some((self.index.path(name).unwrap(), text)))
    }
    fn digest(&self, slot: u32) -> &str {
        let at = slot as usize - 1;
        std::str::from_utf8(&self.meta[at..at + 16]).unwrap()
    }
    pub fn revision(&self) -> &str {
        self.digest(self.snapshot.revision)
    }
    pub(crate) fn contract_revision(&self) -> &str {
        self.digest(self.snapshot.contract_revision)
    }
    pub fn accept(&mut self, name: &str, text: &str) {
        let rank = k::ses_sources_redirect(&self.snapshot, name.as_bytes()).unwrap();
        let name = rank.checked_sub(1).map_or_else(
            || name.to_owned(),
            |i| self.index.name(i as usize).to_owned(),
        );
        let path = self
            .index
            .path(&name)
            .map_or_else(|| self.root().join(&name), Path::to_path_buf);
        self.store(&name, &path, text.as_bytes(), true).unwrap();
    }
    fn store(
        &mut self,
        name: &str,
        path: &Path,
        content: &[u8],
        publish: bool,
    ) -> Result<(), String> {
        let data = &mut self.index;
        loop {
            let code = k::ses_sources_store(
                &mut self.snapshot,
                &mut self.meta,
                &mut data.index,
                &mut data.paths,
                &mut data.path_bytes,
                &mut data.rows,
                &mut data.bytes,
                name.as_bytes(),
                path.as_os_str().as_encoded_bytes(),
                content,
                publish,
            )
            .unwrap();
            match code {
                1 => return Ok(()),
                -1 => {
                    grow(&mut data.rows, 7);
                    data.paths
                        .resize((data.rows.len() - 2) / 7, Default::default());
                }
                -2 => grow(&mut data.bytes, 32),
                -3 => grow(&mut data.path_bytes, 32),
                -4 => return Err(source_problem(4, name, "")),
                _ => panic!("invalid source graph loan {code}"),
            }
        }
    }

    pub fn local_imports(&self) -> Result<BTreeMap<PathBuf, String>, String> {
        use std::os::unix::ffi::OsStrExt;
        let data = &self.index;
        let mut rows = vec![k::SesSrcImport::default(); data.index.count as usize];
        let mut message = vec![0; 128];
        let count = loop {
            let n = k::ses_sources_imports(
                &data.rows,
                &data.bytes,
                self.root().as_os_str().as_bytes(),
                &data.paths,
                &data.path_bytes,
                &mut rows,
                &mut message,
            )
            .unwrap();
            if n == -1 {
                grow(&mut message, 32);
                continue;
            }
            if n < 0 {
                message.truncate((-n).try_into().unwrap());
                return Err(String::from_utf8(message).unwrap());
            }
            break usize::try_from(n).unwrap();
        };
        Ok(rows[..count]
            .iter()
            .map(|r| {
                let path = std::ffi::OsStr::from_bytes(segment(&data.path_bytes, r.path));
                let text = std::str::from_utf8(segment(&data.bytes, r.text)).unwrap();
                (PathBuf::from(path), text.to_owned())
            })
            .collect())
    }
}

fn segment(bytes: &[u8], r: k::SesSourcePath) -> &[u8] {
    &bytes[r.start as usize..(r.start + r.size) as usize]
}

fn grow<T: Default + Clone>(loan: &mut Vec<T>, extra: usize) {
    let n = loan
        .len()
        .saturating_mul(2)
        .saturating_add(extra)
        .min(u32::MAX as usize);
    assert!(n > loan.len(), "single source loan exhausted");
    loan.resize(n, T::default());
}

fn source_problem(tag: u32, name: &str, reason: &str) -> String {
    let mut dst = vec![0; (name.len() + reason.len() + 96).min(u32::MAX as usize)];
    let n = k::ses_sources_problem(tag, name.as_bytes(), reason.as_bytes(), &mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}
