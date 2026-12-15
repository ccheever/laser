"""Assemble an isolated Cargo workspace. No writes through symlinks to the pin."""
from pathlib import Path
import os, shutil, re

def replace(text, start, end, body):
    lo = text.index(start)
    return text[:lo] + body + text[text.index(end,lo):]

def prepare(work):
    root = Path(os.environ['RUST_TREE']).resolve()
    dest = Path(os.environ['TMPDIR'])/'integration-tree'
    if dest.exists():
        if not (dest/'.ash-overlay').exists(): raise RuntimeError(dest)
        shutil.rmtree(dest)
    # Preserve workspace paths used by include_str!, JNI fixtures and Cargo.
    shutil.copytree(root,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (dest/'.ash-overlay').touch()
    shell = dest/'android/shell'
    src = shell/'src'
    abi = shell/'ash'
    abi.mkdir()
    (abi/'Cargo.toml').write_text('[package]\nname="ash-shell-abi"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (abi/'lib.rs').write_text((work/'abi/shell.rs').read_text())
    shutil.copy(work/'libash.a',abi)
    (abi/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=ash");
    println!("cargo:rerun-if-changed=libash.a");
}''')
    manifest = shell/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nash = { package = "ash-shell-abi", path = "ash" }'))
    lock = dest/'game/Cargo.lock'
    old = lock.read_text()
    i = old.index('dependencies = [',old.index('name = "exact-android-shell"'))+len('dependencies = [')
    lock.write_text(old[:i]+'\n "ash-shell-abi",'+old[i:]+'\n[[package]]\nname = "ash-shell-abi"\nversion = "0.1.0"\n')
    adapter = Path('oracle/adapter')
    shutil.copy(adapter/'clock.rs',src)
    view = src/'view.rs'
    data = replace(view.read_text(),'impl Insets {','#[derive(Clone, Copy, Debug, PartialEq)]','')
    view.write_text(data[:data.index('pub(crate) fn valid_extent')]+(adapter/'view.rs').read_text())
    post = src/'post.rs'
    data = post.read_text()
    before = data[:data.index('#[derive(Default)]')].replace('use std::collections::VecDeque;', '')
    statuses = data[data.index('/// Typed enqueue'):data.index('#[derive(Default)]\nstruct State')]
    post.write_text(before + statuses + (adapter/'post.rs').read_text() + data[data.index('#[cfg(test)]\nmod tests'):])
    for path in (root/'android/shell').rglob('*.rs'):
        rel = path.relative_to(root/'android/shell')
        if 'tests' in rel.parts or path.name=='tests.rs':
            assert (shell/rel).read_bytes()==path.read_bytes()
    return dest/'game'

def integrate(work, run):
    game = prepare(work)
    counts = {}
    for name in ['exact-android-shell','exact-game-android']:
        data = run('cargo','test','--offline','--locked','--no-fail-fast','-p',name,
                   '--','--test-threads=2',cwd=game)
        (work/(name+'.log')).write_text(data)
        counts[name] = sum(map(int,re.findall(r'test result: ok\. (\d+) passed',data)))
        assert counts[name]>0
    return counts
