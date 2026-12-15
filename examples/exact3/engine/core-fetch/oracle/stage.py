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
    for test in (root/'engine/core-fetch').rglob('*.rs'):
        if 'tests' in test.parts or test.name=='tests.rs':
            shutil.copyfile(test,crate/test.relative_to(root/'engine/core-fetch'))
    src=crate/'src'
    # Keep every standalone test and the inline module verbatim.
    for name in ['select.rs','listed.rs','select/bound.rs','select/bound/fields.rs','select/paged.rs','select/paged/link.rs']:
        (src/name).unlink(missing_ok=True)
    inline=(root/'engine/core-fetch/src/lib.rs').read_text().split('#[cfg(test)]\nmod tests {')[-1]
    for f in Path('oracle/adapter').glob('*.rs'):
        shutil.copy(f,src/'select'/f.name if f.name=='bound.rs' else src/f.name)
    with (src/'lib.rs').open('a') as f:f.write('\n#[cfg(test)]\nmod tests {'+inline)
    (crate/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("FETCH_OUT")); println!("cargo:rustc-link-lib=static=fetch");println!("cargo:rustc-link-lib=static=diagnose");for lib in ["fetch", "diagnose"]{println!("cargo:rerun-if-changed={}/lib{}.a",env!("FETCH_OUT"),lib);}}\n')
    os.environ['FETCH_OUT']=str(work)
    return stage
