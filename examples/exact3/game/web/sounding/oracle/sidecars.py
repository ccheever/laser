"""Negative controls on the two example generators, with the original suites."""
import json,os,subprocess
from pathlib import Path as P
out=P(os.environ['CARGO_TARGET_DIR'])/'port-sounding'
def refuse(suite,old,new):
    text=(out/suite).read_text()
    assert text.count(old)==1
    file=out/('bad_'+suite.replace('-','_'))
    file.write_text(text.replace(old,new))
    r=subprocess.run([os.environ['LASER'],'test',file,'--json'],capture_output=True,text=True)
    assert r.returncode==1 and json.loads(r.stdout)['failed']>0,(old,r.stdout[:400])
    return old+' => '+new
print(json.dumps([refuse('suite.lsrk','name:b"master"','name:b"mastfr"'),
                  refuse('page-suite.lsrk','dst.len<2746','dst.len<=2746')]))
