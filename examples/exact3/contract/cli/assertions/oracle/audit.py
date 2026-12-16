"""One isolated kmutate work directory per implementation."""
import csv
from pathlib import Path
import shutil
import hashlib, json, re, subprocess, sys

def fingerprint(stage,module,compiler_pin):
    subprocess.run([sys.executable,'audit_run.py',module,'--render'],cwd=stage,check=True)
    # Vendored fragments are joined into tests and hashed in full below.
    # Their standalone imports are relative to the original provider tree.
    pending=['tests.lsrk']
    if '/' not in module:
        pending.append(module)
    bodies={}
    while pending:
        f=pending.pop()
        if f in bodies: continue
        bodies[f]=(stage/f).read_bytes()
        pending.extend(x.decode() for x in re.findall(rb'^from "([^"]+)" import',bodies[f],re.M))
    if module=='payloads.lsrk':
        bodies['payload.js']=(stage/'payload.js').read_bytes()
        bodies['wasm.js']=(stage/'wasm.js').read_bytes().split(b'const table=')[0]
    # Hash the complete vendored inputs, the actual joined cases (including
    # their selected vector fields), imported siblings and the replay tools.
    for name in ('audit_run.py','join.py','replay.py','fast.js','pass_cases.py'):
        bodies[name]=(stage/name).read_bytes()
    for path in (stage/'vendor').rglob('*.lsrk'):
        bodies[path.relative_to(stage).as_posix()]=path.read_bytes()
    bodies['compiler']=compiler_pin.encode()
    h=hashlib.sha256()
    for f,body in sorted(bodies.items()):
        h.update(f.encode()+b'\0'+hashlib.sha256(body).digest())
    return h.hexdigest()


def audit(root,work,run,report,modules,selected=None):
    known=set()
    with (root/'mutation-survivors.tsv').open() as f:
        for row in list(csv.reader(f,delimiter='\t'))[1:]:
            if row[4]:
                known.add(tuple(row[:4]))
    subjects=[m for m in modules if '/' not in m]
    if selected:
        assert set(selected)<=set(subjects)
        subjects=list(selected)
        known={item for item in known if item[0] in subjects}
    saved=json.loads((root/'oracle/retained.json').read_text())
    def one(name):
        stage=work/'mutation'/Path(name).stem
        stage.mkdir(exist_ok=True,parents=True)
        for p in (root/'vendor/base').glob('*.lsrk'):
            shutil.copyfile(p,stage/p.name)
            (stage/'vendor/base').mkdir(exist_ok=True,parents=True)
            shutil.copyfile(p,stage/'vendor/base'/p.name)
        shutil.copyfile(root.parent/'shared/oracle/wasm.js',stage/'fast.js')
        for p in (root/'oracle').glob('*_test.lsrk'):
            shutil.copyfile(p,stage/p.name)
        from join import stage_shared
        stage_shared(root,stage)
        shutil.copyfile(root/'payload_rows.lsrk',stage/'payload_rows.lsrk')
        for f in ('wasm.js','payload.js','pass_cases.py','audit_run.py','replay.py','join.py','vectors.tsv'):
            shutil.copyfile(root/'oracle'/f,stage/f)
        for m in modules:
            (stage/m).parent.mkdir(exist_ok=True,parents=True)
            shutil.copyfile(root/m,stage/m)
        (stage/'subject').write_text(name)
        digest=fingerprint(stage,name,report['compiler_pin'])
        previous=saved.get(name)
        if not selected and previous and previous['compiler_pin']==report['compiler_pin'] and previous['sha256']==digest:
            entry=previous.copy()
            survivors=entry.pop('survivors')
            report['rungs']['2'].append(entry)
            print('retained',name,entry['compiler_pin'][:8],flush=True)
            return {tuple(x) for x in survivors}
        cmd=('if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
             +'exec python3 audit_run.py')
        path=work/(name+'.tsv')
        path.unlink(missing_ok=True)
        step='audit_'+name
        run(2,step,['kmutate',name,'--root','.','--max','40','--seed','1',
            '--out',path,'--jobs','2','--fast',cmd+' --fast','--run',cmd],cwd=stage)
        entry=next(x for x in report['rungs']['2'] if x['name']==step)
        rows=list(csv.DictReader(path.open(),delimiter='\t')) if path.exists() else []
        entry.update(compiler_pin=report['compiler_pin'],sha256=digest)
        entry['seeded']=len(rows)
        entry['refused_count']=sum(r['result']=='refused' for r in rows)
        survivors=[r for r in rows if r['result']=='SURVIVED']
        entry['survived']=len(survivors)
        if len(rows)!=40 or len(rows)!=entry['refused_count']+len(survivors):
            report['failed_steps'].append('incomplete '+name)
        if survivors and entry['exit']==1:
            report['failed_steps'].remove(step)
        print(name,entry['refused_count'],'refused,',len(survivors),'survived',flush=True)
        return {(r['file'],r['line'],r['was'],r['became']) for r in survivors}
    seen=set()
    for subject in subjects:
        seen.update(one(subject))
    for item in sorted(known^seen):
        report['failed_steps'].append('unmatched mutation '+str(item))
