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
    (bindings/"lib.rs").write_text((dest/"transport.rs").read_text()+Path("oracle/adapter/send.rs").read_text())
    # Several disposable workspaces share a Cargo target. A cached build
    # script must never point into a previous workspace or link its K.
    script=['fn main() {', '    println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());']
    for lib in ("transport","line","frame"):
        archive=dest/f"lib{lib}.a"
        name="session_"+hashlib.sha256(archive.read_bytes()).hexdigest()
        shutil.copyfile(archive,bindings/("lib"+name+".a"))
        script.append(f'    println!("cargo:rustc-link-lib=static={name}");')
        script.append(f'    println!("cargo:rerun-if-changed=lib{name}.a");')
    (bindings/"build.rs").write_text("\n".join(script+["}",""]))
    manifest=session/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[dependencies]\n",
        '[dependencies]\nses_bindings = {path = "ses_bindings"}\n',1))
    lock=tree/"Cargo.lock"
    body=lock.read_text()
    i=body.index("dependencies = [",body.index('name = "exact-session"'))+len('dependencies = [')
    lock.write_text(body[:i]+'\n "ses_bindings",'+body[i:]+
        '\n[[package]]\nname = "ses_bindings"\nversion = "0.1.0"\n')
    for name in ("directories.rs","client.rs"):
        shutil.copyfile(Path("oracle/adapter")/name,session/"src"/name)
