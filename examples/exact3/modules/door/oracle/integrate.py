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
    skipped_dispatch(work, crate, root)


def skipped_dispatch(work, crate, root):
    """A second control bypasses the common K command channel in the binding."""
    import json
    import subprocess
    adapter=crate/'src/store.rs'
    original=adapter.read_text()
    step='self.session.borrow_mut().step(0, op, &msg).unwrap()'
    assert original.count(step)==1
    args=['cargo','test','--offline','--locked','--lib','--no-fail-fast',
          '-p','exact-module-door','-p','exact-module-doubles']
    try:
        adapter.write_text(original.replace(step, '0'))
        control=subprocess.run(args,cwd=work/'exact',capture_output=True,text=True)
    finally:
        adapter.write_text(original)
    failed=sorted(re.findall(r'^test (.+?) \.\.\. FAILED$',control.stdout,re.M))
    assert control.returncode and any('typed_buffer' in n for n in failed) and any(
        'l1_durable' in n for n in failed),control.stdout+control.stderr
    result=dict(command=' '.join(args),edit=step+' -> 0',failed=failed)
    (root/'oracle/skip.json').write_text(json.dumps(result,indent=2)+'\n')
    print('skipped K dispatch rejected by',len(failed),'tests',flush=True)
