import csv,json,os,platform,subprocess
from pathlib import Path
from bootstrap import w
from faults import faults

def read(name):
    return json.loads((w/name).read_text())

def mutations():
    recorded=read('mutations.json')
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
        tally[name]=dict(seeded=len(rows),refused=len(rows)-len(kept),equivalent=kept)
    return tally

def record(proof,reference,*,diagnostics=None):
    env=os.environ
    tests=read('tested.json')
    skipped=read('bypass.json')
    named=read('faults.json')
    assert len(named)==len(faults) and all(named.values())
    stages=(w/'rust.txt').read_bytes()
    assert stages==(w/'k.txt').read_bytes()
    libraries=read('libraries.json')
    waves=read('waves.json')
    observations=read('wave-tests.json')
    data=dict(rust=env['EXACT3_PIN'],compiler=env['K_PIN'],host=platform.platform(),
        rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
        rung1=proof,rung2=dict(reference=reference,replay=tests,generated=read('generated.json'),
        swift=observations,staging=dict(command='cargo run --offline --locked (oracle/stage.rs, original and K)',passed=len(stages.splitlines())),
        mutations=dict(command="kmutate FILE --root . --max 5 --run 'python3 -B oracle/mutant.py'",
                       files=mutations(),targeted=named),
        bypass=dict(command='python3 oracle/bypass.py via check.sh',refused=skipped)),
        rung3=dict(libraries=libraries,waves=waves,rust_control=read('rust-ratchet.json'),
                   build='cargo test --locked --offline --no-run --message-format=json -p exact-apple-tool --test wave1_host_fixes --test wave2_host_fixes'))
    if diagnostics:
        data['rung3']['diagnostics']=diagnostics
    Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
    for name,suite in list(libraries.items())+list(waves.items()):
        if name=='skip': continue
        if name.startswith('wave') and (not suite['swift_inputs'] or not suite['hunks']):
            raise RuntimeError(f'{name} did not exercise K Swift compilation inputs')
        if suite['exit'] or not suite.get('passed') or suite['skipped_simulator']:
            raise RuntimeError(f'{name} incomplete, see evidence.json')
    if 'skip' in waves:
        raise RuntimeError(waves['skip'])
    print('seed evidence saved',flush=True)
