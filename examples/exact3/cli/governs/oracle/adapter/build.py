"""Overlay only in scratch. Preserve module sources for discovery and all test bodies."""
import os,re
from pathlib import Path
s=Path(os.environ.get('WORK_DIR') or Path(os.environ['LANE_ROOT'])/'scratch').resolve()
repo=s/'repo'
rust_tree=Path(os.environ.get('RUST_TREE') or Path(os.environ['LANE_ROOT'])/'rust').resolve()
src=rust_tree/'cli/governs'
out=s/'overlay'
out.mkdir(exist_ok=True)
here=Path(__file__).parent
manifest=src/'Cargo.toml'
(repo/'cli/governs/Cargo.toml').write_text(manifest.read_text().replace('[package]',f'[package]\nbuild = "{out}/build.rs"')+f'\n[lib]\npath = "{out}/lib.rs"\n')
(out/'build.rs').write_text(f'fn main() {{println!("cargo:rustc-link-search=native={s}");println!("cargo:rerun-if-changed={s}/liball.a");println!("cargo:rustc-env=WORK_DIR={s}");}}')
host=(here/'host.rs').read_text()+(here/'kjson.rs').read_text()+(here/'kv.rs').read_text()
r9=bool(os.environ.get('GV_R9'))
if r9:
    # R9 variant: GV_SKIP=<entry> makes that K entry return early without
    # calling K, and GV_LOG=<file> records each entry the tests reach.
    head='    pub fn call(&mut self, root: &Path, command: u32, input: Value) -> Value {\n'
    assert head in host
    host=host.replace(head,head+'        if r9_skip(&command.to_string()) {\n            return Value::Null;\n        }\n',1)
    host+=(here/'r9.rs').read_text()
(out/'host.rs').write_text(host)

def convert(kind,name,body):
    """FromK and ToK for one stock struct or unit enum: K's JSON uses the
    field names, and the kebab-case spelling of a variant."""
    if kind=='enum':
        variants=re.findall(r'^\s*(\w+),$',body,re.M)
        words=[(v,re.sub(r'(?<!^)([A-Z])',r'-\1',v).lower()) for v in variants]
        arms=''.join(f'            "{w}" => {name}::{v},\n' for v,w in words)
        back=''.join(f'            {name}::{v} => "{w}",\n' for v,w in words)
        return (f'impl FromK for {name} {{\n    fn from_k(v: Value) -> Self {{\n        match String::from_k(v).as_str() {{\n{arms}'
                f'            w => panic!("K reply: no {name} {{w:?}}"),\n        }}\n    }}\n}}\n'
                f'impl ToK for {name} {{\n    fn to_k(&self) -> Value {{\n        Value::from(match self {{\n{back}        }})\n    }}\n}}\n')
    fields=re.findall(r'^\s*(?:pub(?:\(crate\))? )?(\w+): .+,$',body,re.M)
    take=''.join(f'            {f}: crate::host::field(&mut v, "{f}"),\n' for f in fields)
    put=''.join(f'        m.insert("{f}".into(), self.{f}.to_k());\n' for f in fields)
    return (f'impl FromK for {name} {{\n    fn from_k(mut v: Value) -> Self {{\n        {name} {{\n{take}        }}\n    }}\n}}\n'
            f'impl ToK for {name} {{\n    fn to_k(&self) -> Value {{\n        let mut m = serde_json::Map::new();\n{put}        Value::Object(m)\n    }}\n}}\n')
lib='#![allow(unused,dead_code)]\nmod host;\n'
for file in sorted(here.glob('*.rs')):
    mod=file.stem
    if mod in ('host','r9','kjson','kv'):continue
    lib+=f'pub mod {mod};\n'
    stock=(src/'src'/file.name).read_text()
    decls=''
    # The public types are declared as in the stock file, attributes and all
    # (R10: no derive is added); K's reply is copied into them by the FromK
    # and ToK impls written here, field by field.
    for attrs,kind,name,body in re.findall(r'((?:#\[[^\n]*\]\n)*)pub (struct|enum) (\w+) (\{.*?\n\})',stock,re.S):
        if name in ['Record','Workspace']:continue
        decls+=f'{attrs}pub {kind} {name} {body}\n'
        if name=='Owner':continue
        decls+=convert(kind,name,body)
    tests=stock[stock.index('#[cfg(test)]'):]
    adapter=file.read_text()
    if r9:
        for name in ('gv_matches','gv_is_number','gv_scan'):
            adapter=adapter.replace('host::'+name+'(','host::r9_'+name[3:]+'(')
    (out/file.name).write_text('use exact_diag::Range;\nuse serde_json::Value;\nuse serde::{Deserialize, Serialize};\nuse crate::host::{FromK, ToK};\n'+decls+adapter+'\n'+tests)
(out/'lib.rs').write_text(lib)
