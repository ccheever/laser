"""Run one independent negative control per exported entry in a single module."""
import json,re
from pathlib import Path

def reject(source,cases,work,run,laser):
    output=[]
    names=[]
    # Clone one direct caller per fault. All other calls, including the
    # production entry's own dependencies, still reach the original code.
    tests=re.findall(r'(?m)^pub fn test_web_mutation_\w+\(\) -> bool:\n(?:\t.*\n)+',cases+'\n')
    for match in re.finditer(r'(?m)^pub fn (web_mutation_\w+)\(.*\) -> (i64|bool):\n(?:\t.*\n)+',source+'\n'):
        name,kind=match.groups()
        faulty='altered_'+name
        body=match.group().replace('pub fn '+name,'fn '+faulty)
        replacement=r'\1return not (\2)' if kind=='bool' else r'\1return (\2)+1'
        body,n=re.subn(r'(?m)^([\t]+(?:if .+?: )?)return (.+)$',replacement,body)
        assert n>0
        caller=next(t for t in tests if name+'(' in t.split('\n',1)[1])
        caller=re.sub(r'pub fn test_\w+\(', 'pub fn test_fault_'+name+'(',caller)
        output.extend([body,caller.replace(name+'(',faulty+'(')])
        names.append(name)
    assert sorted(names)==Path('oracle/abi.txt').read_text().splitlines()
    path=work/'negative.lsrk'
    path.write_text(source+'\n'+cases+'\n'+'\n'.join(output))
    result=json.loads(run(laser,'test',path,'--json','--pilot-fuel','200000000','--native-timeout-ms','3600000',reject=True))
    import test_report
    test_report.complete(result,path,len(names))
    print(str(result)[:750],flush=True)
    assert result['failed']==len(names) and result['passed']==cases.count('pub fn test_')
    assert {f['test'] for f in result['failures']}=={'test_fault_altered_'+name for name in names}
    return dict(refused=names,change='increment length or status, invert boolean',controls=result['passed'])
