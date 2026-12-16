"""Replay a sampled edit again when a new test distinguishes its result."""
from pathlib import Path
import json, os, subprocess, sys, time
from sweep_state import records,write
import run, sweep
import test_report

def check(path,code,failed):
    path.write_text(code)
    start=time.monotonic()
    p=subprocess.run([os.environ['LASER'],'test',path,'--json'],capture_output=True,text=True)
    assert p.returncode==int(failed),(p.returncode,p.stdout[:400],p.stderr[:400])
    data=json.loads(p.stdout)
    test_report.complete(data,[path],failed)
    assert data['arms']==['native-o3','native-asan-ubsan','pilot']
    print(path.name,data['passed'],data['failed'],flush=True)
    return int(time.monotonic()-start)

def recheck(unit,lines):
    tmp=Path(os.environ['TMPDIR'])
    data=tmp/(unit+'.tsv')
    samples=records(data)
    picked=[r for r in samples if r['result']=='SURVIVED' and r['line'] in lines]
    assert set(lines)=={r['line'] for r in picked}
    source=run.here.parent/unit
    original=sweep.joined(source)
    template=sweep.replay(source)
    if template.count(original)!=1:
        template=run.code()+'\n'+run.tests()
    assert template.count(original)==1
    check(tmp/('unchanged_'+unit),template,False)
    for i,r in enumerate(picked):
        raw=source.read_text().splitlines()
        j=int(r['line'])-1
        assert raw[j].strip()==r['source'] and raw[j].count(r['was'])==1
        raw[j]=raw[j].replace(r['was'],r['became'])
        copy=tmp/('change_'+unit)
        copy.write_text('\n'.join(raw)+'\n')
        edited=template.replace(original,sweep.joined(copy))
        assert edited!=template
        r['seconds']=str(check(tmp/(f'again_{i}_'+unit),edited,True))
        r['result']='refused'
    write(data,samples)

if __name__=='__main__':
    os.chdir(run.root)
    recheck(sys.argv[1],sys.argv[2:])
