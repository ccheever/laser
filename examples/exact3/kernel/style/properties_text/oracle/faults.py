"""Batch independent faults without changing production code or sharing mutable state."""
from test_report import complete
import csv, json, re
from focus import decl, identifiers

# A test calls only its own renamed variant. Helpers outside the reverse
# call graph remain identical, including the decimal reader and schema ROM.
def variant(source, name, before, after):
    assert before!=after and source.count(before)==1, (name,before)
    matches=list(decl.finditer(source))
    units={match[1]:source[match.start():matches[i+1].start() if i+1<len(matches) else len(source)]
           for i,match in enumerate(matches)}
    affected={key for key,body in units.items() if before in body}
    assert len(affected)==1,name
    graph={key:identifiers(body) for key,body in units.items()}
    while True:
        extra={key for key,deps in graph.items() if deps & affected}-affected
        if not extra:break
        affected.update(extra)
    rename=re.compile(r'\b('+'|'.join(map(re.escape,affected))+r')\b')
    result=[]
    calls=[]
    for key,body in units.items():
        if key not in affected:continue
        changed=body.replace(before,after).replace('@export_abi\n','').replace('pub fn ','fn ')
        result.append(rename.sub(lambda m:'fault_'+name+'_'+m[0],changed))
        if key.startswith('test_'):calls.append(f'fault_{name}_{key}()')
    entry=f'test_fault_{name}'
    result.append(f'\n@export_abi\nfn {entry}() -> bool:\n\tfacets fuel\n')
    for call in calls:
        result.append(f'\tif not {call}: return false\n')
    if 'ks_replay_properties_text' in affected:
        result.append(f'\treturn fault_{name}_ks_replay_properties_text(KS_FAULT_DATA)\n')
    else:
        assert calls,name
        result.append('\treturn true\n')
    return ''.join(result)

def check(here,body,tests,run,laser,arms,work):
    # The unmodified suite ran before this pass. Use the same ordered
    # bytes in one loop so a fault stops at its first differing record.
    fixture,generated=tests.split('\n@export_abi\nfn test_ks_properties_text_',1)
    payload=''.join(re.findall(r'ks_replay_properties_text\(b"([^"]+)"\)',generated))
    assert payload and len(payload)//4==sum(len(bytes.fromhex(r.split()[1]))
        for path in ('vectors.txt','positive-zero.txt') for r in (here/path).read_text().splitlines())
    source=body+'\n'+fixture
    head=re.sub(r'\btest_ks_pt_', 'control_ks_pt_',source)
    head+=f'\nconst KS_FAULT_DATA: Slice[u8]=b"{payload}"\n'
    checks=re.findall('fn (control_ks_pt_\\w+)\\(',head)
    head+='\n@export_abi\nfn test_original() -> bool:\n\tfacets fuel\n'
    for call in checks:head+=f'\tif not {call}(): return false\n'
    head+='\treturn ks_replay_properties_text(KS_FAULT_DATA)\n'
    faults=list(csv.reader((here/'mutations.tsv').read_text().splitlines(),delimiter='\t'))
    refused=[]
    for i in range(0,len(faults),25):
        batch=faults[i:i+25]
        path=work/f'faults_{i}.lsrk'
        path.write_text(head+'\n'.join(variant(source,*f) for f in batch))
        r=json.loads(run('env',laser,'test',path,'--pilot-fuel','400000000','--json',rejected=True))
        complete(r,[path],True)
        assert r['arms']==arms and not r['fuel_exhausted']
        expected={'test_fault_'+name for name,_,_ in batch}
        failed={f['test'] for f in r['failures']}
        assert failed==expected and r['passed']==1,(expected-failed,failed-expected)
        refused.extend(name for name,_,_ in batch)
        print(len(refused),'mutations refused',flush=True)
    return refused
