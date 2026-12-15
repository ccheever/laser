"""Reapply the observed cursor fallback survivor in a fresh joined program."""
from pathlib import Path
from replay import program
import hashlib
import json
import os
import re
import subprocess
import tempfile

def check_fallback():
    good=program(['pointer'])
    before='if request==1: return 2'
    after='if request!=1: return 2'
    assert good.count(before)==1
    reports=[]
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as folder:
        for name,body in [('cursor',good),('fault',good.replace(before,after))]:
            path=Path(folder)/(name+'.lsrk')
            path.write_text(body)
            run=subprocess.run([os.environ['LASER'],'test',str(path)],text=True,capture_output=True)
            output=run.stdout+run.stderr
            counts=re.search(r'(\d+)/(\d+) passed',output)
            assert counts,output
            passed,total=map(int,counts.groups())
            if name=='cursor':
                assert run.returncode==0 and passed==total and total>0,output
            else:
                assert run.returncode!=0 and 'FAIL test_gn_grab_protocol' in output and passed<total,output
            reports.append(dict(command='$LASER test $WORK/'+path.name,exit=run.returncode,
                source=hashlib.sha256(body.encode()).hexdigest(),passed=passed,tests=total))
    return dict(mutation=['pointer',before,after],runs=reports)

if __name__=='__main__':
    print(json.dumps(check_fallback()))
