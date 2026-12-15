"""Create a temporary workspace with only the verifier implementation replaced."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

def fact_names(dst):
    with (dst/'verify_limits.rs').open('w') as f:
        for name in ('DEPTH','BUDGET','SESSION'):
            ty,value=re.search('const VFY_'+name+r': (u32|u64)=([0-9]+)',Path('lib.lsrk').read_text()).groups()
            print(f'pub const {name}: {ty} = {value};',file=f)
    seed=re.search(r'const VFY_SEED_NAME: Slice\[u8\]=b"([^"]+)"',Path('served.lsrk').read_text())[1]
    (dst/'seed_name.rs').write_text(f'pub const SEED: &str = "{seed}";\n')
    with (dst/'fact_names.rs').open('w') as f:
        for key in ('PARAMETER','UNMATCHED'):
            value=re.search('const VFY_'+key+r': Slice\[u8\]=b"([^"]+)"',Path('facts.lsrk').read_text())[1]
            print(f'pub const {key}: &str = "{value}";',file=f)

def journal_bridge(dst):
    name=re.search(r'const VFY_JOURNAL: Slice\[u8\]=b"([^"]+)"',Path('child.lsrk').read_text())[1]
    (dst/'journal_name.rs').write_text(f'pub const JOURNAL: &str = "{name}";\n')
    adapter=Path('oracle/adapter/child.rs').read_text()
    ref=(Path(os.environ['RUST_TREE'])/'session/verify/src/child.rs').read_text()
    tests=ref[ref.index('#[cfg(test)]\nmod tests {'):]
    (dst/'child.rs').write_text(adapter+'\n'+tests)

def scene_bridge(dst):
    journal_bridge(dst)
    scope=re.search(r'const VFY_SCOPE: Slice\[u8\]=b"([^"]+)"',Path('scene_checks.lsrk').read_text())[1]
    (dst/'scope.rs').write_text(f'pub const HOSTLESS_SCENE_SCOPE: &str = "{scope}";\n')
    shutil.copyfile('oracle/adapter/scene_checks.rs',dst/'scene_checks.rs')

def overlay(out):
    tree = Path(os.environ['RUST_TREE']).resolve()
    root = out/'shadow'
    shutil.copytree(tree,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    # This dependency embeds CARGO_MANIFEST_DIR to build fixture carriers.
    # copytree preserves mtimes, so a shared Cargo target can otherwise
    # mix the original checkout with the scratch workspace in one manifest.
    (root/'engine/carrier/src/build.rs').touch(exist_ok=True)
    package = root/'session/verify'
    bridge = package/'vfy'
    bridge.mkdir()
    (bridge/'Cargo.toml').write_text("""[package]
name = "vfy"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    shutil.copyfile(out/'abi/verifier.rs',bridge/'lib.rs')
    shutil.copyfile(out/'libvfy.a',bridge/'libvfy.a')
    (bridge/'build.rs').write_text("""fn main() {
    println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=vfy");
    println!("cargo:rerun-if-changed=libvfy.a");
}
""")
    manifest = package/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nvfy = { path = "vfy" }'))
    lock = root/'Cargo.lock'
    text = lock.read_text()
    start = text.index('name = "exact-session-verify"')
    at = text.index('\n]', start)
    lock.write_text(text[:at]+'\n "vfy",'+text[at:]+'\n[[package]]\nname = "vfy"\nversion = "0.1.0"\n')
    adapters(package/'src')
    return root

def adapters(dst):
    dst.mkdir(exist_ok=True)
    for path in Path('oracle/adapter').glob('*.rs'):
        shutil.copyfile(path,dst/path.name)
    scene_bridge(dst)
    fact_names(dst)
    # CLOSED_STATICS alone is a Rust constant. The implementation and its
    # comparison use K data at run time. Never read the original Rust table.
    table = re.findall(r'path, b: b"([^"]+)"\) and vfy_same\(a: name, b: b"([^"]+)"\): return (\d+)',Path('inventory.lsrk').read_text())
    classes = ['','Fixed','CrossSessionCounter','InternTable','Diagnostic']
    with (dst/'closed.rs').open('w') as stream:
        print('pub const CLOSED_STATICS: &[(&str, &str, StaticClass)] = &[',file=stream)
        for path,name,value in table:
            print(f'    ("{path}", "{name}", StaticClass::{classes[int(value)]}),',file=stream)
        print('];',file=stream)
    assert table


def describe(log,code):
    text=log.read_text(errors='replace')
    counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',text)
    return dict(exit=code,passed=sum(int(r[0]) for r in counts),
                failed=sum(int(r[1]) for r in counts),ignored=sum(int(r[2]) for r in counts),
                errors=re.findall(r'^error(?:\[\w+\])?: .*',text,re.M),
                passed_tests=re.findall(r'^test (.+) \.\.\. ok$',text,re.M),
                failures=re.findall(r'^test (.+) \.\.\. FAILED$',text,re.M))

def integrated(out):
    root = overlay(out)
    env = dict(os.environ, EXACT_SESSION_TEST_PREBUILT='1', CARGO_NET_OFFLINE='true',
               RUST_TEST_THREADS='2')
    command=['cargo','build','--offline','--locked','-p','exact-cli','--bins']
    result = {}
    for pkg in ['build','exact-session-verify','exact-cli']:
        if pkg!='build':
            command=['cargo','test','--offline','--locked','--no-fail-fast','-p',pkg]
        log = out/(pkg+'.log')
        with log.open('w') as stream:
            print(' '.join(command),log,flush=True)
            code = subprocess.call(command,cwd=root,env=env,stdout=stream,stderr=subprocess.STDOUT)
        text = log.read_text(errors='replace')
        result[' '.join(command)] = describe(log,code)
        if code:
            print(text[-1800:],flush=True)
            if pkg=='build': break
    return result

if __name__=='__main__':
    print(json.dumps(integrated(Path(sys.argv[1]).resolve())))
