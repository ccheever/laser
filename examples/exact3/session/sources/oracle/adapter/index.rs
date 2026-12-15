use ses_bindings as k;

#[derive(Clone, Debug)]
struct Index {
    rows: Vec<u32>,
    bytes: Vec<u8>,
}

impl Index {
    fn new() -> Self {
        Self {
            rows: vec![0; 2],
            bytes: vec![],
        }
    }
    fn insert(&mut self, name: &str, path: PathBuf, bytes: &[u8]) -> File {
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
            self.rows.resize(self.rows.len() * 2 + 7, 0);
            self.bytes.resize(self.bytes.len() * 2 + 32, 0);
        };
        let text = (self.rows[p + 4] != 0).then(|| Arc::from(std::str::from_utf8(bytes).unwrap()));
        let start = self.rows[p + 6] as usize;
        let revision = String::from_utf8(self.bytes[start..start + 16].to_owned()).unwrap();
        File {
            path,
            text,
            revision,
        }
    }
    fn digest(&self, only: bool) -> String {
        let mut dst = [0; 16];
        assert!(k::ses_sources_revision(&self.rows, &self.bytes, only, &mut dst).unwrap());
        String::from_utf8(dst.to_vec()).unwrap()
    }
    fn text(&self, file: &str) -> Option<&str> {
        let p = k::ses_sources_find(&self.rows, &self.bytes, file.as_bytes()).unwrap() as usize;
        if p == 0 || self.rows[p + 4] == 0 {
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
        for (name, file) in &self.files {
            self.index
                .check(name, &file.path, edited, self.design.as_deref())?;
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
