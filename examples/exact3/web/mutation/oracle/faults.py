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

def boundaries(source,cases,work,run,laser):
    # Only change the dependency chain of the named case. The original
    # case runs alongside it as the control in the same compilation.
    out=[source]
    for label,chain,old,new in [
        ('m9',['splice','patch','guard_gates','splice_capacity'],'value.len>dst.len-keep','value.len>=dst.len-keep'),
        ('m13',['actions','action_width'],'actions.len%5!=0','actions.len%5>1')]:
        blocks=[]
        for name in chain:
            target=('test_' if name==chain[-1] else '')+'web_mutation_'+name
            body=re.search(r'(?m)^(?:pub )?fn '+target+r'\(.*\n(?:\t.*\n)+',source+'\n'+cases+'\n')[0]
            if name==chain[-1]:out.append(body)
            blocks.append(body)
        text='\n'.join(blocks)
        assert text.count(old)==1
        text=text.replace(old,new)
        for name in chain:
            text=text.replace('web_mutation_'+name+'(',label+'_'+name+'(')
        out.append(text)
    # A failed arena insertion must not ask the caller for a bigger dst.
    for name in ['write_index','slots','actions']:
        body=re.search(r'(?m)^(?:pub )?fn web_mutation_'+name+r'\(.*\n(?:\t.*\n)+',source)[0]
        out.append(body.replace('web_mutation_write_index(', 'fail_index(')
            .replace('count>writes.len','count>0 or count>writes.len').replace('pub fn web_mutation_', 'fn fail_'))
    out.append('''pub fn test_index_refusal() -> bool:
	facets fuel
	var words: FixedArray[u32, 5]=fixed_new()
	var writes: FixedArray[WebMutationWrite, 1]=fixed_new()
	var dst: FixedArray[u8, 64]=fixed_new()
	let nil=words.as_slice().take(0)
	if fail_actions(code: b"", actions: words.as_slice(), writes: writes.as_slice(), strs: nil, text: b"", names: b"", ends: nil, edit error: dst.as_mut_slice())!= -46: return false
	return fail_slots(reached: nil, slots: writes.as_slice(), count: 1, edit dst: dst.as_mut_slice())== -46
''')
    path=work/'audit_boundaries.lsrk'
    path.write_text('\n'.join(out))
    data=json.loads(run(laser,'test',path,'--json','--pilot-fuel','200000000','--native-timeout-ms','3600000',reject=True))
    import test_report
    test_report.complete(data,path,2)
    tests={t['name']:t['status'] for t in data['entries'][0]['tests']}
    assert len(tests)==5 and {k for k,v in tests.items() if v=='failed'}=={'test_m9_splice_capacity','test_m13_action_width'},tests
    print(tests,flush=True)
    return tests
