"""Install data declarations and ABI projections in the disposable test copy."""
from pathlib import Path
import shutil
import re


def install(work, rust, crate, root):
    src = crate / 'src'
    if (crate/"examples").exists(): shutil.rmtree(crate/"examples")
    orig = rust / 'modules/door/src'
    adapter = root / 'oracle/adapter'
    # Only import data declarations and module boundaries. Do not copy
    # the implementation of a single method from the reference.
    pieces = {
        'lib': [(11, 13), (15, 57), (67, 86), (100, 296), (379, 399)],
        'lease': [(5, 56)],
        'handles': [(1, 21)],
        'views': [(1, 36)],
        'streams': [(9, 25), (184, 198)],
        'bytes': [(15, 16), (71, 74)],
    }
    for module in pieces.keys() | {'store','reply','values','schema'}:
        filename=module+'.rs'
        code=''
        if module in pieces:
            lines=(orig/filename).read_text().splitlines(keepends=True)
            code=''.join(''.join(lines[a-1:b]) for a,b in pieces[module])
            assert 'fn ' not in code
        if module!='bytes':
            code+='\n'+(adapter/filename).read_text()
        if module=='lib':
            code='#![allow(unused_imports)]\n'+code
        (src/filename).write_text(code)
    shutil.copyfile(work/'store.rs',src/'native.rs')
    shutil.copyfile(work/'dependency.rs',src/'dependency.rs')
    shutil.copyfile(adapter/'rows.rs',src/'rows.rs')
    (crate/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(work)+'");println!("cargo:rustc-link-lib=static=store");println!("cargo:rustc-link-lib=static=dependency");}\n')
    for test in ('tests.rs','bytes_tests.rs'):
        assert (src/test).read_bytes()==(orig/test).read_bytes()
