"""Replace selected bodies in a scratch copy. Keep the pin's tests byte-identical."""
from pathlib import Path
import shutil

here=Path(__file__).resolve().parent

def replace(s, old, new, count=1):
    assert s.count(old)==count,old
    return s.replace(old,new)

def region(s, start, end, new):
    i=s.index(start)
    j=s.index(end,i)
    return s[:i]+new+s[j:]

def library(s):
    s=replace(s,'use std::collections::{BTreeMap, BTreeSet};','''#[allow(unused_imports,dead_code)]
mod k {include!(env!("SECRETS_RS"));}''')
    s=region(s,'#[cfg(not(test))]\ntype RecordName','/// Ephemeral', (here/'records.rs').read_text()+'\n')
    s=replace(s,'if exact_grants::valid_name(name) {','if k::sec_name(name.as_bytes(),false).map_err(store_error)?==0 {')
    s=replace(s,"check_name(name)?;\n    if name.starts_with('.') {", '''let code=k::sec_name(name.as_bytes(),true).map_err(store_error)?;
    if code==1 {return check_name(name)}
    if code==2 {''')
    s=region(s,'        if Instant::now() >= deadline','\n    }\n}', '''        let expired=Instant::now() >= deadline;
        let ns=deadline.saturating_duration_since(Instant::now()).as_nanos();
        let sleep=k::sec_wait(expired,ns.try_into().unwrap_or(u64::MAX)).map_err(store_error)?;
        if sleep==u64::MAX {return Err(SecretError::Busy)}
        std::thread::sleep(Duration::from_nanos(sleep));''')
    s=replace(s,'if *locked {','if k::sec_access(*locked,true).map_err(store_error)?==1 {')
    s=replace(s,'if !permit() {','if k::sec_access(false,permit()).map_err(store_error)?==2 {')
    s=region(s,'        Ok(records','\n    }','''        records.lock().unwrap_or_else(|e| e.into_inner()).read(name)''')
    s=region(s,'        let mut map = records','\n    }','''        records.lock().unwrap_or_else(|e| e.into_inner()).write(name,value,false)''')
    s=replace(s,'Arc<Mutex<BTreeSet<String>>>','Arc<Records>',2)
    s=replace(s,'flights.remove(&self.name);','flights.write(&self.name,None,false).expect("release");')
    s=region(s,'        if !flights.insert','        let flights = self.flights.clone()', '        flights.write(name,Some(""),true)?;\n')
    return s

def prepare(rust,work):
    root=work/"integration"
    root.mkdir(exist_ok=True)
    for path in rust.iterdir():
        dest=root/path.name
        if path.name in ("secrets","target",".git"):continue
        if not dest.exists():dest.symlink_to(path)
    dest=root/"secrets"
    shutil.copytree(rust/"secrets",dest,dirs_exist_ok=True)
    for relative,fn in [("lib.rs",library)]:
        path=dest/"src"/relative
        path.write_text(fn(path.read_text()))
    for src in (rust/"secrets").rglob("*.rs"):
        if "tests" in str(src.relative_to(rust)) or src.name=="seeded.rs":
            assert src.read_bytes()==(root/src.relative_to(rust)).read_bytes()
    (dest/"build.rs").write_text('''fn main(){
        println!("cargo:rustc-link-search=native={}",std::env::var("TMPDIR").unwrap());
        for name in ["sec","records"]{
            println!("cargo:rustc-link-lib=static={name}");
            println!("cargo:rerun-if-changed={}/lib{name}.a",std::env::var("TMPDIR").unwrap());
        }
    }''')
    return root
