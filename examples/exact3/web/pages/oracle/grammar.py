"""Resolve the pinned serde_json with Cargo's artifact stream, on either host."""
from pathlib import Path
import os,json


def build(work,run):
    run('rustc','--edition=2021','-O','../../plan/oracle/debug_table.rs','-o',work/'unicode')
    assert run(work/'unicode')==Path('vendor/plan/debug.lsrk').read_text()
    from reference import leaves
    leaves(work)
    manifest=Path(os.environ['RUST_TREE'])/'Cargo.toml'
    head=(manifest.parent/'web/src/head.rs').read_text()
    start=head.index('pub(crate) fn apply_statuses(')
    path=work/'apply_statuses.rs'
    path.write_text(head[start:head.index('\n}',start)+2])
    os.environ['APPLY_STATUSES']=str(path)
    log=run('cargo','build','--locked','--offline','--manifest-path',manifest,
            '--target-dir',work/'json-target','--release','-p','exact-diag','-p','exact-plan','-p','exact-route','--lib','--message-format=json')
    dirs=set()
    lib=plan=route=serde=None
    for line in log.splitlines():
        item=json.loads(line)
        if item.get('reason')!='compiler-artifact': continue
        for file in map(Path,item['filenames']):
            # Serde derives are shared libraries on the host.
            if file.suffix in ('.so','.dylib','.dll','.rlib'):
                dirs.add(file.parent)
            if file.suffix=='.rlib':
                if item['target']['name']=='serde': serde=file
                if item['target']['name']=='exact_route': route=file
                if item['target']['name']=='exact_plan': plan=file
                if item['target']['name']=='serde_json':
                    # Selecting serde_json as the workspace root unifies
                    # preserve_order from unrelated workspace consumers.
                    # The web and diag crates use the sorted map encoding.
                    assert 'preserve_order' not in item['features']
                    lib=file
    assert lib and plan and route and serde
    deps=[s for path in sorted(dirs) for s in ('-L','dependency='+str(path))]
    import controls
    run('rustc','--edition=2021','-Cpanic=abort','-O','oracle/generated.rs','--extern','serde_json='+str(lib),
        '--extern','serde='+str(serde),'--extern','exact_plan='+str(plan),'--extern','exact_route='+str(route),*deps,'-L',work,'-lstatic=pages','-o',work/'generated',env=controls.instrument(work))
