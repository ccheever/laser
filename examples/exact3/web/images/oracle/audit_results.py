"""Require matching K source, pins and all requested executions before reporting."""
import csv, json, os, hashlib
from pathlib import Path

def retry(work,r):
    """Retry a surviving seed against the final corpus. Try all matching positions."""
    import subprocess, sys, tempfile, shutil
    cmd=[sys.executable,'-B',str(Path('oracle/mutant.py').resolve())]
    p=Path(r['file'])
    lines=p.read_text().splitlines(keepends=True)
    index=int(r['line'])-1
    line=lines[index]
    was=r['was']
    assert was in line
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        root=Path(tmp)
        for f in Path('order').read_text().split()+['order','oracle/state.lsrk']:
            shutil.copyfile(f,root/Path(f).name)
        for at in [-1]+[i for i in range(len(line)) if line.startswith(was,i)]:
            if at>=0:
                lines[index]=line[:at]+r['became']+line[at+len(was):]
                (root/p).write_text(''.join(lines))
            result=subprocess.run(cmd,cwd=root,capture_output=True,text=True)
            if result.returncode!=(0 if at<0 else 41):
                raise RuntimeError(f'{p} line {index+1} col {at} exit {result.returncode}'+result.stderr[-600:])

def audit(work,files):
    def rows(path):
        with path.open() as f:
            return list(csv.DictReader(f,delimiter='\t'))
    def key(r):
        return tuple(r[x] for x in ('file','line','class','was','became'))
    allowed={key(r) for r in rows(Path('mutation-survivors.tsv')) if r['reason'].strip()}
    summary={}
    for file in files:
        p=Path(file+'.lsrk')
        data=rows(work/(file+'.tsv'))
        text=p.read_text().splitlines()
        assert len(data)==40
        for r in data:
            assert r['file']==p.name and text[int(r['line'])-1].strip().startswith(r['source'].strip()), r
        refused=sum(r['result']=='refused' for r in data)
        equivalent=sum(r['result']=='SURVIVED' and key(r) in allowed for r in data)
        retries=[]
        for r in data:
            if r['result']=='SURVIVED' and key(r) not in allowed:
                retry(work,r)
                retries.append([r['line'],r['was'],r['became']])
        assert refused+equivalent+len(retries)==40 and refused>0
        summary[file]=dict(seeded=len(data),refused=refused+len(retries),equivalent=equivalent,rechecked=retries)
    return summary

def assemble(work):
    def read(name):return json.loads((work/(name+'.json')).read_text())
    out=read('vectors')
    whole=read('full')
    faults=read('seeds')
    files=Path('order').read_text().split()
    sha=hashlib.sha256('\n'.join(Path(f).read_text() for f in files).encode()).hexdigest()
    for key in ['compiler_pin','rust_pin','host']:
        assert out[key]==whole[key]==faults[key]
    assert out['compiler_pin']==os.environ['K_PIN'] and out['rust_pin']==os.environ['EXACT3_PIN']
    assert sha==out['rung1']['sha256']==whole['rung1']['sha256']==faults['sha256']
    assert 'failure' not in out and 'failure' not in faults
    from seeds import faults as requested
    assert faults['seeds']['refused']==[f[0] for f in requested]
    out['rung2']['commands'].extend(['./check.sh seeds','./check.sh mutations'])
    out['rung2']['refused']=faults['seeds']['refused']
    out['rung2']['kmutate']=dict(seed=41,files=audit(work/'mutations',[f[:-5] for f in files if f!='imports.lsrk']))
    out['rung3']=whole['rung3']
    if 'failure' in whole: out['failure']=whole['failure']
    Path('evidence.json').write_text(json.dumps(out,indent=2)+'\n')
    if 'failure' in out: raise RuntimeError(out['failure'])
    assert not out['rung3']['failed_suites']

if __name__=='__main__':
    import sys
    print(audit(Path(os.environ['TMPDIR'])/'mutations',sys.argv[1:]))
