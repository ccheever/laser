"""Validate every input to a cached kmutate result before reusing it."""
import hashlib,json,csv,os,subprocess,shlex,tempfile
from pathlib import Path
from collections import Counter

def digest(name):
    return hashlib.sha256(Path(name).read_bytes()).hexdigest()

def bundle(paths):
    files={str(p):digest(p) for p in paths}
    return hashlib.sha256(json.dumps(files,sort_keys=True).encode()).hexdigest()

def inputs(work,files):
    from join import join
    from combined import assemble
    # Hash the same assembly the driver compiles, including imported side modules.
    common=dict(pin=os.environ['K_PIN'],seed=7,
        vectors=bundle(Path('oracle')/p for p in ['vectors.tsv','turn.tsv','paint.tsv','program.tsv']),
        scripts=bundle(map(Path,['check.sh','order','oracle/audit.py','oracle/mutate.py',
            'oracle/join.py','oracle/wasm.mjs','oracle/vectors.py','oracle/replay.lsrk'])),
        vendor=bundle(Path('vendor').rglob('*.lsrk')))
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        folder=Path(tmp)
        (folder/'unit.lsrk').write_text(join(folder))
        unit=bundle_local(folder)
        if 'paint' in files:
            peer=folder/'peers'
            peer.mkdir()
            assemble(peer)
            paint=bundle_local(peer)
    stamps={}
    for name in files:
        extra=Path('oracle/extra',name+'.mjs')
        stamp=dict(common,sha256=digest(name+'.lsrk'),assembly=paint if name=='paint' else unit)
        if name=='paint':
            stamp['join_scripts']=bundle(map(Path,['oracle/combined.py','../oracle/join.py','../oracle/owners.py']))
        if name=='expr': stamp['reader_probe']=digest('oracle/reader_probe.lsrk')
        stamp['extra']=digest(extra) if extra.exists() else None
        # Preserve the original sample size for the unchanged partial units.
        stamp['limit']=40 if name in ('number_rows','expr_script','dataset_format','scope','page','expr','plan_inputs','chunk','dataset_map') else 5
        stamps[name+'.lsrk']=stamp
    return stamps

def bundle_local(folder):
    files={p.name:digest(p) for p in folder.glob('*.lsrk')}
    return hashlib.sha256(json.dumps(files,sort_keys=True).encode()).hexdigest()

def matches(record,stamp):
    return all(k in record and record[k]==v for k,v in stamp.items())

def sweep(work,files,force=()):
    import fcntl
    # A standalone sweep and the full check may share a scratch directory.
    with (work/'sweep.lock').open('a') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        return sweep_locked(work,files,force)

def sweep_locked(work,files,force):
    pins=json.loads(Path('mutation-pins.json').read_text())
    prior=list(csv.reader(Path('mutation-results.tsv').open(),delimiter='\t'))
    manifest=work/'mutation-pins.json'
    cache=json.loads(manifest.read_text()) if manifest.is_file() else {}
    root=Path.cwd()
    node=subprocess.check_output(['node','-p','process.execPath'],text=True).strip()
    reports={}
    stamps=inputs(work,files)
    for name in files:
        src=name+'.lsrk'
        path=work/(name+'-faults.tsv')
        stamp=stamps[src]
        if name not in force:
            saved=cache.get(src,{})
            if matches(saved,stamp) and path.is_file() and digest(path)==saved.get('result_sha256'):
                print('Validated scratch result',src,flush=True)
                continue
            old=pins.get(src,{})
            if matches(old,stamp):
                rows=[r for r in prior[1:] if r[0]==src]
                with path.open('w') as out:
                    csv.writer(out,delimiter='\t',lineterminator='\n').writerows([prior[0],*rows])
                if len(rows)==old['faults'] and digest(path)==old.get('result_sha256'):
                    cache[src]=old
                    print('Validated recorded result',src,flush=True)
                    continue
        env=dict(os.environ,EXPR_NODE=node,EXPR_ROOT=str(root),EXPR_FILE=src)
        command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$EXPR_ROOT/oracle/mutate.py"'
        cmd=['kmutate',root/src,'--root',root,'--jobs','1','--seed',str(stamp['seed']),
             '--max',str(stamp['limit']),'--out',path,'--fast',command+' fast','--run',command]
        print(shlex.join(list(map(str,cmd))),flush=True)
        p=subprocess.run(cmd,capture_output=True,text=True,env=env)
        print((p.stdout+p.stderr)[-1300:],flush=True)
        if p.returncode not in (0,1) or 'unchanged copy passed' not in p.stdout+p.stderr:
            raise RuntimeError(p.stdout+p.stderr)
        rows=list(csv.DictReader(path.open(),delimiter='\t'))
        assert rows and all(r['result'] in ['SURVIVED','refused'] for r in rows)
        cache[src]=dict(stamp,faults=len(rows),result_sha256=digest(path))
        manifest.write_text(json.dumps(cache,sort_keys=True,indent=2)+'\n')
        reports[src]=dict(Counter(r['result'] for r in rows))
    manifest.write_text(json.dumps(cache,sort_keys=True,indent=2)+'\n')
    return reports

def summarize(work,files,stage,additional=()):
    # A long run can have separate kmutate invocations while integration
    # runs. Each input directory must have a successful sweep's manifest.
    folders=[work,*additional]
    runs={d:json.loads((d/'mutation-pins.json').read_text()) for d in folders}
    stamps=inputs(work,files)
    selected={}
    reviewed=set()
    for row in csv.reader(Path('mutation-survivors.tsv').read_text().splitlines(),delimiter='\t'):
        reviewed.add(tuple(row[:5]))
    all_rows=[]
    unreviewed=[]
    for name in files:
        src=name+'.lsrk'
        stamp=stamps[src]
        directory=next(d for d in reversed(folders) if (d/(name+'-faults.tsv')).is_file()
                       and matches(runs[d].get(src,{}),stamp)
                       and runs[d][src]['result_sha256']==digest(d/(name+'-faults.tsv')))
        selected[src]=runs[directory][src]
        with (directory/(name+'-faults.tsv')).open() as saved:
            rows=list(csv.reader(saved,delimiter='\t'))
        if not all_rows: all_rows.append(rows[0])
        assert len(rows)-1==selected[src]['faults'] and rows[0]==all_rows[0]
        counts=Counter()
        for row in rows[1:]:
            assert row[0]==name+'.lsrk'
            line=Path(row[0]).read_text().splitlines()[int(row[1])-1]
            assert line.strip()==row[-1].strip(),row
            assert row[5] in ('SURVIVED','refused')
            counts[row[5]]+=1
            if row[5]!='refused' and tuple(row[:5]) not in reviewed:
                unreviewed.append(row)
            all_rows.append(row)
        assert counts
        stage[name]=dict(counts)
    with Path('mutation-results.tsv').open('w') as out:
        csv.writer(out,delimiter='\t',lineterminator='\n').writerows(all_rows)
    Path('mutation-pins.json').write_text(json.dumps(selected,sort_keys=True,indent=2)+'\n')
    stage['pins']=json.loads(Path('mutation-pins.json').read_text())
    stage['unreviewed']=unreviewed
    return len(unreviewed)
