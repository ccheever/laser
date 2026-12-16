"""Reproduce the Rust cases in an isolated workspace with stock or K dispatch."""
from pathlib import Path
import os
import re
import shutil
import subprocess
import watch

work = Path(os.environ['TMPDIR']).resolve()
tree = work / 'stock'
rust = Path(os.environ['RUST_TREE'])
package = Path('engine/core-engine')
env = {k:v for k,v in os.environ.items() if not k.startswith('EXACT_FUZZ_')}
env.update(CARGO_TARGET_DIR=str(work / 'target'), RUST_TEST_THREADS='2', CE_TURNS=str(work / 'rows'))


def reset():
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(rust, tree, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target', '.lake'))
    # A previous observer can have a newer mtime than the original
    # source restored by copytree. Always rebuild the stock crate.
    os.utime(tree/package/'src/lib.rs')
    rows = work / 'rows'
    if rows.exists():
        shutil.rmtree(rows)
    rows.mkdir()


def prepare(adapted):
    lib = tree/package/'src/lib.rs'
    shutil.copyfile(rust/package/'src/lib.rs',lib)
    watch.instrument(lib, adapted)
    if not adapted:
        return
    dep = lib.parents[1] / 'ce-bindings'
    dep.mkdir()
    (dep/'Cargo.toml').write_text('[package]\nname="ce-bindings"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    shutil.copyfile(work/'abi/dispatch.rs',dep/'lib.rs')
    (dep/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("CE_DISPATCH_ABI"));
    println!("cargo:rustc-link-lib=static=dispatch");
    println!("cargo:rerun-if-changed={}/libdispatch.a",env!("CE_DISPATCH_ABI"));
}''')
    env['CE_DISPATCH_ABI']=str(work/'abi')
    manifest = tree/package/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nce-bindings={path="ce-bindings"}',1))
    lock=(rust/'Cargo.lock').read_text()
    at=lock.index('dependencies = [',lock.index('name = "exact-core-engine"'))+len('dependencies = [')
    (tree/'Cargo.lock').write_text(lock[:at]+'\n "ce-bindings",'+lock[at:]+'\n[[package]]\nname = "ce-bindings"\nversion = "0.1.0"\n')


def exercise(label, args, expected):
    cmd = ['cargo','test','--offline','--locked','-p','exact-core-engine',*args,'--','--include-ignored']
    print(label, *cmd, flush=True)
    log = work / (label+'.log')
    with log.open('w') as stream:
        result = subprocess.run(cmd, cwd=tree, env=env, stdout=stream, stderr=subprocess.STDOUT)
    text = log.read_text()
    assert result.returncode == 0, text[-2500:]
    return verify(' '.join(cmd),text,expected)


def verify(command, text, expected):
    passed = re.findall(r'^test (\S+)(?: - should panic)? \.\.\. ok$',text,re.M)
    assert len(set(passed))==len(passed) and set(passed)==set(expected),set(passed)^set(expected)
    assert f'test result: ok. {len(passed)} passed; 0 failed; 0 ignored' in text
    return dict(command=command,passed=len(passed))
