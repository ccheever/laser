from pathlib import Path
import json,os,shutil,sys,subprocess
import check as c
from replay import lit

parts=['hourly.lsrk','workers.lsrk','outcome.lsrk']

def stage():
    loop=Path(os.environ.get('LO_PARENT','..'))
    c.work.mkdir(parents=True,exist_ok=True)
    c.stage()
    for module in ('tree_digest','process_output'):
        shutil.copy(loop/'shared'/(module+'.lsrk'),c.work)
    for module in ('number','fields'):
        shutil.copy(loop/'storage/vendor/base'/(module+'.lsrk'),c.work)
    shutil.copy(loop/'schedule/admission.lsrk',c.work/'schedule.lsrk')
    (c.work/'process.lsrk').write_text((loop/'process/policy.lsrk').read_text().split('\n',1)[1])
    storage=loop/'storage'
    (c.work/'storage.lsrk').write_text('\n'.join((storage/k).read_text() for k in (storage/'order').read_text().splitlines()))
    imports={}
    body=[]
    for name in dict.fromkeys(c.order+parts):
        for line in Path(name).read_text().splitlines():
            if line.startswith('from "'):
                head,symbols=line.split(' import ')
                imports.setdefault(head,{}).update(dict.fromkeys(symbols.split(', ')))
            else:
                body.append(line)
    source=''.join(k+' import '+', '.join(v)+'\n' for k,v in imports.items())+'\n'.join(body)+'\n'
    (c.work/'dispatch.lsrk').write_text(source)
    return source

def walks():
    yield Path('oracle/hourly.in').read_text()
    i=0
    for prune in range(3):
        for only in (0,1):
            for count in (0,3):
                phases=[1,2,3,4]
                if prune==2 and only:
                    phases=[]
                else:
                    running=count and prune!=2
                    if running: phases.append(5)
                    phases.append(6)
                    if running: phases.append(7)
                    if prune!=1 and only==0: phases.extend([8,9])
                    if running: phases.extend([10,11])
                    phases.append(13)
                seq=[(phases,0,0,1 if not phases else 0)]
                for j,phase in enumerate(phases):
                    for cancel in (False,True):
                        trace=phases[:j+1]
                        if phase!=13 and (phase>2 or phase==2 and cancel): trace=trace+[13]
                        seq.append((trace,0 if cancel else phase,phase if cancel else 0,2 if cancel else 1))
                for trace,fail,cancel,status in seq:
                    published=int(11 in trace and fail!=11)
                    yield f'pub fn test_lo_dispatch_walk_{i}()->bool:\n\tfacets fuel\n\treturn lo_dispatch_walk(prune:{prune},only:{only},commands:{count},fail_at:{fail},cancel_at:{cancel},want:{lit(bytes(trace))},status:{status},published:{published})'
                    i+=1
    yield Path('oracle/owner.in').read_text()

def test(source):
    (c.work/'owner.lsrk').write_text(source+'\n'.join(walks())+'\n')
    r=json.loads(c.run([c.laser,'test','owner.lsrk','--json']))
    assert r['ok'] and len(r['arms'])==3 and not r['entry_errors'] and len(r['entries'])==1
    assert r['entries'][0]['status']=='complete' and r['passed']>=100
    return {k:r[k] for k in ['arms','passed','failed','entry_errors']}

if __name__=='__main__':
    c.work=c.work/'runtime'
    source=stage()
    if c.mode=='check':
        print(c.run([c.laser,'check','dispatch.lsrk','--json'])[:500])
    else:
        print(c.build(),flush=True)
        print(test(source),flush=True)
