"""The eight independent review edits. Require a replay failure, never a hash mismatch."""
from pathlib import Path
import json, os, shutil, subprocess, tempfile
edits=[
    ('unit',121,'while n>0 and path[n-1]==47','if n>0 and path[n-1]==47'),
    ('owners',226,'if file[j]==47','if false'),
    ('owners',225,'j in i..<end','j in i+1..<end'),
    ('changes',149,'both: false','both: true'),
    ('transition',137,'==3:', '==1:'),
    ('transition',54,'dst[i]-48','dst[i]-47'),
    ('lookup',19,'s.count>path.len','s.count>=path.len'),
    ('transition',13,'path.count>prefix.len','path.count>=prefix.len'),
]
results={}
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/'policy'
    shutil.copytree('.',path)
    passed=set()
    for i,(name,line,old,new) in enumerate(edits,1):
        env=dict(os.environ,POLICY_TYPES=str(Path('../types.lsrk').resolve()),POLICY_SAMPLE=name)
        def run():
            return subprocess.run(['bash','check.sh','fast'],cwd=path,env=env,text=True,
                                  stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        f=path/(name+'.lsrk')
        if name not in passed:
            clean=run()
            assert clean.returncode==0,clean.stdout[-900:]
            passed.add(name)
        original=f.read_text()
        lines=original.splitlines(True)
        assert old in lines[line-1], (line,lines[line-1][:120])
        lines[line-1]=lines[line-1].replace(old,new,1)
        f.write_text(''.join(lines))
        mutant=run()
        f.write_text(original)
        failures=[s.split()[0] for s in mutant.stdout.splitlines() if s.lstrip().startswith('laser_test_lo_policy_')]
        assert mutant.returncode and failures,(i,mutant.stdout[-900:])
        results['M'+str(i)]=failures[0]
        print(i,failures[0],flush=True)
Path('oracle/review-faults.json').write_text(json.dumps(results,indent=2)+'\n')
