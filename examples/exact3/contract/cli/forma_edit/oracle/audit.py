from stage import *
import csv, json, sys, verify, hashlib
SAMPLE=40
SEED=6
manifest=here/'mutation-inputs.json'
import replay, functools
groups={
        'contract':'quote','packet':'ops request','ops':'ops','lines':'small',
        'history':'small history','plan':'plan selection','rows':'small row state','param_edit':'param small',
        'split':'split','compare':'history','placements':'row','state':'state',
        'diff':'small','requests':'request','selection':'selection','comments':'comments','owned':'request','spelling':'ops',
    }

def sha(data):
    return hashlib.sha256(data).hexdigest()

def digests(files):
    return {str(p):sha(p.read_bytes()) for p in sorted(files) if p.is_file()}

@functools.cache
def common():
    files=[Path('sources.txt'),Path('check.sh'),*Path("vendor").rglob("*")]
    files.extend(Path(k) for k in Path('sources.txt').read_text().splitlines())
    files.extend(Path('..')/k for k in (here/'shared.txt').read_text().splitlines())
    files.extend(Path('oracle')/k for k in "shared.txt audit.py verify.py fast.py vendor.py stage.py replay.py collect.py small.py wasm.js history_budget.py guards.lsrk".split())
    return dict(compiler=os.environ['K_PIN'],seed=SEED,sample=SAMPLE,sha256=digests(files))

def prepared(name):
    key=Path(name).stem
    parts=groups.get(key,'')
    tests=replay.selected(parts)
    files=[]
    for part in parts.split():
        label={'ops':'operations','row':'rows','param':'params','request':'requests'}.get(part,part)
        files.append(Path('oracle')/dict(quote='vectors.tsv',small='small.tsv',plan='plan_guards.lsrk').get(part,label+'.jsonl'))
    extra=Path('oracle')/(key+'_tests.lsrk')
    if extra.exists():
        files.append(extra)
        tests+=extra.read_text()
    if key=='compare':
        files.append(Path('oracle/history_budget.lsrk'))
        tests+=files[-1].read_text()
    assert tests
    full=tests+(here/'guards.lsrk').read_text()
    return tests+verify.wasm_driver(tests)[1],full+verify.wasm_driver(full)[1],digests(files)

def inputs(name):
    fast,full,files=prepared(name)
    return dict(files=files,fast=sha(fast.encode()),full=sha(full.encode()))

def fingerprint(name):
    return sha(json.dumps([common(),inputs(name)],sort_keys=True).encode())

def cached():
    if not manifest.exists():return {},[]
    meta=json.loads(manifest.read_text())
    if meta.get('common')!=common():return {},[]
    with (here/'mutations.tsv').open() as f:
        return meta['files'],list(csv.DictReader(f,delimiter='\t'))

def audit(names=()):
    # Work on independent files so each reported location points into the
    # implementation. Concatenate inside each mutation's private directory.
    loc=work/('audit-'+(Path(names[0]).stem if names else 'all'))
    loc.mkdir(exist_ok=True,parents=True)
    for p in [Path('sources.txt'),*Path('vendor/base').glob('*.lsrk'),*Path('.').glob('*.lsrk')]:
        shutil.copy(p,loc)
    import replay, vendor
    vendor.stage_syntax(loc)
    shutil.copy(here/'wasm.js',loc)
    shutil.copy(here/'history_budget.py',loc)
    shutil.copy(here/'fast.py',loc)
    command=('python3 -B fast.py cases.k && '
             '"$LASER" build trial.lsrk --target=wasm32 --lean --wasm-export laser_cli_fe_wasm '
             '-o tests.wasm && node wasm.js')
    env=dict(os.environ,TMPDIR=str(work))
    sdks=compatible_sdks()
    if sdks:env.setdefault('SDKROOT',str(sdks[0]))
    results=[]
    hashes,previous=cached()
    if not names:
        names=[n for n in Path('sources.txt').read_text().splitlines() if hashes.get(n)!=fingerprint(n)
               and not ((work/(n+'.sha256')).exists() and (work/(n+'.sha256')).read_text()==fingerprint(n) and (work/(n+'.tsv')).exists())]
    for name in names:
        cases,full,_=prepared(name)
        stamp=fingerprint(name)
        (loc/'cases.k').write_text(cases)
        (loc/'full.k').write_text(full)
        run=command.replace('cases.k','full.k full')
        dest=work/(name+'.tsv')
        args=['kmutate',name,'--root','.','--jobs','2','--fast',command,'--max',str(SAMPLE),'--seed',str(SEED),'--timeout','180','--out',str(dest),'--run',run]
        dest.unlink(missing_ok=True)
        result=subprocess.run(args,cwd=loc,env=env,capture_output=True,text=True)
        if result.returncode not in (0,1) or not dest.exists():
            print(result.stdout[-900:],result.stderr[-900:])
            raise RuntimeError(name)
        rows=list(csv.DictReader(dest.open(),delimiter='\t'))
        assert rows
        (work/(name+'.sha256')).write_text(stamp)
        results.extend(rows)
        print(name,len(rows),[r for r in rows if r['result']!='refused'],flush=True)
        (loc/'audit.json').write_text(json.dumps(results,indent=2)+'\n')
    return results

