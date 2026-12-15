"""Check meaningful failures that token mutation cannot directly express."""
from bootstrap import w
from mutant import program
import json, subprocess, tempfile
from pathlib import Path

faults=[
    ('retired name','head-drops-title','Head-drops-title'),
    ('single seed filter','row.infrastructure==0','row.infrastructure==1'),
    ('replacement count','hits.count!=1','hits.count==0'),
    ('empty anchor','hits.count=1','hits.count=0'),
    ('unicode quoting','b"\\\\u{"','b"\\\\x{"'),
    ('path filter','b"swift"','b"Swift"'),
    ('publication','job[8]=as_u64(published)','job[8]=0'),
    ('lost write','job[21]+=n','job[21]+=0'),
    ('cancel','job[4]=3','job[4]=1'),
    ('failure text','stream did not contain valid UTF-8','stream did not contain valid UTF-9'),
    ('release stub','var seedOverride','var seedOverridden'),
]

def check(env):
    result={}
    with tempfile.TemporaryDirectory(dir=w) as folder:
        path=Path(folder)
        source=program(path,True)
        for label,before,after in [('control','',''),*faults]:
            assert before in source
            (path/'fault.lsrk').write_text(source.replace(before,after,1))
            run=subprocess.run([env['LASER'],'test','fault.lsrk','--pilot-fuel','200000000','--json'],
                               env=env,cwd=path,capture_output=True,text=True)
            if not run.stdout.strip().startswith('{'):
                raise ValueError(label+' '+run.stderr[:600])
            detail=json.loads(run.stdout)
            print(label,detail.get('passed'),detail.get('failed'),flush=True)
            if label=='control':
                assert detail['ok'] and run.returncode==0
            else:
                assert detail['failed'] and not detail['ok'], (label,detail)
                result[label]=detail['failed']
            (w/'faults.json').write_text(json.dumps(result,indent=2))
    return result
