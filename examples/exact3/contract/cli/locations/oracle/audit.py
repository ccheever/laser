"""Verify historical samples separately from the current cost sweep."""
import csv
import hashlib
import json
import os
from pathlib import Path
import random
import runpy
import shutil
import subprocess
import sys
import tempfile
import cost_build
import cost_bounds

env=os.environ
unit=Path('map/component_costs.lsrk')
manifest=Path('oracle/cost-mutations.json')
report=Path('oracle/cost-mutations.tsv')
target=Path(env['CARGO_TARGET_DIR']).resolve()/'locations'
target.mkdir(exist_ok=True,parents=True)
rust=Path(env['RUST_TREE']).resolve()
tool=Path(shutil.which('kmutate'))
flags=['--root','.','--seed','1','--max','40','--jobs','2']
prefix='if [ -n "${LOC_SHELL_ENV:-}" ]; then . "$LOC_SHELL_ENV"; fi; exec python3 oracle/cost_probe.py'
flags+=['--fast',prefix+' fast','--run',prefix+' full']

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def load(path):
    return Path(path).read_text()

def rows(path):
    return list(csv.DictReader(load(path).splitlines(),delimiter='\t'))

def key(r):
    return [r[k] for k in ['file','line','was','became']]

def inputs():
    files=[unit,Path('oracle/adapter/component_costs.rs'),Path('oracle/adapter/capacity.rs'),
           *[Path('oracle')/name for name in ('cost_probe.py','costs.lsrk','cost_bounds.py','cost_guards.lsrk','cost_driver.rs','cost_cases.rs','cost_build.py','audit.sh','audit.py')],
           *sorted(Path('vendor').rglob('*.lsrk'))]
    hashes={str(path):digest(path) for path in files}
    for label,path in [('compiler',env['LASER']),('kmutate',tool),('lock',rust/'Cargo.lock')]:
        hashes[label]=digest(path)
    for name in ['map','component_costs']:
        hashes['stock/'+name]=digest(rust/'contract/cli/src'/(name+'.rs'))
    return dict(sha256=hashes,flags=flags,compiler_pin=env['K_PIN'],exact3_pin=env['EXACT3_PIN'],
                rustc=subprocess.check_output(['rustc','--version'],text=True).strip())

def historical():
    data=json.loads(load('oracle/historical.json'))
    assert data['report']==digest('oracle/mutations.tsv')
    samples=rows('oracle/mutations.tsv')
    batches=[]
    for rev,v in data['batches'].items():
        kept=[f for f in v['selected'] if f!=str(unit)]
        for f in kept:
            assert digest(f)==v['inputs_at_commit'][f],f+' requires a new file sweep'
        selected=[r for r in samples if r['file'] in kept]
        batches.append(dict(revision=rev,pin=v['pin'],files=len(kept),samples=len(selected),
                            refused=sum(r['result']=='refused' for r in selected)))
    return batches

def build_deps(root):
    out=subprocess.check_output(['cargo','build','--offline','--locked','--release','-p','contract','--lib','--message-format=json'],cwd=rust,text=True)
    arts=[json.loads(x) for x in out.splitlines() if x.startswith('{')]
    files=[Path(f) for a in arts for f in a.get('filenames',[]) if f.endswith(('.rlib','.dylib','.so'))]
    libs={a['target']['name']:Path(f) for a in arts for f in a.get('filenames',[]) if f.endswith('.rlib')}
    args=['--edition=2024','-O','-C','panic=abort',*cost_build.deps(libs)]
    for d in sorted({f.parent for f in files}):
        args+=['-L','dependency='+str(d)]
    path=root/'cost-deps.args'
    path.write_text('\n'.join(args)+'\n')
    env.update(LOC_COST_ARGS=str(path),LOC_LOGS=str(root),TMPDIR=str(target))

def sweep(root):
    build_deps(root)
    p=subprocess.run([tool,unit,*flags,'--out',root/'sweep.tsv'])
    if p.returncode not in (0,1):p.check_returncode()
    assert (root/'sweep.tsv').exists()

