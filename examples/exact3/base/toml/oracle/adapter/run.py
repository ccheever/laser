"""Copy the packaged library and dependent to scratch. Preserve all tests."""
import re, shutil
from pathlib import Path

def carry_numbers(src):
    """Only the scratch document parser supplies a converted word pair.
    Standalone Rust literal parsing still uses the crate's original path.
    """
    values=src/"de/parser/devalue.rs"
    code=values.read_text()
    for kind,ty,cast in [("Integer","i64","bits as i64"),("Float","f64","f64::from_bits(bits)")]:
        decl="pub struct De"+kind+"<'i> {"
        method="pub(crate) fn to_"+ty+"(&self) -> Option<"+ty+"> {"
        assert code.count(decl)==code.count(method)==1
        code=code.replace(decl, decl+"\n    pub(crate) k_bits: Option<u64>,")
        code=code.replace(method, method+"\n        if let Some(bits) = self.k_bits { return Some("+cast+"); }")
        default="impl Default for De"+kind+"<'_> {\n    fn default() -> Self {\n        Self {"
        assert code.count(default)==1
        code=code.replace(default,default+"\n            k_bits: None,")
    values.write_text(code)
    literal=src/"de/parser/value.rs"
    code=literal.read_text()
    for decl in ("DeInteger {", "DeFloat {"):
        assert code.count(decl)==1
        code=code.replace(decl,decl+" k_bits: None,")
    literal.write_text(code)


def prepare(work,crate,rust):
    d=work/"integration"
    d.mkdir(exist_ok=True)
    src=Path("oracle/adapter")
    (d/"Cargo.toml").write_text("""[workspace]
resolver="3"
members=["toml","piece-table","kffi"]
[workspace.package]
version="0.0.0"
edition="2024"
license="MIT"
[patch.crates-io]
toml={path="toml"}
""")
    ffi=d/"kffi"
    ffi.mkdir(exist_ok=True)
    (ffi/"Cargo.toml").write_text("""[package]
name="kffi"
version="0.1.0"
edition="2021"
[lib]
path="lib.rs"
""")
    (ffi/"lib.rs").write_text('include!(env!("BINDINGS"));\n')
    (ffi/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native={}",std::env::var("LIBDIR").unwrap());println!("cargo:rustc-link-lib=static=reader");}\n')
    shutil.copytree(rust/"piece-table",d/"piece-table",dirs_exist_ok=True)
    dest=d/"toml"
    shutil.copytree(crate/"src",dest/"src",dirs_exist_ok=True)
    shutil.copy(crate/"README.md",dest)
    manifest=(crate/"Cargo.toml").read_text().split("[dev-dependencies.itertools]")[0]
    manifest=manifest.split("[[example]]")[0]+manifest[manifest.index("[dependencies.anstream]"):]
    manifest+="""
[dependencies.kffi]
path="../kffi"
[dev-dependencies]
serde={version="1",features=["derive"]}
serde_json="1"
"""
    (dest/"Cargo.toml").write_text(manifest)
    carry_numbers(dest/"src")
    # Fault injection is confined to the integration copy. Reuse the same
    # compiled test executable for both bypass and normal runs.
    bridge=(src/"bridge.rs").read_text()
    for call,early in [("position","(0,0)"),("parse","Ok(Spanned::new(0..0,DeTable::new()))")]:
        offset=bridge.index("{", bridge.index("pub fn "+call+"("))+1
        bridge=bridge[:offset]+f'\n    if std::env::var_os("SKIP_TOML_{call}").is_some() {{ return {early}; }}'+bridge[offset:]
    (dest/"src/bridge.rs").write_text(bridge)
    shutil.copy(work/"diagnostics.rs",dest/"src")
    lib=dest/"src/lib.rs"
    lib.write_text(lib.read_text()+"\nmod bridge;\n")
    for path,fn,call in [("parser/detable","pub fn parse(","crate::bridge::parse(input)"),
                         ("error","fn translate_position(","crate::bridge::position(input, index)")]:
        file=dest/f"src/de/{path}.rs"
        code=file.read_text()
        start=code.index("{",code.index(fn))+1
        end=code.index("\n    }" if path!="error" else "\n}",start)
        file.write_text(code[:start]+"\n    "+call+code[end:])
    # Reuse the K line and caret writer, including for serde visitor errors.
    file=dest/"src/de/error.rs"
    code=file.read_text()
    start=code.index("            let (line, column) = translate_position",code.index("impl core::fmt::Display for Error"))
    end=code.index('        }\n        writeln!(f, "{}", self.message)',start)
    file.write_text(code[:start]+"            f.write_str(&crate::bridge::context(input, span))?;\n"+code[end:])
    lock=src/"Cargo.lock"
    if lock.exists(): shutil.copy(lock,d)
    return d/"Cargo.toml"
