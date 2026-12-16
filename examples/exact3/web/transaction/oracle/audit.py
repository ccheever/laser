"""Reject each of the reviewer's surviving edits with a failing K replay case."""
from pathlib import Path
import os, re, shutil, subprocess, tempfile

edits={
    'M6': ('tx_patch','mount.len!=0','mount.len>1'),
    'M8': ('tx_patch','remove.len!=0','remove.len>1'),
    'M10': ('tx_patch','remove.len>=prefix.len','remove.len>prefix.len'),
    'M11': ('tx_wake',' or not path.eq_at(51,b".js")',''),
    'M13': ('tx_wake','\tif not web_transaction_first(edit dst: boot, edit n:, key: WEB_TRANSACTION_VERIFY, value: b""): return -1',''),
}

def probe():
    env=dict(os.environ,WEB_TYPES=str(Path(os.getenv('WEB_TYPES','../types.lsrk')).resolve()),
             TX_JOB=os.environ.get('TX_JOB','')+'-review')
    results={}
    with tempfile.TemporaryDirectory() as temp:
        root=Path(temp)/'copy'
        shutil.copytree('.',root)
        for name,(file,before,after) in edits.items():
            original=Path(file+'.lsrk').read_text()
            assert original.count(before)==1
            path=root/(file+'.lsrk')
            path.write_text(original.replace(before,after))
            proc=subprocess.run(['bash','check.sh','probe'],cwd=root,env=env,text=True,
                                stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            path.write_text(original)
            match=re.search(r'status 0 failed case (\d+)',proc.stdout)
            if not match: raise RuntimeError(proc.stdout[-1200:])
            results[name]=int(match[1])
            assert bool(results[name])==bool(proc.returncode)
            print(name,results[name],flush=True)
    return results

if __name__=='__main__':
    assert all(probe().values())
