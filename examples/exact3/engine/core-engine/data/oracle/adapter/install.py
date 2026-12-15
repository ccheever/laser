"""Install only in a scratch copy. Rust tests never change."""
from pathlib import Path
import shutil

here=Path(__file__).resolve().parent

def edit(path, old, new):
    s=path.read_text()
    assert s.count(old)==1,old
    path.write_text(s.replace(old,new))

def bindings(tree,tmp):
    package=tree/'engine/core-engine'
    abi=package/'ce-bindings'
    abi.mkdir(exist_ok=True)
    (abi/'Cargo.toml').write_text("""[package]
name = "ce-bindings"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    shutil.copy(tmp/'abi/data.rs',abi/'lib.rs')
    (abi/'build.rs').write_text("""fn main(){
    println!("cargo:rerun-if-changed={}/libdata.a",env!("CE_DATA_LIB"));
    println!("cargo:rustc-link-search=native={}",env!("CE_DATA_LIB"));
    println!("cargo:rustc-link-lib=static=data");
}
""")
    edit(package/'Cargo.toml','[dependencies]','[dependencies]\nce-bindings = { path = "ce-bindings" }')
    lock=tree/'Cargo.lock'
    text=lock.read_text()
    pos=text.index('dependencies = [',text.index('name = "exact-core-engine"'))+len('dependencies = [')
    lock.write_text(text[:pos]+'\n "ce-bindings",'+text[pos:]+'\n[[package]]\nname = "ce-bindings"\nversion = "0.1.0"\n')

def install(package):
    src=package/'src'
    edit(src/'lib.rs','module_samples: std::collections::BTreeMap<usize, (u64, u64)>','module_samples: Vec<u64>')
    shutil.copy(here/'subscriptions.rs',src/'data/subscriptions.rs')
    ibex=src/'ibex_carrier.rs'
    code=ibex.read_text().split('    let mut verdicts = Vec::new();')[0]
    code=code.replace('const MAX_CALL_ROUNDS: usize = 64;', '')
    code=code.replace('        IbexAppCarrier::from_plan((*self.plan).clone(), ibc_bytes, config)', '''        let mut req=[0;3];
        let op=ce_bindings::ce_open_ibex_carrier(&mut req,1,2,3).unwrap();
        assert_eq!((op,req),(10,[1,2,3]));
        IbexAppCarrier::from_plan((*self.plan).clone(), ibc_bytes, config)''')
    ibex.write_text(code+(here/'ibex.rs').read_text())
