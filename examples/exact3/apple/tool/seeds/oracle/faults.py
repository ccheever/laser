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
    ('M1 overlap','i+=needle.len','i+=1'),
    ('M6 final position','needle.len<=s.len-i','needle.len<s.len-i'),
    ('M7 hex case','0123456789abcdef','0123456789ABCDEF'),
    ('M2 UTF-8 byte 3','&0x80808080','&0x00808080'),
    ('M3 exact refusal','n>as_u64(capacity)','n>=as_u64(capacity)'),
    ('M4 escape boundary','mid*4)<=x','mid*4)<x'),
    ('M5 missing anchor','hits.count!=1','hits.count>1'),
    ('M8 slash','dir.len>0 and dir[dir.len-1]!=47','dir.len>0'),
    ('M10 curdir','stop-p==1 and path[p]==46','false'),
    ('M11 first duplicate','if j>0 and at_seeds_compare','if j>1 and at_seeds_compare'),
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
            from results import complete
            complete(detail,'fault.lsrk')
            if label=='control':
                assert detail['ok'] and run.returncode==0
            else:
                assert run.returncode==1 and detail['failed'] and not detail['ok'], (label,detail)
                regression={'M2':'test_utf8_high_byte','M3':'test_exact_unknown_size','M4':'test_debug_transitions'}
                if label[:2] in regression:
                    assert not detail['fuel_exhausted']
                    failure=next(f for f in detail['failures'] if f['test']==regression[label[:2]])
                    assert failure['pilot']=='Ok(0)' and failure['o3_success'] and failure['checked_success'],failure
                result[label]=detail['failed']
            (w/'faults.json').write_text(json.dumps(result,indent=2))
    return result
