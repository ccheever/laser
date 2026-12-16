import json, os
from pathlib import Path

def compare(run,work,tree,stage):
    src=(tree/'web/src/derive.rs').read_text()
    ref=work/'page_reference.rs'
    ref.write_text(src[src.index('fn field_view'):src.index('pub(crate) fn scalar_page_item')]
                   +src[src.index('fn typed_view'):src.index('pub(crate) fn length_input')])
    records=run('cargo','build','--offline','--locked','--manifest-path',tree/'Cargo.toml',
                '-p','exact-plan','-p','exact-kernel-style','--message-format=json')
    libs=[Path(path) for row in map(json.loads,records.splitlines()) for path in row.get('filenames',())
          if path.endswith(('.rlib','.so','.dylib'))]
    plan=next(path for path in libs if path.name=='libexact_plan.rlib' or path.name.startswith('libexact_plan-'))
    deps=['-Ldependency='+str(d) for d in sorted({p.parent for p in libs})]
    exe=work/'page-peer'
    run('rustc','--edition=2021','-O','oracle/page_peer.rs','--extern','exact_plan='+str(plan),
        '--extern','windows_k='+str(work/'libwindows_k.rlib'),*deps,'-L',work,'-o',exe,
        env=dict(os.environ,PAGE_REFERENCE=str(ref)))
    total,accepted=map(int,run(exe).split())
    assert total>=1_000_000 and 0<accepted<total
    stage['page_subjects']=dict(total=total,accepted=accepted)
