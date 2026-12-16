"""Two initial sizing survivors need the native owner or a bounded candidate arena."""
import hashlib
import json
from sizing_history import original as historical
from pathlib import Path

import check
import groups
from seams import once


def edits(text, before, after):
    return text, once(text,before,after)


def verify(run,laser,work):
    files=[Path('vendor/layout/unit/types.lsrk'),Path('vendor/layout/unit/lib.lsrk'),
           groups.schema,*groups.track_inputs(),*groups.sources([Path('sizing')])]
    source='\n'.join(historical(p) for p in files)
    record={}
    def sha(text):
        return hashlib.sha256(text.encode()).hexdigest()
    bound='var candidates: Arena[u32]=arena_new(0)'
    limited=once(source,bound,bound.replace('(0)','(1)'))+'\n'+Path('oracle/sizing_refusal.lsrk').read_text()
    for changed,text in enumerate(edits(limited,'if s.overflow: return LU_SUM_MAX','if true: return LU_SUM_MAX')):
        path=work/f'limited{changed}.lsrk'
        path.write_text(text)
        proof=json.loads(run(laser,'test',path,'--json',reject=bool(changed)))
        assert set(proof['arms'])=={'native-o3','native-asan-ubsan','pilot'}
        assert proof['passed']==1-changed and proof['failed']==changed
        if changed:
            failure,=proof['failures']
            assert failure['test']=='test_gd_sz_candidate_limit'
            assert all(failure[a].endswith(' 0 0') for a in ('native-o3','native-asan-ubsan'))
            assert failure['pilot']=='Ok(0)'
        record[f'limited{changed}']=sha(text)
    original=source+historical('sizing/owner.lsrk')
    for changed,text in enumerate(edits(original,'checked_math: bool=false','checked_math: bool=true')):
        folder=work/f'default{changed}'
        folder.mkdir()
        src=folder/'sizing.lsrk'
        src.write_text(text)
        run(laser,'build',src,'--owner','GdSizing','--lean','--release','--emit-abi',folder,
            '--static-lib',folder/'libgd.a','--json')
        (folder/'owner.rs').write_text(historical('sizing/oracle/owner.rs'))
        exe=folder/'probe'
        run('rustc','--edition=2021',folder/'owner.rs','-Lnative='+str(folder),'-lstatic=gd','-o',exe)
        answer=run(exe,reject=bool(changed))
        if changed:
            assert 'left: 9223372036854775807' in answer and 'right: 100' in answer,answer[-350:]
        else:
            assert answer.strip()=='96'
        record[f'default{changed}']=sha(text)
    record['owner_test']=sha(historical('sizing/oracle/owner.rs'))
    return record


if __name__=='__main__':
    result=verify(check.run,check.laser,check.work)
    result.update(compiler=check.evidence['compiler'],rust=check.evidence['rust'])
    output=Path('oracle/sizing-followup.json')
    output.write_text(json.dumps(result,indent=2)+'\n')
    print('Bounded candidate refusal and default arithmetic rejected both substitutions')
