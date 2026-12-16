"""Preserve unfiltered failures, using cargo target totals over child logs."""
from pathlib import Path
import json
import os
import re

def summarize(base, command, statuses):
    result={'command':command}
    log=[]
    for kind in ['stock','adapter']:
        path=base/(kind+'-full.log')
        data=path.read_text()
        targets=re.split(r'^\s*(?:Running (?:unittests|tests/)|Doc-tests )',data,flags=re.M)[1:]
        counts=[0,0,0]
        names=[]
        for target in targets:
            summaries=list(re.finditer(
                r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',
                target,re.M))
            assert summaries, target[-600:]
            final=summaries[-1]
            passed,failed,ignored=map(int,final.groups())
            counts=[a+b for a,b in zip(counts,(passed,failed,ignored))]
            if failed:
                before=target[:final.start()]
                block=before.rsplit('\nfailures:\n',1)[-1].strip()
                cases=block.split()
                assert len(cases)==failed,block[-300:]
                names.extend(cases)
                details=before.split('\nfailures:\n',1)[-1]
                log.append(kind+' '+target.splitlines()[0]+'\n'+details+final.group())
        assert targets
        result[kind]=dict(exit=statuses[kind],passed=counts[0],failed=counts[1],
                          ignored=counts[2],failures=names,targets=len(targets))
    for a,b in [('stock','adapter'),('adapter','stock')]:
        result[a+'_only']=sorted(set(result[a]['failures'])-set(result[b]['failures']))
    details='\n\n'.join(log).replace(str(base),'$FULL')
    details=details.replace(os.environ['TMPDIR'],'$TMPDIR').replace(str(Path.home()),'$HOME')
    Path('oracle/full-failures.log').write_text(details+'\n')
    Path('oracle/full.json').write_text(json.dumps(result,indent=2)+'\n')
    return result

def same(result):
    for key in ['stock','adapter']:
        row=result[key]
        if row['exit']!=(101 if row['failed'] else 0): return False
    return (not result['adapter_only'] and not result['stock_only'] and
            all(result['stock'][k]==result['adapter'][k] for k in ['passed','ignored','failed','targets']))
