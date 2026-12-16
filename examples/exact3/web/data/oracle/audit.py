import os,sys,csv,subprocess,shlex,json
from pathlib import Path
from outcome import attach

work=Path(os.environ['TMPDIR'])/'audit'
work.mkdir(exist_ok=True)
env=dict(os.environ,WEB_SHARED=str(Path('..').resolve()),TMPDIR=str(work))
standalone='--standalone' in sys.argv
if standalone: sys.argv.remove('--standalone')
report=json.loads((work/'audit.json').read_text()) if sys.argv[1:] and (work/'audit.json').exists() else {}
for name in sorted(Path('.').glob('*.lsrk')):
    if sys.argv[1:] and str(name) not in sys.argv[1:]: continue
    path=work/(name.stem+'.tsv')
    path.unlink(missing_ok=True)
    raw=path.with_suffix('.raw.tsv')
    raw.unlink(missing_ok=True)
    events=path.with_suffix('.jsonl')
    events.write_text('')
    env.update(WEB_AUDIT_LOG=str(events),WEB_ORIGINAL=str(name.resolve()))
    limit=40 if str(name)=='count.lsrk' else 8
    command=['kmutate',str(name),'--root','.','--seed','1','--jobs','1','--max',str(limit),'--timeout','600','--run',
             'python3 -B oracle/mutate.py '+str(name),'--out',str(raw)]
    with path.with_suffix('.log').open('w') as stream:
        p=subprocess.run(command,env=env,stdout=stream,stderr=subprocess.STDOUT)
    if not raw.exists():
        print(path.with_suffix('.log').read_text()[-600:],flush=True)
        report[str(name)]={'failed':p.returncode,'control_error':True}
    else:
        with raw.open() as stream:
            reader=csv.DictReader(stream,delimiter='\t')
            rows=list(reader)
        try:
            control=attach(rows,[json.loads(line) for line in events.read_text().splitlines()])
        except ValueError as exc:
            print(name,exc,flush=True)
            control=0
            for row in rows:
                if row['result']!='build_error': row['result']='unverified'
        with path.open('w') as stream:
            writer=csv.DictWriter(stream,fieldnames=reader.fieldnames+['passed','failed_tests'],delimiter='\t')
            writer.writeheader()
            writer.writerows(rows)
        report[str(name)]=dict(control_passed=control,limit=limit,command=shlex.join(command[:-1]+['$TMPDIR/audit/'+raw.name]),
            compiler_pin=env['K_PIN'],exit=p.returncode,attempts=len(rows),rows=rows)
        print(name,len(rows),[row.get('result') for row in rows],flush=True)
    (work/'audit.json').write_text(json.dumps(report,indent=2)+'\n')

if standalone:
    import results
    verify={'rung2':{},'failures':[]}
    results.audit(work.parent,verify,sys.argv[1:])
    print(verify['rung2']['mutation_counts'],verify['failures'])
    sys.exit(1 if verify['failures'] else 0)
