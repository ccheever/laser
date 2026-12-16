import csv,json,os,platform,subprocess
from pathlib import Path
from bootstrap import w
from faults import faults
from mutations import identity

def read(name):
    return json.loads((w/name).read_text())

def mutations():
    sweep=read('sweep.json')
    assert sweep['inputs']==identity(), 'stale mutation result'
    recorded=sweep['files']
    known={tuple(row[:4]) for row in list(csv.reader(Path('mutation-survivors.tsv').read_text().splitlines(),delimiter='\t'))[1:]}
    assert set(recorded)==set(Path('order').read_text().splitlines())
    tally={}
    for name,report in recorded.items():
        rows=list(csv.DictReader(report['report'],delimiter='\t'))
        assert rows or name=='table.lsrk'
        kept=[]
        for row in rows:
            if row['result']=='refused': continue
            key=tuple(row[k] for k in ['file','line','was','became'])
            assert row['result']=='SURVIVED' and key in known,row
            kept.append(key)
        assert report['exit']==int(bool(kept))
        tested=report.get('tested',sweep['inputs'])
        assert tested[name]==sweep['inputs'][name]
        differences={k:v for k,v in tested.items() if sweep['inputs'].get(k)!=v}
        tally[name]=dict(seeded=len(rows),refused=len(rows)-len(kept),equivalent=kept,
                         jobs=report.get('jobs',2),compiler=report.get('compiler',sweep['compiler']),
                         prior_input_digests=differences)
    return dict(compiler=sweep['compiler'],inputs=sweep['inputs'],files=tally,
                command="kmutate FILE --root . --timeout 90 --jobs JOBS --run 'python3 -B oracle/mutant.py'")

def complete(report,path):
    assert report['test_report_version']==2 and not report['entry_errors'],path
    entry,=report['entries']
    assert entry['path']==path and entry['status']=='complete',path
    assert len(entry['tests'])==report['passed']+report['failed']>0
    assert not report['fuel_exhausted'],path

def replay(proof,reference):
    env=os.environ
    tests=read('tested.json')
    skipped=read('bypass.json')
    named=read('faults.json')
    assert set(named)=={label for label,_,_ in faults} and all(named.values())
    stages=(w/'rust.txt').read_bytes()
    assert stages and stages==(w/'k.txt').read_bytes()==(w/'paged.txt').read_bytes()
    observations=read('wave-tests.json')
    complete(tests,'all.lsrk')
    complete(observations,'swift_inputs.lsrk')
    data=dict(rust=env['EXACT3_PIN'],compiler=env['K_PIN'],host=platform.platform(),
        rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
        rung1=proof,rung2=dict(status='passed',reference=reference,replay=tests,generated=read('generated.json'),
        swift=observations,staging=dict(command='cargo build --offline --locked (oracle/stage.rs, original, K and forced paging), run each with 90s timeout',passed=len(stages.splitlines()),paged=len((w/'paged.txt').read_bytes().splitlines())),
        mutations=dict(**mutations(),targeted=named),
        bypass=dict(command='python3 oracle/bypass.py via check.sh',refused=skipped)))
    (w/'replay-evidence.json').write_text(json.dumps(data,indent=2)+'\n')
    print('Rung 2 passed. Portable evidence saved in',w/'replay-evidence.json',flush=True)
    return data

def outcome(libraries,waves,control):
    # Distinguish a reproduced upstream failure from a new integration failure.
    if set(libraries)!={'exact-apple-tool','exact-macos'}: return 4
    if 'skip' not in waves and set(waves)!={'wave1_host_fixes','wave2_host_fixes'}: return 4
    blocked='skip' in waves
    for name,suite in list(libraries.items())+list(waves.items()):
        if name=='skip': continue
        if name.startswith('wave') and (not suite.get('swift_inputs') or not suite.get('hunks')): return 4
        if not suite.get('passed') or suite['skipped_simulator']: return 4
        if suite['exit'] or suite.get('failed'):
            diagnostic='Swift has 23066 lines, ceiling 23000'
            if (name=='exact-apple-tool' and suite.get('failed')==control.get('failed')==1
                and suite['exit']==control.get('exit')==101 and suite.get('failures')
                and suite['failures']==control.get('failures')
                and all(diagnostic in s.get('output','') for s in [suite,control])):
                blocked=True
            else:
                return 4
    if control['exit'] and not libraries['exact-apple-tool']['exit']: return 4
    return 3 if blocked else 0

def record(data):
    libs,waves,control=read('libraries.json'),read('waves.json'),read('rust-ratchet.json')
    rc=outcome(libs,waves,control)
    state={0:'passed',3:'blocked',4:'failed'}[rc]
    data['rung3']=dict(status=state,exit=rc,libraries=libs,waves=waves,rust_control=control,
        build='cargo test --locked --offline --no-run --message-format=json -p exact-apple-tool --test wave1_host_fixes --test wave2_host_fixes')
    Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
    print('Rung 2 passed. Rung 3',state,'(exit',str(rc)+'). See evidence.json.',flush=True)
    if rc: raise SystemExit(rc)
