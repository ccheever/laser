"""Refuse each of the hand-written faults separately in the Wasm replay."""
from faults import faults
from pathlib import Path
import subprocess as sp
import sys,os,re,json

refused=[]
for i,(before,after,tag) in enumerate(faults):
    p=sp.run([sys.executable,'-B','oracle/mutate.py','single',str(i)],
             stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
    found=re.search(r'Error: (laser_test_web_records_\w+)',p.stdout)
    if not p.returncode or not found or not found[1].startswith('laser_test_web_records_'+tag):
        print(p.stdout[:1200])
        raise AssertionError((i,tag))
    print(i,found[1],flush=True)
    refused.append(dict(before=before,after=after,test=found[1]))
Path('seeds.json').write_text(json.dumps(dict(compiler=os.environ['LASER_PIN'],refused=refused),indent=2)+'\n')
