"""Refuse a skipped adapter call independently of the census result."""
from check import run, work, rust, oracle, report
from pathlib import Path
import os, re, shutil

def visit(libs,out):
    reference=rust/'engine/core-plan'
    (work/'modules').symlink_to(rust/'modules',target_is_directory=True)
    crate=work/'engine/core-plan'
    src=crate/'src'
    shutil.copytree(reference/'src',src)
    source=(src/'lib.rs').read_text()+'\n'+(oracle/'visit.rs').read_text()
    (src/'lib.rs').write_text(source)
    args=['rustc','--edition=2021','--crate-name','probe','@paths.args']
    for name in ['exact_core','exact_core_data','exact_core_eval','exact_core_regions','exact_motion',
                 'exact_num','exact_plan','exact_scene','exact_schema','libm']:
        if name in libs: args.append(f'--extern={name}={libs[name]}')
    args+=['engine/core-plan/src/lib.rs']
    prev=dict(os.environ)
    try:
        os.environ.update(OUT_DIR=str(out),CARGO_MANIFEST_DIR=str(reference))
        run(2,*args,'-o','reference')
        expected=run(2,'./reference')
        for name in ('native_tables.rs','presentation.rs'):
            shutil.copyfile(oracle/'adapter'/name,src/name)
        native=(work/'native/native.rs').read_text()
        native,hits=re.subn(r'(?m)^pub fn cp_.*?\{$',lambda m:m[0]+'\n    crate::HITS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);',native)
        assert hits
        (src/'native_abi.rs').write_text(native)
        (src/'lib.rs').write_text(source+"""
static HITS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
#[allow(dead_code,unused_imports)]
mod native_abi;
""")
        run(2,*args,'--cfg','probe_adapter','-Lnative=native','-lstatic=native','-o','adapter_probe')
    finally:
        os.environ.clear()
        os.environ.update(prev)
    actual=run(2,'./adapter_probe')
    def answers(log):
        return dict(line.split(' ',1) for line in log.splitlines())
    if actual!=expected:
        raise ValueError([k for k,v in answers(expected).items() if answers(actual).get(k)!=v])
    cases=answers(expected)
    assert cases
    report['rungs']['2'][-1].update(passed=len(cases),tests=len(cases))
    for key in cases:
        got=answers(run(2,'./adapter_probe',key))
        changed=[name for name,value in cases.items() if got.get(name)!=value]
        if changed!=[key]: raise ValueError(f'accepted skipped K call {key} {changed}')
        report['rungs']['2'][-1].update(mutation='bypass_'+key,refused=True)
    print('adapter calls and bypasses',len(cases),flush=True)
