"""Refuse a skipped adapter call independently of the census result."""
from check import run, work, rust, oracle, report
from pathlib import Path
import os, re, shutil, json

def visit(libs,out,cfg=False,no_std=False):
    base=work/'no_std' if no_std else work/'cfg' if cfg else work
    base.mkdir(exist_ok=True)
    label='no_std' if no_std else 'mounted' if cfg else 'default'
    reference=rust/'engine/core-plan'
    (base/'modules').symlink_to(rust/'modules',target_is_directory=True)
    crate=base/'engine/core-plan'
    src=crate/'src'
    shutil.copytree(reference/'src',src)
    source=(src/'lib.rs').read_text()+'\n'+(oracle/('no_std.rs' if no_std else 'visit.rs')).read_text()
    tables=','.join(f't::NativeTables::select::<{i}>()' for i in range(256))
    source=source.replace('/* TABLES */',tables)
    (src/'lib.rs').write_text(source)
    args=['rustc','--edition=2021','--crate-name','probe','@paths.args']
    if no_std: args+=['--cfg','exact_core_no_std']
    if cfg: args+=['--cfg','exact_native','--cfg','exact_scene_admission']
    for name in ['exact_core','exact_core_data','exact_core_eval','exact_core_regions','exact_motion',
                 'exact_num','exact_plan','exact_scene','exact_schema','libm']:
        if name in libs: args.append(f'--extern={name}={libs[name]}')
    args+=[src/'lib.rs']
    prev=dict(os.environ)
    try:
        os.environ.update(OUT_DIR=str(out),CARGO_MANIFEST_DIR=str(reference))
        run(2,*args,'-o','reference')
        expected=run(2,'./reference')
        for name in ('native_tables.rs','presentation.rs','mounted.rs','commands.rs'):
            shutil.copyfile(oracle/'adapter'/name,src/name)
        shutil.copyfile(work/'dispatch.rs',src/'dispatch.rs')
        native=(work/'native/native.rs').read_text()
        native,hits=re.subn(r'(?m)^pub fn cp_.*?\{$',lambda m:m[0]+'\n    crate::HITS.fetch_add(1,core::sync::atomic::Ordering::Relaxed);',native)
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
    actual=run(2,'./adapter_probe',configuration=label)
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
        report['rungs']['2'][-1].update(mutation=label+'_bypass_'+key,refused=True)
    print('adapter cases and bypasses',len(cases),flush=True)

def dispatch():
    shutil.copyfile(oracle/'config.rs',work/'config.rs')
    run(2,'rustc','--edition=2021','-Lnative=native','-lstatic=native','config.rs')
    (work/'dispatch.rs').write_text(run(2,'./config'))
    report['rungs']['2'][-1].update(descriptors=sum(line.startswith('[') for line in (work/'dispatch.rs').read_text().splitlines()))

def mounted():
    from check import target
    prev=dict(os.environ)
    flags='--cfg exact_native --cfg exact_scene_admission'
    try:
        os.environ.update(CARGO_TARGET_DIR=str(target/'cp_native_cfg'),RUSTFLAGS=flags)
        log=run(2,'cargo','build','--offline','--locked','--message-format=json',
                '-p','exact-core-plan',cwd=rust,rustflags=flags)
    finally:
        os.environ.clear()
        os.environ.update(prev)
    libs={}
    paths=set()
    for line in log.splitlines():
        if not line.startswith('{'): continue
        ev=json.loads(line)
        if ev.get('reason')=='build-script-executed' and 'exact-core-plan' in ev['package_id']:
            out=Path(ev['out_dir'])
        for path in ev.get('filenames',[]):
            if path.endswith(('.rlib','.so','.dylib')):
                paths.add(Path(path).parent)
                libs[ev['target']['name']]=path
    (work/'paths.args').write_text(''.join(f'-Ldependency={p}\n' for p in sorted(paths)))
    visit(libs,out,True)