def unexpected(rows):
    with Path('mutation-survivors.tsv').open() as f:
        exceptions=list(csv.DictReader(f,delimiter='\t'))
    fields=('file','line','was','became')
    def equivalent(row):
        return row['result']=='SURVIVED' and any(e['reason'] and all(e[k]==row[k] for k in fields) for e in exceptions)
    return [r for r in rows if r['result']!='refused' and not equivalent(r)]

def report():
    entries=[]
    hashes,previous=cached()
    current={}
    prior=json.loads(manifest.read_text()) if manifest.exists() else {}
    pins=prior.get('pins',{n:prior.get('compiler') for n in hashes})
    for name in Path('sources.txt').read_text().splitlines():
        src=Path(name).read_text().splitlines()
        current[name]=fingerprint(name)
        stamped=work/(name+'.sha256')
        if stamped.exists() and stamped.read_text()==current[name]:
            pins[name]=os.environ['K_PIN']
            with (work/(name+'.tsv')).open() as f:
                rows=list(csv.DictReader(f,delimiter='\t'))
        else:
            assert hashes.get(name)==current[name],name
            rows=[r for r in previous if r['file']==name]
        assert 0<len(rows)<=SAMPLE
        for row in rows:
            assert row['file']==name and src[int(row['line'])-1].strip()==row['source']
            row.pop('seconds',None)
            entries.append(row)
    with (here/'mutations.tsv').open('w') as f:
        out=csv.DictWriter(f,fieldnames=entries[0].keys(),delimiter='\t',lineterminator='\n')
        out.writeheader()
        out.writerows(entries)
    pins={name:pins[name] for name in current}
    manifest.write_text(json.dumps(dict(compiler=os.environ['K_PIN'],seed=SEED,sample=SAMPLE,files=current,pins=pins,common=common(),inputs={n:inputs(n) for n in current}),indent=2)+'\n')
    return dict(command='./check.sh audit',seed=SEED,per_file=SAMPLE,mutations=len(entries),
                refused=sum(r['result']=='refused' for r in entries),
                equivalent=len([r for r in entries if r['result']!='refused'])-len(unexpected(entries)),
                unexplained=unexpected(entries))
if __name__=='__main__':
    if sys.argv[1:]==['--retry']:
        with (here/'mutations.tsv').open() as f:
            survivors=unexpected(csv.DictReader(f,delimiter='\t'))
        assert survivors, 'no outstanding sampled survivors'
        files=sorted({r['file'] for r in survivors})
        path=here.parent/'evidence.json'
        evidence=json.loads(path.read_text())
        assert evidence['compiler_pin']==os.environ['K_PIN']
        before=evidence.get('mutation_followup',{}).get('current',evidence['sampled_mutations'])
        assert before['refused']+before.get('equivalent',0)+len(survivors)==before['mutations']
        rerun=audit(files)
        current=report()
        attempts=evidence.setdefault('mutation_followup',{}).setdefault('attempts',[])
        attempts.append(dict(command='./check.sh audit --retry',files=files,previous_survivors=survivors,
                             rerun=len(rerun),refused=sum(r['result']=='refused' for r in rerun)))
        evidence['mutation_followup']['current']=current
        evidence['sampled_mutations']=current
        if not current['unexplained']:
            evidence['failed_steps']=[s for s in evidence['failed_steps'] if s not in ('sampled mutations','audit exit 1')]
        path.write_text(json.dumps(evidence,indent=2)+'\n')
        print(current)
        raise SystemExit(bool(current['unexplained']))
    rows=audit(sys.argv[1:])
    if len(sys.argv)==1:print(report())
    if unexpected(rows):raise SystemExit(1)
