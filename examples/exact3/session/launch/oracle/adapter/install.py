"""Place generated bindings in a separate crate so the session stays unsafe-free."""
from pathlib import Path
import hashlib
import shutil


def bindings(tree, dest):
    session = tree/'session'
    bindings = session/'launch_bindings'
    bindings.mkdir()
    archive = dest/'libsession.a'
    abi = dest/'session.rs'
    name = 'launch_'+hashlib.sha256(archive.read_bytes()+abi.read_bytes()).hexdigest()[:24]
    (bindings/'Cargo.toml').write_text(f'''[package]
name = "{name}"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
''')
    shutil.copyfile(abi,bindings/'lib.rs')
    shutil.copyfile(archive,bindings/f'lib{name}.a')
    (bindings/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}", std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-lib=static=NAME");
    println!("cargo:rerun-if-changed=libNAME.a");
}
'''.replace('NAME',name))
    manifest = session/'Cargo.toml'
    dep = 'launch_bindings = {path = "launch_bindings", package = "'+name+'"}'
    manifest.write_text(manifest.read_text().replace('[dependencies]\n','[dependencies]\n'+dep+'\n',1))
    lock = tree/'Cargo.lock'
    body = lock.read_text()
    i = body.index('dependencies = [',body.index('name = "exact-session"'))+len('dependencies = [')
    lock.write_text(body[:i]+f'\n "{name}",'+body[i:]+
                    f'\n[[package]]\nname = "{name}"\nversion = "0.1.0"\n')


def splice(s, first, last, replacement):
    start = s.index(first)
    end = s.index(last,start)
    return s[:start]+replacement+'\n'+s[end:]


def install(tree, dest):
    bindings(tree,dest)
    path = tree/'session/src/lib.rs'
    s = path.read_text().replace('use api::{send', 'use launch_bindings as k;\nuse api::{send')
    s = splice(s,'pub fn after_close','/// The engine for an app directory, as',
               Path('oracle/adapter/after.rs').read_text())
    from .overlay import overlay
    path.write_text(overlay(s,splice))
    shutil.copyfile('oracle/adapter/startup.rs',path.with_name('startup.rs'))
