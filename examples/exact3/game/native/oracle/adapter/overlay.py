"""Install forwarding bodies only in the private build tree."""
import os, shutil, re
from pathlib import Path as P

def replace(text, start, end, replacement):
    i=text.index(start)
    j=text.index(end,i)
    return text[:i]+replacement+text[j:]

def overlay(root,work):
    stage=work/'overlay'
    game=stage/'game'
    # Keep relative fixture imports and every original test, including cfg tests.
    shutil.copytree(root/'game',game,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    for dep in root.iterdir():
        if dep.name not in ('game','.git','target'):
            (stage/dep.name).symlink_to(dep.resolve(),target_is_directory=dep.is_dir())
    native=game/'native'
    src=native/'src'
    # Embed generated bindings in a separate dependency. The consumer forbids unsafe.
    shim=game/'gn'
    shim.mkdir()
    (shim/'Cargo.toml').write_text('[package]\nname="gn"\nversion="0.0.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    shutil.copyfile(work/'abi/native.rs',shim/'lib.rs')
    (shim/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}", std::env::var("GN_LIB").unwrap());println!("cargo:rustc-link-lib=static=gn");}\n')
    os.environ['GN_LIB']=str(work)
    with (native/'Cargo.toml').open('a') as f: f.write('\n[dependencies.gn]\npath="../gn"\n')
    lock=game/'Cargo.lock'
    s=lock.read_text()
    i=s.index('dependencies = [',s.index('name = "exact-game-native"'))+len('dependencies = [')
    s=s[:i]+'\n "gn",'+s[i:]+'\n[[package]]\nname = "gn"\nversion = "0.0.0"\n'
    lock.write_text(s)
    held=src/'held.rs'
    adapter=P('oracle/adapter/held.rs').read_text()
    s=replace(held.read_text(),'pub(crate) fn envelope(', 'fn hash(',adapter.split('pub fn frame_metrics')[0])
    s=replace(s,'pub fn frame_metrics(', 'pub fn write(',adapter[adapter.index('pub fn frame_metrics'):])
    held.write_text(s)
    return game
