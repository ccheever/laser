import hashlib,json,csv,os,subprocess,shlex
from pathlib import Path
from collections import Counter

def digest(name):
    return hashlib.sha256(Path(name).read_bytes()).hexdigest()

def sweep(work,files,force=()):
    pins=json.loads(Path('mutation-pins.json').read_text())
    prior=list(csv.reader(Path('mutation-results.tsv').open(),delimiter='\t'))
    root=Path.cwd()
    node=subprocess.check_output(['node','-p','process.execPath'],text=True).strip()
    reports={}
    for name in files:
        src=Path(name+'.lsrk')
        path=work/(name+'-faults.tsv')
        old=pins.get(src.name,{})
        if name not in force and old.get('sha256')==digest(src):
            rows=[r for r in prior[1:] if r[0]==src.name]
            assert len(rows)==old['faults']
            with path.open('w') as out:
                csv.writer(out,delimiter='\t',lineterminator='\n').writerows([prior[0],*rows])
            print('Retaining',src,old,flush=True)
            continue
        limit=100000 if name in ('number_rows','expr_script','dataset_format') else 42
        env=dict(os.environ,EXPR_NODE=node,EXPR_ROOT=str(Path.cwd()),EXPR_FILE=src.name)
        command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$EXPR_ROOT/oracle/mutate.py"'
        cmd=['kmutate',root/src.name,'--root',root,'--jobs','1','--seed','7','--max',str(limit),'--out',path,'--run',command]
        print(shlex.join(list(map(str,cmd))),flush=True)
        p=subprocess.run(cmd,capture_output=True,text=True,env=env)
        print((p.stdout+p.stderr)[-900:],flush=True)
        if p.returncode not in (0,1) or 'unchanged copy passed' not in p.stdout+p.stderr:
            raise RuntimeError(p.stdout+p.stderr)
        rows=list(csv.DictReader(path.open(),delimiter='\t'))
        assert rows and all(r['result'] in ['SURVIVED','refused'] for r in rows)
        pins[src.name]=dict(pin=os.environ['K_PIN'],sha256=digest(src),faults=len(rows),seed=7)
        reports[src.name]=dict(Counter(r['result'] for r in rows))
    (work/'mutation-pins.json').write_text(json.dumps(pins,sort_keys=True,indent=2)+'\n')
    return reports

def summarize(work,files,stage,additional=()):
    # A long run can have separate kmutate invocations while integration
    # runs. Each input directory must have a successful sweep's manifest.
    folders=[work,*additional]
    runs={d:json.loads((d/'mutation-pins.json').read_text()) for d in folders}
    selected={}
    reviewed=set()
    for row in csv.reader(Path('mutation-survivors.tsv').read_text().splitlines(),delimiter='\t'):
        reviewed.add(tuple(row[:5]))
    all_rows=[]
    unreviewed=[]
    for name in files:
        src=name+'.lsrk'
        stamp=digest(src)
        directory=next(d for d in reversed(folders) if (d/(name+'-faults.tsv')).is_file()
                       and runs[d].get(src,{}).get('sha256')==stamp)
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
