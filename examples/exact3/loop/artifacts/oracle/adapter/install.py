from pathlib import Path
import shutil

src = Path('oracle/adapter')

def splice(file, first, next_item, body):
    s=file.read_text()
    start=s.index(first)
    stop=s.index(next_item,start) if next_item else len(s)
    file.write_text(s[:start]+body+'\n'+s[stop:])

def install(root,work):
    hourly=root/'loop/src/hourly'
    abi=hourly/'art_abi.rs'
    shutil.copyfile(work/'abi/artifacts.rs',abi)
    path=hourly/'artifacts.rs'
    path.write_text(path.read_text()+'\n#[path="art_abi.rs"] mod art_abi;\n')
    shutil.copyfile(src/'evidence.rs',hourly/'artifacts/evidence.rs')
    ws=hourly/'artifacts/workspaces.rs'
    splice(ws,'pub(crate) fn relative_manifest','fn tracked_path','''
pub(crate) fn relative_manifest(text: &str) -> Option<PathBuf> {
    let mut path = vec![0; text.len()];
    let len = super::art_abi::lo_artifacts_relative(text.as_bytes(), &mut path).unwrap();
    if len == u32::MAX {return None}
    path.truncate(len as usize);
    Some(String::from_utf8(path).unwrap().into())
}''')
    splice(ws,'pub(crate) fn directory',None,'''
pub(crate) fn directory(workspace: &Path) -> String {
    let mut dst = [0; 64];
    assert_eq!(super::art_abi::lo_artifacts_directory(workspace.to_str().unwrap().as_bytes(), &mut dst).unwrap(), 64);
    std::str::from_utf8(&dst).unwrap().to_owned()
}''')
    build=root/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {','fn main() {\n    println!("cargo:rustc-link-search=native='+str(work)+'");\n    println!("cargo:rustc-link-lib=static=art");'))
    splice(path,'impl Cargo {','const CARGO_VALUE_FLAGS', 'impl Cargo { fn workspace_test(&self) -> bool { self.workspace_test } }')
    path.write_text(path.read_text().replace('struct Cargo {','struct Cargo {\n    workspace_test: bool,'))
    splice(path,'fn parse(text:', 'fn has_target_selector(', (src/'cargo.rs').read_text())
    splice(path,'    pub fn key(', '    pub fn cacheable(', (src/'key.rs').read_text())
    splice(path,'        self.native_cache = unit.', '    /// Whether ',"""
        let mut flags = 0;
        for r in unit.into_iter().flat_map(|u| &u.exclusive) {
            flags |= art_abi::lo_artifacts_cache(r.as_bytes(),true).unwrap();
        }
        for r in resources {
            flags |= art_abi::lo_artifacts_cache(r.as_bytes(),false).unwrap();
        }
        self.native_cache=flags&1!=0;
        self.device_recipe=flags&2!=0;
        self.carrier_cache=flags&4!=0;
    }""")
