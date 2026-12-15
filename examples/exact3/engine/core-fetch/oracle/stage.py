from pathlib import Path
import os,shutil,subprocess
root=Path(os.environ['RUST_TREE'])
work=Path(os.environ['CARGO_TARGET_DIR'])/'fetch'
stage=work/'mirror'
crate=stage/'engine/core-fetch'
def prepare():
    if not stage.exists():
        shutil.copytree(root,stage,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
def adapter():
    prepare()
    pin=root/'engine/core-fetch'
    tests=[p.relative_to(pin) for p in pin.rglob('*.rs')
           if 'tests' in p.relative_to(pin).parts or p.name=='tests.rs']
    for rel in tests:
        shutil.copyfile(pin/rel,crate/rel)
    src=crate/'src'
    # Keep every standalone test and the inline module verbatim.
    for name in ['select.rs','listed.rs','select/bound.rs','select/bound/fields.rs','select/paged.rs','select/paged/link.rs']:
        (src/name).unlink(missing_ok=True)
    marker='#[cfg(test)]\nmod tests {'
    _, found, inline=(pin/'src/lib.rs').read_text().partition(marker)
    assert found and inline
    for f in Path('oracle/adapter').glob('*.rs'):
        shutil.copy(f,src/'select'/f.name if f.name=='bound.rs' else src/f.name)
    with (src/'lib.rs').open('a') as f:f.write('\n'+marker+inline)
    (crate/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("FETCH_OUT")); println!("cargo:rustc-link-lib=static=fetch");println!("cargo:rustc-link-lib=static=diagnose");for lib in ["fetch", "diagnose"]{println!("cargo:rerun-if-changed={}/lib{}.a",env!("FETCH_OUT"),lib);}}\n')
    os.environ['FETCH_OUT']=str(work)
    for rel in tests:
        assert (crate/rel).read_bytes()==(pin/rel).read_bytes(),rel
    assert (src/'lib.rs').read_text().endswith(marker+inline)
    return stage
