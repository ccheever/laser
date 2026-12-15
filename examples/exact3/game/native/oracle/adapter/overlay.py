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
    install(src)
    return game

def install(src):
    def body(file,start,end,implementation):
        path=src/file
        path.write_text(replace(path.read_text(),start,end,implementation+'\n'))
    body('world.rs','const NANOS_PER_SECOND:', '/// The one view',P('oracle/adapter/pacing.rs').read_text())
    body('window.rs','    let refresh = refresh.filter', '\n}', '''    match gn::gn_side_period(refresh.unwrap_or_default()).unwrap() {
        0 => None, n => Some(Duration::from_nanos(n))
    }''')
    body('metal.rs','    last.is_none_or(|at| now.', '\n}', '''    gn::gn_metal_restart(last.is_some(),now.saturating_duration_since(last.unwrap_or(now)).as_secs()).unwrap()''')
    body('durable.rs','    fn stopped(', '    fn record(', '')
    body('durable.rs','    pub(crate) fn replace(', '\n}', P('oracle/adapter/writer.rs').read_text())
    body('durable.rs','    match error.raw_os_error() {','\n}', '''    match gn::gn_os_error(error.raw_os_error().unwrap_or(0)).unwrap() {
        2 => Refusal::Quota{size}, _=>Refusal::Unavailable,
    }''')
    body('lib.rs','    pub fn parse(', '    /// Whether the run',P('oracle/adapter/command.rs').read_text())
    with (src/'lib.rs').open('a') as p:
        p.write(P('oracle/adapter/seeds.rs').read_text())
