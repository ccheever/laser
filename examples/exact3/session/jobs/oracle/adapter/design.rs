use std::os::unix::ffi::OsStringExt;

fn app_copy(path: &Path) -> PathBuf {
    let name = path.as_os_str().as_encoded_bytes();
    let mut bytes = vec![0; name.len()];
    let range = k::ses_jobs_path(name, &mut bytes).unwrap();
    assert_eq!(range.size as usize, name.len());
    PathBuf::from(std::ffi::OsString::from_vec(bytes))
}

struct Capture {
    design: k::SesDesign,
    path: Vec<u8>,
    tape: Vec<u8>,
    roles: Vec<u8>,
    heads: Vec<u32>,
    rows: Vec<u32>,
}

impl Capture {
    fn parse(path: &Path, text: &str) -> Option<Self> {
        let src = text.as_bytes();
        let cap = |n: usize| n.min(u32::MAX as usize);
        let count = u32::try_from(k::ses_jobs_lines(src).unwrap()).ok()? as usize;
        let mut lines = vec![0; cap(6 * count)];
        let mut words = vec![0; cap(src.len() + 1)];
        let mut tmp = vec![0; cap(src.len().max(48))];
        let mut tape = vec![0; cap(src.len() + 40 * count + 256)];
        loop {
            let result =
                k::ses_jobs_parse(src, &mut lines, &mut words, &mut tmp, &mut tape).unwrap();
            match result >> 32 {
                0 => {
                    tape.truncate(result as usize);
                    break;
                }
                2 if tape.len() < u32::MAX as usize => tape.resize(cap(2 * tape.len()), 0),
                _ => return None,
            }
        }
        let mut roles = vec![0; 1024];
        loop {
            let used = k::ses_jobs_roles(&mut roles).unwrap();
            if used >= 0 {
                roles.truncate(used as usize);
                break;
            }
            if roles.len() == u32::MAX as usize {
                return None;
            }
            roles.resize(cap(roles.len() * 2), 0);
        }
        let mut rows = vec![0; cap(8 * count)];
        let mut heads = vec![0; cap(2 * count + 1)];
        let used = k::ses_jobs_index(&tape, &roles, &mut heads, &mut rows).unwrap();
        if used == u32::MAX {
            return None;
        }
        rows.truncate(8 * used as usize);
        let bytes = path.as_os_str().as_encoded_bytes();
        let mut path = vec![0; bytes.len()];
        let design = k::ses_jobs_design(bytes, &mut path).unwrap();
        if design.names == 0 {
            return None;
        }
        Some(Self {
            design,
            path,
            tape,
            roles,
            heads,
            rows,
        })
    }
    fn resolve(&self, name: &str) -> Option<Target> {
        let mut span = [0; 3];
        if !k::ses_jobs_resolve(
            &self.tape,
            &self.roles,
            name.as_bytes(),
            &self.heads,
            &self.rows,
            &mut span,
        )
        .unwrap()
        {
            return None;
        }
        let range = self.design.path;
        let bytes = &self.path[range.start as usize..][..range.size as usize];
        let path = PathBuf::from(std::ffi::OsString::from_vec(bytes.to_vec()));
        Some(Target::Design(
            path,
            contract_syntax::Span::at(span[0], span[1], span[2], 0),
        ))
    }
}
impl Queue {
    // The host owns the backing loans. K selects the only live slot
    // or releases it and requests a new read.
    fn cache(&mut self, tag: u32, live: bool) -> u32 {
        let mut empty = k::SesDesign::default();
        let row = self.design.as_mut().map_or(&mut empty, |c| &mut c.design);
        let slot = k::ses_jobs_cache(std::slice::from_mut(row), tag, live).unwrap();
        if slot == 0 {
            self.design = None;
        }
        slot
    }
    fn declaration(&mut self, app: &Path, name: &str, slot: u32) -> Option<Target> {
        if slot == 0 {
            let manifest = std::fs::read(app.join("app.json")).unwrap_or_default();
            let mut name = vec![0; manifest.len().max(9)];
            let length =
                k::ses_jobs_manifest(&manifest, app.join("app.forma").is_file(), &mut name)
                    .unwrap();
            name.truncate(usize::try_from(length).ok()?);
            let path = app.join(std::ffi::OsString::from_vec(name));
            #[cfg(test)]
            {
                self.reads += 1;
            }
            let text = std::fs::read_to_string(&path).ok()?;
            self.design = Some(Capture::parse(&path, &text)?);
        }
        #[cfg(test)]
        {
            self.resolutions += 1;
        }
        self.design.as_ref()?.resolve(name)
    }
}
