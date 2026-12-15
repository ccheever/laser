use crate::{
    discover::Test,
    host::{self, Session},
};
use serde_json::{from_value, json};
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
        let data = session.call(Path::new(""), 15, json!(root));
        if let Some(e) = data.as_str() {
            return Err(e.into());
        }
        let mut hosts = BTreeMap::new();
        hosts.insert(root.to_owned(), session);
        Ok(Self {
            root: root.to_owned(),
            packages: from_value(data).unwrap(),
            targets: RefCell::new(hosts),
        })
    }
    pub fn package(&self, name: &str) -> Option<&Path> {
        let path = self.targets.borrow_mut().get_mut(&self.root).unwrap().call(
            Path::new(""),
            106,
            json!(name),
        );
        self.packages
            .values()
            .find(|p| p.to_str() == path.as_str())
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
        let v = host::call(&self.root, 17, json!(words));
        if let Some(e) = v.as_str() {
            return Err(e.into());
        }
        Ok(Cargo {
            tests: from_value(v["tests"].clone()).unwrap(),
            filters: from_value(v["filters"].clone()).unwrap(),
            skips: from_value(v["skips"].clone()).unwrap(),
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
    host::call(Path::new(""), 18, json!([c.data, test]))
        .as_bool()
        .unwrap()
}
