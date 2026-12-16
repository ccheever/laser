"""Validate sampled fault outcomes and their actual replay inputs."""
import csv
import hashlib
import inspect
import json
import re
from pathlib import Path

ledger = Path('oracle/mutation-inputs.json')
transcript = Path('oracle/mutation-results.tsv')


def digest(data):
    return hashlib.sha256(data).hexdigest()


def files(paths):
    h = hashlib.sha256()
    for path in sorted(paths):
        h.update((str(path)+'\0'+digest(path.read_bytes())+'\n').encode())
    return h.hexdigest()


def rows_for(part, path):
    with path.open() as f:
        return [r for r in csv.DictReader(f, delimiter='\t') if r['file']==part+'.lsrk']


def record(check, part, pin, path):
    # tests() expands just this part's committed JSON rows, with their
    # labels and argument widths. source() includes its shared providers.
    rows = rows_for(part, path)
    assert rows
    program = check.source(part)
    cases = check.tests(part)
    scripts = [Path(name) for name in ('check.sh','oracle/mutate.sh','oracle/wasm.js','oracle/deps.py')]
    if part=='mount':
        from adapter.refusal import refuse_second
        program = refuse_second(program+cases)
        cases = ''
        scripts.append(Path('oracle/adapter/refusal.py'))
    functions = [check.source,check.literal,check.tests,check.run,check.build_wasm,check.wasm_tests,check.run_part]
    return dict(compiler=pin, k=digest(Path(part+'.lsrk').read_bytes()),
                tests=digest(check.tests(part).encode()), joined=digest((program+cases).encode()),
                vendor=files(Path('vendor').rglob('*.lsrk')),
                runner=digest((files(scripts)+''.join(map(inspect.getsource,functions))).encode()),
                transcript=digest(json.dumps(rows,sort_keys=True).encode()),
                tried=len(rows),refused=sum(r['result']=='refused' for r in rows))


def verify(check,pin):
    records=json.loads(ledger.read_text())
    assert set(records)==set(check.parts)
    allowed = {(r['file'],r['line'],r['was'],r['became']) for r in
               csv.DictReader(open('mutation-survivors.tsv'),delimiter='\t') if r['reason'].strip()}
    current=[]
    historical=[]
    for part,old in records.items():
        result=record(check,part,pin,transcript)
        prior=old['inputs']
        for key in ('k','tests','vendor','transcript','tried','refused'):
            assert prior[key]==result[key], f'{part} mutation {key} changed'
        if old.get('historical') or prior['compiler'] != pin:
            historical.append(part)
        else:
            assert result==prior, f'{part} mutation inputs changed'
            current.append(part)
        for row in rows_for(part,transcript):
            if row['result']!='refused':
                assert row['result']=='SURVIVED' and tuple(row[k] for k in ('file','line','was','became')) in allowed,row
    print('mutation records verified',current,'historical',historical)
    return dict(current=current,historical=historical,manifest=digest(ledger.read_bytes()))


def refresh(check,work,parts):
    records=json.loads(ledger.read_text()) if ledger.exists() else {}
    pin=re.search(r'git=([0-9a-f]{40})',check.run(check.laser,'--version'))[1]
    for part in parts:
        records[part]=dict(inputs=record(check,part,pin,work/'mutation-results.tsv'))
    (work/ledger.name).write_text(json.dumps(records,indent=2,sort_keys=True)+'\n')
