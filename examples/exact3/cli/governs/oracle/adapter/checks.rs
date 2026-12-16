use crate::{
    discover::Test,
    host::{self, Session},
};
use serde_json::json;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    path::{Path, PathBuf},
};
pub struct Workspace {
    root: PathBuf,
    packages: BTreeMap<String, PathBuf>,
    targets: RefCell<BTreeMap<PathBuf, Session>>,
}
impl Workspace {
    pub fn read(root: &Path) -> Result<Self, String> {
        let mut session = Session::default();
        let data = session.call(Path::new(""), 15, root.to_k());
        if let Some(e) = data.as_str() {
            return Err(e.into());
        }
        let mut hosts = BTreeMap::new();
        hosts.insert(root.to_owned(), session);
        Ok(Self {
            root: root.to_owned(),
            packages: FromK::from_k(data),
            targets: RefCell::new(hosts),
        })
    }
    pub fn package(&self, name: &str) -> Option<&Path> {
        let path = self.targets.borrow_mut().get_mut(&self.root).unwrap().call(
            Path::new(""),
            106,
            json!(name),
        );
        // K names the package's directory (bytes when not UTF-8); the
        // borrowed path is the map's own entry with those bytes.
        let path: Option<PathBuf> = FromK::from_k(path);
        let path = path?;
        self.packages
            .values()
            .find(|p| p.as_os_str() == path.as_os_str())
            .map(PathBuf::as_path)
    }
    fn request(&self, op: u32, command: &str) -> Result<(), String> {
        let v = self.targets.borrow_mut().get_mut(&self.root).unwrap().call(
            Path::new(""),
            op,
            json!(command),
        );
        match v.as_str() {
            Some(e) => Err(e.into()),
            None => {
                assert!(v.is_null());
                Ok(())
            }
        }
    }
    pub fn resolve(&self, check: &str) -> Result<(), String> {
        self.request(104, check)
    }
    pub fn resolve_piece(&self, command: &str) -> Result<(), String> {
        self.request(105, command)
    }
    #[cfg(test)]
    fn read_cargo<'a>(&self, words: &[&'a str]) -> Result<Cargo<'a>, String> {
        let mut v = host::call(&self.root, 17, json!(words));
        if let Some(e) = v.as_str() {
            return Err(e.into());
        }
        Ok(Cargo {
            tests: FromK::from_k(v["tests"].clone()),
            filters: FromK::from_k(v["filters"].clone()),
            skips: FromK::from_k(v["skips"].clone()),
            data: v,
            life: std::marker::PhantomData,
        })
    }
}
#[cfg(test)]
struct Cargo<'a> {
    tests: Vec<String>,
    filters: Vec<String>,
    skips: Vec<String>,
    data: Value,
    life: std::marker::PhantomData<&'a str>,
}
#[cfg(test)]
fn runs(c: &Cargo<'_>, test: &Test) -> bool {
    host::call(Path::new(""), 18, json!([c.data, test.to_k()]))
        .as_bool()
        .unwrap()
}