def collect(root):
    raw=rows(root/'sweep.tsv')
    assert len(raw)==40
    def result(label):
        return json.loads(load(root/(label+'.json')))
    baseline=result('base-full')
    assert baseline['sha256']==digest(unit) and baseline['exit']==0
    assert result('base-fast-fast')['exit']==0
    # kmutate sorts its output by line, preserving pick order within a line.
    source=load(unit)
    assert cost_bounds.run(root,source)==[]
    choices=[f for f in runpy.run_path(str(tool))['faults'](source) if f[0]==1]
    random.Random(1).shuffle(choices)
    for row,(i,(_,a,b,value)) in zip(raw,sorted(enumerate(choices[:40]),key=lambda item:source.count('\n',0,item[1][1]))):
        assert int(row['line'])==1+source.count('\n',0,a)
        assert row['was']==source[a:b].strip() and row['became']==(value.strip() or '(removed)')
        sha=hashlib.sha256((source[:a]+value+source[b:]).encode()).hexdigest()
        diagnostic=root/f'm{i}-fast.error'
        if diagnostic.exists():
            # kmutate also mutates the '<' in a counted '..<' loop.
            # Count this as a syntax rejection only, never a test kill.
            error=json.loads(load(diagnostic))
            entry,=error['entries']
            assert entry['status']=='rejected' and "expected exclusive upper bound '..<'" in entry['error'],entry
            rec=dict(sha256=sha,exit=1,failed=[],stage='syntax',error=entry['error'].split('cases.lsrk:')[-1].strip())
        else:
            rec=result(f'm{i}-fast')
        assert rec['sha256']==sha
        if not rec['exit']:
            rec=result(f'm{i}-full')
            assert rec['sha256']==sha
        assert row['result']==('refused' if rec['exit'] else 'SURVIVED')
        row['sample']=row['result']
        if row['result']=='SURVIVED' and key(row) not in [key(r) for r in rows('mutation-survivors.tsv')]:
            rec['failed']=cost_bounds.run(root,source[:a]+value+source[b:])
            if rec['failed']:
                rec['stage']='bounds'
                row['result']='refused'
        details=','.join(rec['failed']) or rec.get('error','')
        if rec['stage']=='generated' and details:
            details=next((line for line in details.splitlines() if 'case ' in line),'generated assertion')
        row.update(sha256=sha,stage=rec['stage'],details=details)
    with report.open('w') as out:
        writer=csv.DictWriter(out,fieldnames=list(raw[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(raw)
    controls={}
    for i in range(1,9):
        label='m'+str(i)
        p=subprocess.run(['python3','oracle/cost_probe.py',label],env=dict(env,LOC_LOGS=str(root)))
        rec=result(label)
        assert p.returncode==1 and rec['stage']=='replay' and rec['failed'],rec
        controls[label]=rec
    assert 'test_cli_loc_same_offset' in controls['m3']['failed']
    data=dict(inputs=inputs(),baseline=baseline,directed=controls,report=digest(report))
    manifest.write_text(json.dumps(data,indent=2)+'\n')
    return data

def check():
    retained=historical()
    data=json.loads(load(manifest)) if manifest.exists() else {}
    if data.get('inputs')!=inputs() or sys.argv[1:]:
        root=Path(tempfile.mkdtemp(dir=target,prefix='cost-audit-'))
        print('Cost mutation logs',root,flush=True)
        sweep(root)
        data=collect(root)
    assert digest(report)==data['report']
    batch=rows(report)
    allowed=[key(r) for r in rows('mutation-survivors.tsv') if r['reason'].strip()]
    survivors=[key(r) for r in batch if r['result']=='SURVIVED']
    assert all(k in allowed for k in survivors),survivors
    assert all(r['result'] in ['refused','SURVIVED'] for r in batch)
    assert len(batch)==40 and len(data['directed'])==8
    path=Path(env.get('LOC_EVIDENCE','evidence.json'))
    evidence=json.loads(load(path))
    assert evidence['compiler_pin']==env['K_PIN']
    evidence['audit']=dict(command='./check.sh audit',file=str(unit),compiler_pin=env['K_PIN'],
        sampled=len(batch),refused=len(batch)-len(survivors),survived=survivors,
        manifest=str(manifest),manifest_sha256=digest(manifest),results=str(report),
        syntax_rejections=sum(r['stage']=='syntax' for r in batch),
        original_survivors=sum(r['sample']=='SURVIVED' for r in batch),
        directed_refused=len(data['directed']),historical=retained,archive='oracle/historical.json')
    print(evidence['audit'])
    path.write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__':
    check()
