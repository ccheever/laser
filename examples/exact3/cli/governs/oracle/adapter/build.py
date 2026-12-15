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
(out/'host.rs').write_text((here/'host.rs').read_text())
lib='#![allow(unused,dead_code)]\nmod host;\n'
for file in sorted(here.glob('*.rs')):
    mod=file.stem
    if mod=='host':continue
    lib+=f'pub mod {mod};\n'
    stock=(src/'src'/file.name).read_text()
    decls=''
    for kind,name,body in re.findall(r'pub (struct|enum) (\w+) (\{.*?\n\})',stock,re.S):
        if name in ['Record','Workspace']:continue
        traits='Clone,Debug,PartialEq,Eq'
        if name!='Owner':
            traits+=',serde::Serialize,serde::Deserialize'
        if kind=='enum' and name!='Owner':
            traits+=',Copy'
        attrs=f'#[derive({traits})]\n'
        if kind=='enum' and name!='Owner':attrs+='#[serde(rename_all="kebab-case")]\n'
        if mod=="answer":
            body=body.replace("#[serde(skip)]","#[serde(skip_serializing)]")
            body=re.sub(r"(pub \w+: \&.static str,)",r'#[serde(deserialize_with="word")]\n    \1',body)
            body=body.replace("&'static str","Word")
        else:body=body.replace("#[serde(skip)]","")
        decls+=f'{attrs}pub {kind} {name} {body}\n'
    tests=stock[stock.index('#[cfg(test)]'):]
    (out/file.name).write_text('use exact_diag::Range;\nuse serde_json::Value;\n'+decls+file.read_text()+'\n'+tests)
(out/'lib.rs').write_text(lib)
