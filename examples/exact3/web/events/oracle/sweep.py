"""Reuse measurements only for identical K files and identical projected tests."""
import hashlib, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
records = Path('oracle/kmutate/inputs.json')

def hash_file(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def signature(src, folder, tests):
    # mutate.py's projection includes every reachable helper and test body.
    env = dict(os.environ, EVENT_ROOT=str(root), EVENT_FILE=src.name, EVENT_TESTS=str(tests))
    return subprocess.check_output(['python3','-B',root/'oracle/mutate.py','--digest'],
                                   env=env,cwd=folder,text=True).strip()

def measure():
    saved = json.loads(records.read_text()) if records.is_file() else {}
    current = {}
    rerun = []
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        stage = Path(tmp)
        tests = stage/'tests'
        subprocess.run(['./check.sh','prepare'],env=dict(os.environ,EVENT_TESTS=str(tests)),check=True)
        files = sorted(root.glob('*.lsrk'))
        for src in files:
            shutil.copyfile(src,stage/src.name)
        for src in files:
            path = records.parent/(src.name+'.tsv')
            old = saved.get(src.name,{})
            digest = signature(src, stage, tests)
            if (old.get('suite_sha256')==digest and old.get('compiler_pin')==os.environ['K_PIN'] and path.exists()
                    and old.get('tsv_sha256')==hash_file(path)):
                current[src.name] = old
                print('reuse',src.name,old['compiler_pin'],flush=True)
            else:
                current[src.name] = dict(suite_sha256=digest,compiler_pin=os.environ['K_PIN'])
                rerun.append(src.name)
    if '--verify' in sys.argv:
        assert not rerun,('stale mutation results',rerun)
        return
    if rerun:
        for name in rerun:
            subprocess.run(['oracle/audit.sh',name],check=True)
            current[name]['tsv_sha256'] = hash_file(records.parent/(name+'.tsv'))
            saved[name]=current[name]
            records.write_text(json.dumps(saved,sort_keys=True,indent=2)+'\n')

if __name__=='__main__':
    measure()
