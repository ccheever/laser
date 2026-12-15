"""Seed additional faults in behavior that the uniform sample can miss."""
import json, os, re, shutil, subprocess, tempfile
from pathlib import Path
import mutate

faults=[
    ('jobs','n>limit','n>=limit'),
    ('jobs','return cores-n','return cores'),
    ('schedule','if failed: state[tail+1]=1','if failed: state[tail+1]=0'),
    ('schedule','return base+1','return base'),
    ('schedule','if not present: return 0','if not present: return 1'),
    ('recipe','if simulator: return at_ci_copy','if not simulator: return at_ci_copy'),
    ('archive','let images=vectors and i%6>=3','let images=vectors and i%6>3'),
    ('inputs','if at_ci_response(arg): return 6','if at_ci_response(arg): return 7'),
    ('inputs','b"ICU4X_DATA_DIR"): return 4','b"ICU4X_DATA_DIR"): return 5'),
    ('keys','if not bypass:', 'if bypass:'),
    ('scope','if dev[j]!=0: continue','if dev[j]==0: continue'),
    ('scope','name.len-9,b"_tests.rs"','name.len-9,b"_tests.rx"'),
    ('loader','remaining>=3 and','remaining>3 and'),
    ('output','if outcome==1:', 'if outcome==2:'),
    ('config','if release and not valid: return 1','if release and not valid: return 0'),
    ('stream','if used>=56:', 'if used>56:'),
    ('stream','if framed: prefix=8','if framed: prefix=7'),
]
def run():
    outcomes=[]
    env=os.environ.copy()
    if env.get('AT_SDKROOT'): env['SDKROOT']=env['AT_SDKROOT']
    with tempfile.TemporaryDirectory(dir=env['W']) as temp:
        root=Path(temp)
        for file in Path('vendor/base').rglob('*.lsrk'):
            shutil.copyfile(file,root/file.name)
        for i,(name,old,new) in enumerate(faults):
            source=Path(name+'.lsrk').read_text()
            assert source.count(old)==1,(name,old)
            body=mutate.body(name)
            assert body.count(old)==1,(name,old)
            (root/'probe.lsrk').write_text(body.replace(old,new))
            p=subprocess.run([env['LASER'],'test','probe.lsrk'],cwd=root,env=env,text=True,
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            log=Path(env['W'])/('targeted-%02d.log'%i)
            log.write_text(p.stdout)
            failures=re.findall(r'FAIL (test_\w+):',p.stdout)
            if not p.returncode or not failures:
                raise RuntimeError((name,old,p.returncode,p.stdout[-600:]))
            print(name,old,'refused',flush=True)
            outcomes.append(dict(file=name+'.lsrk',was=old,became=new,exit=p.returncode,failed=len(failures),first=failures[0]))
    return dict(command='python3 -B oracle/targeted.py',refused=len(outcomes),observations=outcomes)

if __name__=='__main__':
    (Path(os.environ['W'])/'targeted.json').write_text(json.dumps(run(),indent=2)+'\n')
