"""One isolated call graph per fault, sharing only unmodified callees."""
import re
import json
from check import OUT, LASER, run

def challenge(code, tests, faults):
    text=code+'\n'+tests
    functions={}
    for m in re.finditer(r'^(?:pub )?fn (\w+)\(.*(?:\n(?:\t.*|(?=\n)))*',text,re.M):
        functions[m[1]]=m[0]
    callers={name:set(re.findall(r'\b(\w+)\(',body)) for name,body in functions.items()}
    blocks=[code, re.sub(r'^pub fn test_lc_', 'fn saved_lc_',tests,flags=re.M)]
    report={}
    for label,(old,new) in faults.items():
        name=next(n for n,body in functions.items() if old in body)
        assert old in code and old!=new and not name.startswith('test_')
        changed={name}
        while True:
            update={n for n,deps in callers.items() if deps & changed}
            if update<=changed: break
            changed.update(update)
        def rename(m):
            ident=m[1]
            if ident.startswith('test_lc_'): return 'test_lc_fault_'+label+'__'+ident[8:]
            return 'fault_'+label+'__'+ident
        pattern=r'\b('+'|'.join(sorted(changed))+r')(?=\()'
        for n,body in functions.items():
            if n not in changed: continue
            if n==name: body=body.replace(old,new,1)
            blocks.append(re.sub(pattern,rename,body))
        report[label]=dict(was=old,became=new,failed=0,tests=0)
    path=OUT/'faults.lsrk'
    path.write_text('\n'.join(blocks))
    out=json.loads(run(LASER,'test',path,'--native-timeout-ms','3600000','--json',failure=True))
    assert not out['ok'] and out['entry_errors']==0 and out['test_report_version']==2
    entry,=out['entries']
    assert entry['status']=='complete' and entry['path']==str(path)
    for case in entry['tests']:
        label=case['name'][len('test_lc_fault_'):].split('__')[0]
        assert case['status'] in ['passed','failed']
        report[label]['tests']+=1
        report[label]['failed']+=int(case['status']=='failed')
    missed=[key for key,v in report.items() if not v['failed']]
    assert not missed,missed
    print(len(report),'mutations refused',flush=True)
    return report
