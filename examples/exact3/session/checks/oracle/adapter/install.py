"""Install generated FFI and the narrow overlay in an isolated Cargo workspace."""
from pathlib import Path
import hashlib
import shutil


def install(tree, dest):
    session=tree/"session"
    bindings=session/"ses_bindings"
    bindings.mkdir()
    (bindings/"Cargo.toml").write_text("""[package]
name = "ses_bindings"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    shutil.copyfile(dest/"session.rs",bindings/"lib.rs")
    # Several disposable workspaces share a Cargo target. A cached build
    # script must never point into a previous workspace or link its K.
    archive=dest/"libsession.a"
    name="session_"+hashlib.sha256(archive.read_bytes()).hexdigest()
    shutil.copyfile(archive,bindings/("lib"+name+".a"))
    (bindings/"build.rs").write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-lib=static=ARCHIVE");
    println!("cargo:rerun-if-changed=libARCHIVE.a");
}
'''.replace("ARCHIVE",name))
    manifest=session/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[dependencies]\n",
        '[dependencies]\nses_bindings = {path = "ses_bindings"}\n',1))
    lock=tree/"Cargo.lock"
    body=lock.read_text()
    i=body.index("dependencies = [",body.index('name = "exact-session"'))+len('dependencies = [')
    lock.write_text(body[:i]+'\n "ses_bindings",'+body[i:]+
        '\n[[package]]\nname = "ses_bindings"\nversion = "0.1.0"\n')
    for name, source in overlays(tree).items():
        (session/"src"/name).write_text(source)


def overlays(tree):
    session=tree/"session"
    path=session/"src/test_faults.rs"
    s=path.read_text().replace("use std::collections::HashMap;","")
    faults=(s[:s.index("impl Failure")] +
        s[s.index("#[derive(Debug, Clone)]"):s.index("enum Injection")] +
        s[s.index("#[derive(Clone, Default)]"):s.index("#[derive(Default)]\npub(crate) struct Table")] +
        s[s.index("impl Faults {"):s.index("impl Table {")] +
        Path("oracle/adapter/faults.rs").read_text() + "\n" +
        s[s.index('#[cfg(test)]\n#[path = "test_faults_tests.rs"]'):])
    path=session/"src/request_json.rs"
    s=path.read_text().replace("#[derive(Debug, PartialEq)]","#[derive(Debug)]")
    packet=Path("oracle/pack.rs").read_text().replace("use exact_session::request_json::Body;","use super::Body;")
    packet=packet.replace('_ => unreachable!("scalar is null, boolean or string"),',
                          'Body::Scalar(v) => external(v, data),')
    packet+=Path("oracle/adapter/scalars.rs").read_text()
    requests=(s[:s.index("impl Body {")]+"\nmod packet {\n"+packet+"\n}\n"+
        Path("oracle/adapter/body.rs").read_text())
    return {"test_faults.rs":faults, "request_json.rs":requests}
