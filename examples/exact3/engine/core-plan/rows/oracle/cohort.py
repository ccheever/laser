"""Resolve sibling imports from the lead for the owner-only K build."""
from pathlib import Path
import os,re,shutil

def stage(work):
    parent=Path(os.environ.get('CP_ROWS_PARENT','..')).resolve()
    for path in [parent/'types.lsrk',
                 *(parent/'shared'/f'{name}.lsrk' for name in ('kept_types','kept','value_loan_types','value_loans')),
                 *(parent/'vendor/plan/shared'/f'{name}.lsrk' for name in ('records','values'))]:
        shutil.copyfile(path,work/path.name)

def source(work,inline):
    stage(work)
    # --owner accepts records as sibling imports, but executable helper
    # bodies must be in the entry module. Use the original files verbatim.
    body=Path('cohort.lsrk').read_text()
    imports=[line for line in body.splitlines() if line.startswith('from ') and
             not line.startswith(('from "kept.lsrk"', 'from "values.lsrk"', 'from "records.lsrk"'))]
    units=[]
    for name in ('values','value_loans','kept'):
        text=(work/(name+'.lsrk')).read_text()
        if name=='values':imports+=re.findall(r'^from "records.lsrk".*',text,re.M)
        units.append(inline(text))
    return '\n'.join(imports+units+[inline(body)])

def portable(work,run,laser,evidence):
    import json
    checks=Path('../shared/kept_tests.lsrk').read_text()
    (work/'kept_tests.lsrk').write_text(checks)
    result=json.loads(run(2,laser,'test','kept_tests.lsrk','--json'))
    assert result['ok'] and len(result['entries'])==1 and result['entries'][0]['status']=='complete'
    total=checks.count('pub fn test_cp_kept_')
    assert result['passed']==total and total>0
    evidence['rungs']['2'][-1].update(passed=total,total=total)
    run(1,laser,'build','kept_tests.lsrk','--release','--lean','--target=wasm32','-o','kept.wasm')
    run(2,'node',Path('../oracle/wasm.js').resolve(),'kept.wasm','--suite','kept_tests.lsrk',str(total),passed=total)
