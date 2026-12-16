"""Recheck named replacements touching a changed module, stopping at first refusal."""
import json, os, shutil, subprocess, sys, tempfile
from pathlib import Path
import mutations

name=sys.argv[1]
src=Path(name+'.lsrk')
s=src.read_text()
env=dict(os.environ,POLICY_TYPES=str(Path('../types.lsrk').resolve()),POLICY_SAMPLE=name)
def check(path,mode):
    return subprocess.run(['bash','check.sh',mode],cwd=path,env=env,capture_output=True,text=True)
refused={}
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/'policy'
    shutil.copytree('.',path)
    for mode in ['fast','fault']:
        r=check(path,mode)
        assert not r.returncode,r.stdout[-800:]+r.stderr[-800:]
    for key,(a,b) in mutations.faults.items():
        if a not in s: continue
        (path/src).write_text(s.replace(a,b))
        for mode in ['fast','fault']:
            r=check(path,mode)
            if r.returncode:
                assert 'laser_test_lo_policy_' in r.stdout+r.stderr,(key,r.stdout[-600:],r.stderr[-600:])
                refused[key]=mode
                print(key,mode,flush=True)
                break
        assert key in refused,key
Path('oracle/sweep',name+'-named.json').write_text(json.dumps(refused,indent=2)+'\n')
