// @ref LLP 0007#build-9-author-frictions--2026-10-24 — P68/P72: per-Caps state, never host authority for fakes
mod caps {
    use super::{host, rt, E_prelude_FsError as Error};
    use std::{cell::RefCell, collections::BTreeMap, path::PathBuf, rc::Rc};
    #[derive(Debug)]
    pub struct State {
        host: bool, cwd: Option<PathBuf>, output: Vec<String>,
        directories: BTreeMap<String, Rc<()>>, env: BTreeMap<String, String>, files: BTreeMap<String, Option<Vec<u8>>>, args: Vec<String>,
    }
    #[derive(Clone, Debug)]
    pub struct Caps(Rc<RefCell<State>>);
    impl PartialEq for Caps { fn eq(&self, _: &Self) -> bool { true } }
    impl PartialOrd for Caps { fn partial_cmp(&self, _: &Self) -> Option<std::cmp::Ordering> { Some(std::cmp::Ordering::Equal) } }
    #[derive(Clone, Debug, PartialEq, PartialOrd)]
    pub enum Dir { Host(host::Dir), Fake(Caps, String, bool, Rc<()>) }
    pub fn new(host: bool) -> Caps {
        Caps(Rc::new(RefCell::new(State { host,
            cwd: if host { std::env::current_dir().ok() } else { Some("/".into()) },
            output: vec![], directories: BTreeMap::new(), env: BTreeMap::new(), files: BTreeMap::from([("/".into(), None)]), args: vec![] })))
    }
    fn fake(s: &State) { if s.host { rt::trap("E_FORGED_CAPABILITY", "operation requires fake capability"); } }
    pub fn print(c: Caps, text: &String) {
        let mut s = c.0.borrow_mut();
        if s.host { rt::print(text); return; }
        s.output.push(text.clone());
    }
    pub fn output(c: Caps) -> Vec<String> { let s = c.0.borrow(); if s.host { rt::trap("E_UNSUPPORTED", "console.output on host Console"); } s.output.clone() }
    pub fn env_get(c: Caps, key: &String) -> Option<String> {
        let s = c.0.borrow();
        if s.host { std::env::var(key).ok() } else { s.env.get(key).cloned() }
    }
    pub fn env_set(c: Caps, key: &String, value: &String) {
        let mut s = c.0.borrow_mut(); fake(&s); s.env.insert(key.clone(), value.clone());
    }
    pub fn args(c: Caps) -> Vec<String> {
        let s = c.0.borrow();
        if s.host { std::env::args_os().skip(1).map(|s| s.into_string().unwrap_or_else(|_| rt::trap("E_CONVERSION_FAILED", "argument is not UTF-8"))).collect() }
        else { s.args.clone() }
    }
    pub fn args_set(c: Caps, values: &Vec<String>) { let mut s = c.0.borrow_mut(); fake(&s); s.args = values.clone(); }
    fn relative(name: &str) -> Result<String, Error> {
        if name.starts_with('/') || name.contains('\0') || name.contains('\\') { return Err(Error::Escapes); }
        let mut parts = vec![];
        for p in name.split('/') { match p {
            "" | "." => {}, ".." => if parts.pop().is_none() { return Err(Error::Escapes); }, _ => parts.push(p),
        } }
        Ok(parts.join("/"))
    }
    fn absolute(path: &str) -> Result<String, Error> { Ok(format!("/{}", relative(path.trim_start_matches('/'))?)) }
    fn target(base: &str, name: &str) -> Result<String, Error> {
        let name = relative(name)?;
        Ok(if name.is_empty() { base.into() } else { format!("{}/{name}", base.trim_end_matches('/')) })
    }
    pub fn seed(c: Caps, path: &String, data: &Vec<u8>) {
        let mut s = c.0.borrow_mut(); fake(&s);
        let path = absolute(path).unwrap_or_else(|_| rt::trap("E_TYPE_MISMATCH", "anchored seed path"));
        let mut parent = std::path::Path::new(&path).parent();
        while let Some(p) = parent { s.files.entry(p.to_string_lossy().into_owned()).or_insert(None); parent = p.parent(); }
        s.directories.remove(&path);
        s.files.insert(path, Some(data.clone()));
    }
    pub fn read_dir(c: Caps, path: &String, write: bool) -> Result<Dir, Error> {
        let mut s = c.0.borrow_mut();
        if s.host {
            if write { rt::trap("E_UNSUPPORTED", "native host write_dir"); }
            let path = if path.starts_with('/') { PathBuf::from(path) }
                else { s.cwd.as_ref().ok_or_else(|| Error::Io("working directory unavailable".into()))?.join(if path.is_empty() { "." } else { path }) };
            return host::read_dir(&path.to_string_lossy().into_owned()).map(Dir::Host);
        }
        let path = absolute(path)?;
        match s.files.get(&path) {
            Some(None) => { let node = s.directories.entry(path.clone()).or_default().clone(); Ok(Dir::Fake(c.clone(), path, write, node)) },
            Some(Some(_)) => Err(Error::NotADirectory), None => Err(Error::NotFound),
        }
    }
    pub fn read(dir: &Dir, name: &String) -> Result<Vec<u8>, Error> {
        if let Dir::Host(d) = dir { return host::read(d, name); }
        let Dir::Fake(c, base, _, node) = dir else { unreachable!() };
        let path = target(base, name)?;
        let s = c.0.borrow();
        if !linked(&s, base, node) { return Err(if path == *base { Error::NotADirectory } else { Error::NotFound }); }
        parent(&s, &path)?;
        match s.files.get(&path) { Some(Some(data)) => Ok(data.clone()), Some(None) => Err(Error::NotADirectory), None => Err(Error::NotFound) }
    }
    fn linked(s: &State, path: &str, node: &Rc<()>) -> bool {
        s.directories.get(path).is_some_and(|current| Rc::ptr_eq(current, node))
    }
    fn parent(s: &State, path: &str) -> Result<(), Error> {
        if let Some(p) = std::path::Path::new(path).parent() {
            match s.files.get(p.to_str().unwrap()) { Some(None) => {}, Some(Some(_)) => return Err(Error::NotADirectory), None => return Err(Error::NotFound) }
        } Ok(())
    }
    pub fn change(dir: &Dir, name: &String, data: Option<&Vec<u8>>, op: u8) -> Result<(), Error> {
        let Dir::Fake(c, base, write, node) = dir else { rt::trap("E_UNSUPPORTED", "native host directory mutation") };
        if !write { return Err(Error::Denied); }
        let path = target(base, name)?;
        let mut s = c.0.borrow_mut();
        if !linked(&s, base, node) {
            return Err(if path != *base { Error::NotFound } else { match op {
                0 => Error::NotADirectory, 1 => Error::Exists, _ => Error::Escapes,
            } });
        }
        parent(&s, &path)?;
        match op {
            0 => { if matches!(s.files.get(&path), Some(None)) { return Err(Error::NotADirectory); } s.files.insert(path, Some(data.unwrap().clone())); },
            1 => { if s.files.contains_key(&path) { return Err(Error::Exists); } s.files.insert(path, Some(vec![])); },
            _ => {
                if path == *base { return Err(Error::Escapes); }
                if matches!(s.files.get(&path), Some(None)) && s.files.keys().any(|p| p.starts_with(&format!("{path}/"))) { return Err(Error::Denied); }
                if s.files.remove(&path).is_none() { return Err(Error::NotFound); }
                s.directories.remove(&path);
            }
        } Ok(())
    }
    pub fn sub(dir: &Dir, name: &String) -> Result<Dir, Error> {
        let Dir::Fake(c, base, write, node) = dir else { rt::trap("E_UNSUPPORTED", "native host directory sub") };
        let path = target(base, name)?;
        let mut s = c.0.borrow_mut();
        if !linked(&s, base, node) { return if path == *base { Ok(dir.clone()) } else { Err(Error::NotFound) }; }
        parent(&s, &path)?;
        match s.files.get(&path) { Some(None) => { let node = s.directories.entry(path.clone()).or_default().clone(); Ok(Dir::Fake(c.clone(), path, *write, node)) }, Some(Some(_)) => Err(Error::NotADirectory), None => Err(Error::NotFound) }
    }
    pub fn list(dir: &Dir) -> Result<Vec<String>, Error> {
        let Dir::Fake(c, base, _, node) = dir else { rt::trap("E_UNSUPPORTED", "native host directory listing") };
        let prefix = format!("{}/", base.trim_end_matches('/'));
        let s = c.0.borrow();
        if !linked(&s, base, node) { return Ok(vec![]); }
        parent(&s, base)?;
        Ok(s.files.keys().filter_map(|p| p.strip_prefix(&prefix)).filter(|p| !p.is_empty())
            .filter_map(|p| p.split('/').next()).map(str::to_owned).collect::<std::collections::BTreeSet<_>>().into_iter().collect())
    }
    pub fn read_only(dir: &Dir) -> Dir { match dir { Dir::Fake(c, p, _, node) => Dir::Fake(c.clone(), p.clone(), false, node.clone()), Dir::Host(d) => Dir::Host(d.clone()) } }
}
