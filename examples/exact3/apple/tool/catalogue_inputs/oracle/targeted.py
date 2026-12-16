"""Seed additional faults in behavior that the uniform sample can miss."""
import json, os, re, shutil, subprocess, tempfile
from pathlib import Path
import mutate

faults=[
    ('archive','return prior','return prior|1'),
    ('archive','dst[p+2]=as_u8((n>>8)&255)','dst[p+2]=as_u8((n>>16)&255)'),
    ('queue','if q.failed: queue[2]=1','if q.failed: queue[2]=0'),
    ('queue','capacity: saved.len','capacity: count'),
    ('queue','if not at_recipe_queue_idle','if at_recipe_queue_idle'),
    ('queue','success: task.status==1','success: task.status!=1'),
    ('projection','node: row.source','node: row.version'),
    ('projection','if fields.len-pos<4','if fields.len-pos<=4'),
    ('projection','child=events[child+11]','child=0'),
    ('watch','order[0]=slot','order[0]=0'),
    ('storage','after:,manifests: same','after:,manifests: true'),
    ('storage','if status==1: return -as_i64(i)-1','if status==1: return 1'),
    ('storage','if call.phase==2: return -1','if call.phase==2: return 0'),
    ('storage','if job.live!=0 or job.generation==generation','if job.live!=0 or job.generation!=generation'),
    ('jobs','n>limit','n>=limit'),
    ('jobs','return cores-n','return cores'),
    ('schedule','if failed: state[tail+1]=1','if failed: state[tail+1]=0'),
    ('schedule','return base+1','return base'),
    ('schedule','if not present: return 0','if not present: return 1'),
    ('recipe','if simulator: return at_ci_copy','if not simulator: return at_ci_copy'),
    ('archive','let images=vectors and i%6>=3','let images=vectors and i%6>3'),
    ('archive','stop<start or stop>data.len','stop>data.len'),
    ('archive','if i>51: return 0','if i>52: return 0'),
    ('archive','if i>51: return 0','if false: return 0'),
    ('recipe','if index==3:', 'if index>=3:'),
    ('recipe','if index==3:', 'if index!=3:'),
    ('recipe','a.len==b.len','a.len>=b.len'),
    ('archive','at_ci_copy(b"exact_canvas_images"', 'at_ci_copy(b"wrong_canvas_images"'),
    ('inputs','if at_ci_response(arg): return 6','if at_ci_response(arg): return 7'),
    ('inputs','b"ICU4X_DATA_DIR"): return 4','b"ICU4X_DATA_DIR"): return 5'),
    ('keys','if not bypass:', 'if bypass:'),
    ('scope','if dev[j]!=0: continue','if dev[j]==0: continue'),
    ('scope','name.len-9,b"_tests.rs"','name.len-9,b"_tests.rx"'),
    ('loader','remaining>=3 and','remaining>3 and'),
    ('output','if outcome==1:', 'if outcome==2:'),
    ('cargo_config','if release and not valid: return 1','if release and not valid: return 0'),
    ('stream','if used>=56:', 'if used>56:'),
    ('stream','if framed: prefix=8','if framed: prefix=7'),
]
def run():
    import cache
    saved=Path('oracle/targeted-pins.json')
    prior=json.loads(saved.read_text()) if saved.exists() else []
    retained={(r['file'],r['was'],r['became']):r for r in prior}
    pin=os.environ.get("K_PIN")
    if not pin:
        version=subprocess.check_output([os.environ['LASER'],'--version'],text=True)
        pin=re.search(r'git=([a-f0-9]{40})',version)[1]
    outcomes=[]
    history=[]
    env=os.environ.copy()
    if env.get('AT_SDKROOT'): env['SDKROOT']=env['AT_SDKROOT']
    with tempfile.TemporaryDirectory(dir=env['W']) as temp:
        root=Path(temp)
        import join
        join.stage(root)
        for file in Path('vendor/base').rglob('*.lsrk'):
            shutil.copyfile(file,root/file.name)
        for i,(name,old,new) in enumerate(faults):
            row=retained.get((name+'.lsrk',old,new))
            signature=cache.signature(name)
            if (row and row['pin']==pin and row['sha256']==signature and row['exit']==1
                and row['failed']>0 and row.get('key')==cache.fingerprint(name,pin) and row.get('driver')==cache.driver()):
                history.append(row)
                continue
            source=Path(name+'.lsrk').read_text()
            assert source.count(old)==1,(name,old)
            body=mutate.body(name)
            assert body.count(old)==1,(name,old)
            (root/'probe.lsrk').write_text(body.replace(old,new))
            p=subprocess.run([env['LASER'],'test','probe.lsrk','--native-timeout-ms','3600000'],cwd=root,env=env,text=True,
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            log=Path(env['W'])/('targeted-%02d.log'%i)
            log.write_text(p.stdout)
            failures=re.findall(r'FAIL (test_\w+):',p.stdout)
            if p.returncode!=1 or not failures:
                raise RuntimeError((name,old,p.returncode,p.stdout[-600:]))
            print(name,old,'refused',flush=True)
            outcomes.append(dict(file=name+'.lsrk',was=old,became=new,exit=p.returncode,failed=len(failures),first=failures[0],sha256=signature,pin=pin,key=cache.fingerprint(name,pin),driver=cache.driver()))
    saved.write_text(json.dumps(sorted(outcomes+history,key=lambda r:(r['file'],r['was'],r['became'])),indent=2)+"\n")
    return dict(command='python3 -B oracle/targeted.py',refused=len(outcomes),observations=outcomes,historical=history)

if __name__=='__main__':
    (Path(os.environ['W'])/'targeted.json').write_text(json.dumps(run(),indent=2)+'\n')
