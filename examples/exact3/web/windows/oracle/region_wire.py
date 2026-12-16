"""Select the same whole declarations as core-regions' join for cr_own."""
import re
from pathlib import Path

def wire():
    keep=('CE_BAD','CE_SPACE','CE_WIDTH','ce_instruction')
    parts={}
    for name in ['strings','wire']:
        source=Path('vendor/engine/core-eval/'+name+'.lsrk').read_text()
        for part in re.split(r'(?m)(?=^(?:pub )?(?:const|fn|record|sum) )',source):
            match=re.match(r'(?:pub )?(?:const|fn) (\w+)',part)
            if match and match[1] in keep:
                parts[match[1]]=part.rstrip()+'\n'
    return '\n'.join(parts[k] for k in keep)
if __name__=='__main__':
    print(wire(),end='')

def compare(run,work,stage,tree):
    import json
    lines=run('cargo','build','--offline','--locked','--manifest-path',tree/'Cargo.toml',
              '-p','exact-core-regions','--message-format=json')
    libraries=[Path(f) for row in map(json.loads,lines.splitlines()) for f in row.get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    regions=next(f for f in libraries if f.name.startswith('libexact_core_regions'))
    plan=next(f for f in libraries if f.name.startswith('libexact_plan-'))
    deps=['-Ldependency='+str(d) for d in sorted({f.parent for f in libraries})]
    import os
    visit=(tree/'web/src/active.rs').read_text()
    (work/'visit.rs').write_text(visit[visit.index('fn visit('):visit.index('pub(crate) fn handler_codes')])
    os.environ['VISIT']=str(work/'visit.rs')
    exe=work/'pages-oracle'
    run('rustc','--edition=2021','-O','oracle/pages.rs','--extern','exact_core_regions='+str(regions),'--extern','exact_plan='+str(plan),
        *deps,'-L',work,'-lstatic=windows','-o',exe)
    trials,accepted,literals,scope=map(int,run(exe).split())
    stage['scope_trials']=scope
    assert scope>=1_000_000
    stage['view_literal_trials']=literals
    stage['page_key']=dict(trials=trials,accepted=accepted)
