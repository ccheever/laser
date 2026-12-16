"""Reuse verified unchanged samples. Run K first, then Rust for survivors."""
import os,sys,csv,subprocess,shlex,json
from pathlib import Path
from outcome import attach
from fingerprint import inputs,recorded_inputs

work=Path(os.environ['TMPDIR'])/'audit'
work.mkdir(exist_ok=True)
os.environ.update(WEB_SHARED=str(Path('..').resolve()),TMPDIR=str(work))
standalone='--standalone' in sys.argv
if standalone: sys.argv.remove('--standalone')
cache=work/'audit.json'
prior=json.loads(Path('evidence.json').read_text())['rung2']['mutations']
if cache.is_file(): prior.update(json.loads(cache.read_text()))
report={}

def sweep(name,key):
    raw=work/(name.stem+'.raw.tsv')
    raw.unlink(missing_ok=True)
    events=work/(name.stem+'.jsonl')
    generated=events.with_suffix('.generated')
    events.write_text('')
    generated.write_text('')
    env=dict(os.environ,WEB_AUDIT_LOG=str(events),WEB_ORIGINAL=str(name.resolve()))
    limit=40 if name.stem in ['count','protocol','runtime'] else 8
    command=['kmutate',str(name),'--root','.','--seed','1','--jobs','1','--max',str(limit),
             '--timeout','3600','--fast','python3 -B oracle/fast.py '+str(name),
             '--run','python3 -B oracle/million.py '+str(name),'--out',str(raw)]
    with events.with_suffix('.log').open('w') as stream:
        p=subprocess.run(command,env=env,stdout=stream,stderr=subprocess.STDOUT)
    if not raw.exists():
        print(events.with_suffix('.log').read_text()[-600:],flush=True)
        raise RuntimeError('mutation control failed for '+str(name))
    with raw.open() as stream:
        reader=csv.DictReader(stream,delimiter='\t')
        rows=list(reader)
    fast=[json.loads(line) for line in events.read_text().splitlines()]
    slow=[json.loads(line) for line in generated.read_text().splitlines()]
    assert slow and not slow[0]['changes'] and slow[0]['result']=='SURVIVED'
    # kmutate's status reflects both stages. Attach each slow outcome
    # to its own valid fast replay before comparing the tool's verdict.
    for event in fast:
        if event['result']!='SURVIVED': continue
        changes=event['changes']
        if changes: changes=[[changes[0][0],event['actual']]]
        extra=next((x for x in slow if x['changes']==changes),None)
        if extra is None:
            event['result']='build_error'
            continue
        slow.remove(extra)
        event['result']=extra['result']
        if extra['result']=='refused': event['failed_tests']=extra['failed_tests']
        event['generated']=True
    assert not slow
    control=attach(rows,fast)
    for row in rows:
        matches=[e for e in fast if e['changes'] and e['changes'][0][0]==int(row['line'])
                 and e['changes'][0][1] in [row['source'][:i]+row['became']+row['source'][i+len(row['was']):]
                     for i in range(len(row['source'])) if row['source'].startswith(row['was'],i)]]
        if matches:
            event=matches[0]
            if event.get('generated'): row['generated']=True
            if event['actual']!=event['changes'][0][1]: row['actual']=event['actual']
    with events.with_suffix('.tsv').open('w') as stream:
        writer=csv.DictWriter(stream,fieldnames=reader.fieldnames+['passed','failed_tests','actual','generated'],delimiter='\t')
        writer.writeheader()
        writer.writerows(rows)
    return dict(control_passed=control,limit=limit,command=shlex.join(command[:-1]+['$TMPDIR/audit/'+raw.name]),
        compiler_pin=env['K_PIN'],exit=p.returncode,attempts=len(rows),rows=rows,inputs=key,
        generated_runs=sum(bool(event.get('generated')) for event in fast))

files=sorted(Path('.').glob('*.lsrk'))
assert set(sys.argv[1:])<={str(name) for name in files}
for name in files:
    old=prior.get(str(name),{})
    if sys.argv[1:] and str(name) not in sys.argv[1:]:
        if old: report[str(name)]=old
        continue
    key=recorded_inputs(name,old)
    if (old.get('inputs')==key and old.get('compiler_pin')==os.environ['K_PIN']
        and old.get('control_passed') and old.get('attempts')==old.get('limit')
        and all(row['result'] in ['refused','SURVIVED','invalid_range'] for row in old['rows'])):
        print(name,'unchanged',flush=True)
        info=old
    else:
        print(name,'sweep',flush=True)
        info=sweep(name,inputs(name))
        # The slow command also verifies the unmodified control. When
        # every edit fails fast, preserve its full key separately.
        effective=recorded_inputs(name,info)
        if 'generated' not in effective:
            info['control_inputs']=info['inputs']
            info['inputs']=effective
        print(name,[row['result'] for row in info['rows']],flush=True)
    report[str(name)]=info
    cache.write_text(json.dumps({**prior,**report},indent=2)+'\n')
cache.write_text(json.dumps(report,indent=2)+'\n')
if standalone:
    import results
    verify={'rung2':{},'failures':[]}
    results.audit(work.parent,verify,sys.argv[1:])
    print(verify['rung2']['mutation_counts'],verify['failures'])
    sys.exit(1 if verify['failures'] else 0)
