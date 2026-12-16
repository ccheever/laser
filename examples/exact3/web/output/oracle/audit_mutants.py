"""Replay the ten independent changes on the corrected local checker."""
from pathlib import Path as P
import json,os,shutil,subprocess
changes=[
    ('start>=count','start+1>=count'),
    ('s.len-cursor>=2','cursor-s.len>=2'),
    ('if base_validate(script)!=as_u64(script.len): return -2','if false: return -2'),
    ('tag==255','tag==254'),
    ('if i>0:', 'if i>1:'),
    ('word.tag>22 or web_output_tag','word.tag>21 or web_output_tag'),
    ('if i<s.len: i+=1','i+=1'),
    ('let body=words.at(last+2).scope','let body=words.at(last+1).scope'),
    ('tag=44','tag=0'),
    ('lower>122','lower>=122')]
def run(work):
    root=work/'independent'
    if root.exists():shutil.rmtree(root)
    shutil.copytree('.',root)
    env=dict(os.environ,WEB_OUTPUT_PARENT=os.environ.get('WEB_OUTPUT_PARENT',str(P('..').resolve())),CARGO_TARGET_DIR=str(work/'independent-target'))
    p=root/'local_delivery.lsrk'
    original=p.read_text()
    results=[]
    for i,(before,after) in enumerate([('','')]+changes):
        if i:
            assert original.count(before)==1,before
            p.write_text(original.replace(before,after))
        log=work/f'M{i}.log'
        with log.open('w') as out:
            result=subprocess.run(['./check.sh','replay'],cwd=root,env=env,stdout=out,stderr=subprocess.STDOUT)
        print(i,result.returncode,flush=True)
        if not i: assert result.returncode==0
        else:
            results.append(dict(id='M'+str(i),before=before,after=after,exit=result.returncode,refused=result.returncode!=0))
    # F2: the three accepted behaviour changes and M4 must now fail the replay itself.
    assert all(r['refused'] for r in results if r['id'] in ('M1','M4','M6','M9')),results
    return results
if __name__=='__main__':
    work=P(os.environ['TMPDIR'])
    (work/'independent.json').write_text(json.dumps(run(work),indent=2)+'\n')
