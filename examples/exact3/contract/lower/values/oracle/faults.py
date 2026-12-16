"""Seed faults against a private copy, replaying only affected vector families."""
import os, subprocess, csv, json, hashlib
from pathlib import Path

families = {
    'values':'target', 'arms':'arms', 'overflow':'overflow', 'metrics':'metric grouped',
    'prop_syntax':'prop','contain':'position abs','style_syntax':'style grid',
    'containment':'height','edits':'edit role','box_transform':'box','flex':'flex',
    'literals':'glass number','format':'height role','admission':'admit material',
    'describe':'describe','fields':'field scheme pair','style_checks':'guard',
}

def inputs(src,code,raw,groups,replay,focus):
    # Only reuse a measurement for exactly the source, selected Rust
    # observations and transitive K test program that were exercised.
    baseline=json.loads((src/'oracle/mutation-baseline.json').read_text())
    fingerprints={}
    for key,keys in families.items():
        subset={name:groups[name] for name in keys.split()}
        suite=focus(code+replay(subset))
        rows=''.join(row for row in raw.splitlines(True) if row.partition('\t')[0] in subset)
        data=(src/(key+'.lsrk')).read_bytes()+b'\0'+rows.encode()+b'\0'+suite.encode()
        fingerprints[key]=hashlib.sha256(data).hexdigest()
    return baseline,fingerprints

def reuse(baseline,digests,key,sweep):
    old=baseline['modules'].get(key)
    if old and old['input_sha256']==digests[key]:
        print('Retained',sweep,key,baseline['pin'],flush=True)
        return dict(old[sweep],pin=baseline['pin'],input_sha256=digests[key],retained=True)

def mutations(src,work,baseline,digests):
    env=dict(os.environ,CL_VALUES_DRIVER=str(src/'oracle'))
    all_rows=[]
    expected={tuple(line.split('\t')[:4]) for line in (src/'mutation-survivors.tsv').read_text().splitlines()[1:]}
    results={}
    assert {s+'.lsrk' for s in families}==set((src/'sources.txt').read_text().splitlines())
    cmds=[]
    for key,tests in families.items():
        output=work/(key+'.tsv')
        output.unlink(missing_ok=True)
        previous=reuse(baseline,digests,key,'seed41')
        if previous:
            results[key]=previous
            continue
        invalid=work/(key+'.invalid')
        invalid.unlink(missing_ok=True)
        env['CL_VALUES_INVALID']=str(invalid)
        run='if [ -n "${CL_VALUES_ENV:-}" ]; then . "$CL_VALUES_ENV"; fi; python3 -B oracle/mutate.py '+tests
        cmd=['kmutate',key+'.lsrk','--root','.', '--max','3','--jobs','1','--seed','41','--out',str(output),'--run',run]
        cmds.append(' '.join(cmd).replace(str(work),'$WORK'))
        print(cmds[-1],flush=True)
        p=subprocess.run(cmd,cwd=src,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/('kmutate_'+key+'.log')).write_text(p.stdout)
        print(p.stdout[-650:],flush=True)
        if invalid.exists(): raise RuntimeError(invalid.read_text())
        if not output.exists(): raise RuntimeError(p.stdout)
        with output.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==3,key
        for row in rows:
            identity=tuple(row[k] for k in ('file','line','was','became'))
            if row['result']=='SURVIVED':
                assert identity in expected,identity
            else: assert row['result']=='refused',row
        results[key]=dict(seeded=len(rows),refused=sum(r['result']=='refused' for r in rows),
            pin=env['K_PIN'],input_sha256=digests[key],retained=False)
        all_rows.extend(output.read_text().splitlines()[1:])
    (work/'faults.tsv').write_text('\n'.join(all_rows)+'\n')
    return dict(commands=cmds,seeded=len(all_rows),
                refused=sum(r['refused'] for r in results.values() if not r['retained']),
                retained=sum(r['seeded'] for r in results.values() if r['retained']),
                modules=results)
