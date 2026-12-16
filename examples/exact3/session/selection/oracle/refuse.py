"""Exercise each single fault in its own call graph in one Laser test file."""
import re,json,subprocess
from pathlib import Path


def variants(source,tests,seeds):
    # Keep record types and providers identical. Clone a changed function,
    # then each of its callers up to and including every affected test.
    functions={}
    for doc in [source,tests]:
        entries=list(re.finditer(r'^(?:pub )?fn (\w+)\(|^(?:pub )?(?:record|sum|const) |^@export_abi',doc,re.M))
        for i,m in enumerate(entries):
            if not m[1]:continue
            stop=entries[i+1].start() if i+1<len(entries) else len(doc)
            functions[m[1]]=doc[m.start():stop]
    graph={name:set(re.findall(r'\b(\w+)\(',body)) for name,body in functions.items()}
    copies=[]
    expected={}
    for n,line in enumerate(seeds):
        old,new=line.split('\t')
        name=next(name for name,body in functions.items() if old in body)
        affected={name}
        while True:
            callers={f for f,refs in graph.items() if affected & refs}
            if callers<=affected: break
            affected.update(callers)
        prefix=f'test_ses_mut_{n}_'
        expected[prefix]=line
        names={key:(prefix if key.startswith('test_') else f'ses_mut_{n}_')+key for key in affected}
        assert any(k.startswith('test_') for k in names),line
        for key,text in functions.items():
            if key not in affected: continue
            if name==key: text=text.replace(old,new,1)
            copies.append(re.sub(r'\b(\w+)\(',lambda m:names.get(m[1],m[1])+'(',text))
    return '\n'.join(copies),expected


def check(laser,source,tests,work,complete):
    variants_text,expected=variants(source,tests,Path('oracle/seeds.tsv').read_text().splitlines())
    # Keep test helpers, but only run the changed graphs here.
    support=re.sub(r'^pub fn test_\w+\(.*?(?=^(?:pub )?fn |\Z)','',tests,flags=re.M|re.S)
    path=work/'negative.lsrk'
    path.write_text(source+support+'\n'+variants_text)
    p=subprocess.run([laser,'test',path,'--json','--native-timeout-ms','3600000'],capture_output=True,text=True)
    try:
        result=complete(json.loads(p.stdout),path)
    except Exception:
        print(p.stderr[-1500:],p.stdout[:2000],flush=True)
        raise
    assert p.returncode==1 and result['failed']>0 and not result['fuel_exhausted']
    failed=[t['name'] for t in result['entries'][0]['tests'] if t['status']=='failed']
    accepted=[line for prefix,line in expected.items() if not any(name.startswith(prefix) for name in failed)]
    assert not accepted,accepted
    print('Targeted mutations rejected',len(expected),flush=True)
    return dict(command='$LASER test $BUILD/negative.lsrk --json --native-timeout-ms 3600000',
                tests=result['passed']+result['failed'],failed=failed,rejected=list(expected.values()))
