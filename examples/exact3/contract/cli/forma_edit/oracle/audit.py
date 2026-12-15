from stage import *
import csv, json, sys
def audit(names=()):
    # Work on independent files so each reported location points into the
    # implementation. Concatenate inside each mutation's private directory.
    loc=work/('audit-'+(Path(names[0]).stem if names else 'all'))
    loc.mkdir(exist_ok=True,parents=True)
    for p in [Path('sources.txt'),*Path('vendor/base').glob('*.lsrk'),*Path('.').glob('*.lsrk')]:
        shutil.copy(p,loc)
    import replay, vendor
    vendor.stage_syntax(loc)
    groups={
        'contract':'quote','packet':'ops request','ops':'ops','lines':'small',
        'history':'small history','rows':'small row','param_lines':'param',
        'split':'split','compare':'history','placements':'row','state':'state',
        'diff':'small','requests':'request','selection':'selection','comments':'comments','owned':'request','spelling':'ops',
    }
    command='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat $(cat sources.txt) cases.k > all_tests.lsrk && exec "$LASER" test all_tests.lsrk'
    env=dict(os.environ,TMPDIR=str(work))
    sdks=compatible_sdks()
    if sdks:env.setdefault('SDKROOT',str(sdks[0]))
    results=[]
    for name in names or Path('sources.txt').read_text().splitlines():
        tests=replay.selected(groups[Path(name).stem])
        assert tests
        (loc/'cases.k').write_text(tests+(here/'guards.lsrk').read_text())
        dest=work/(name+'.tsv')
        args=['kmutate',name,'--root','.','--jobs','1','--max','4','--seed','1','--timeout','180','--out',str(dest),'--run',command]
        dest.unlink(missing_ok=True)
        result=subprocess.run(args,cwd=loc,env=env,capture_output=True,text=True)
        if result.returncode not in (0,1) or not dest.exists():
            print(result.stdout[-900:],result.stderr[-900:])
            raise RuntimeError(name)
        rows=list(csv.DictReader(dest.open(),delimiter='\t'))
        assert rows
        results.extend(rows)
        print(name,len(rows),[r for r in rows if r['result']!='refused'],flush=True)
        (loc/'audit.json').write_text(json.dumps(results,indent=2)+'\n')
    return results

def report():
    entries=[]
    for name in Path('sources.txt').read_text().splitlines():
        src=Path(name).read_text().splitlines()
        with (work/(name+'.tsv')).open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==4
        for row in rows:
            assert row['file']==name and src[int(row['line'])-1].strip()==row['source']
            del row['seconds']
            entries.append(row)
    with (here/'mutations.tsv').open('w') as f:
        out=csv.DictWriter(f,fieldnames=entries[0].keys(),delimiter='\t',lineterminator='\n')
        out.writeheader()
        out.writerows(entries)
    return dict(command='./check.sh audit',seed=1,per_file=4,mutations=len(entries),
                refused=sum(r['result']=='refused' for r in entries))
if __name__=='__main__':
    if sys.argv[1:]==['--retry']:
        with (here/'mutations.tsv').open() as f:
            survivors=[r for r in csv.DictReader(f,delimiter='\t') if r['result']!='refused']
        assert survivors, 'no outstanding sampled survivors'
        files=sorted({r['file'] for r in survivors})
        path=here.parent/'evidence.json'
        evidence=json.loads(path.read_text())
        assert evidence['compiler_pin']==os.environ['K_PIN']
        before=evidence.get('mutation_followup',{}).get('current',evidence['sampled_mutations'])
        assert before['refused']+len(survivors)==before['mutations']
        rerun=audit(files)
        current=report()
        attempts=evidence.setdefault('mutation_followup',{}).setdefault('attempts',[])
        attempts.append(dict(command='./check.sh audit --retry',files=files,previous_survivors=survivors,
                             rerun=len(rerun),refused=sum(r['result']=='refused' for r in rerun)))
        evidence['mutation_followup']['current']=current
        path.write_text(json.dumps(evidence,indent=2)+'\n')
        print(current)
        raise SystemExit(current['refused']!=current['mutations'])
    rows=audit(sys.argv[1:])
    if len(sys.argv)==1:print(report())
    if any(row['result']!='refused' for row in rows):raise SystemExit(1)
