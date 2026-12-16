"""Verify recorded faults against their actual inputs and fresh Rust outputs."""
import csv
import hashlib
import json
from pathlib import Path
import re
import struct
import sys
from check import D

def digest(data):
    return hashlib.sha256(data).hexdigest()

def hashes():
    patterns = [
        '*.lsrk', 'vendor/**/*', 'wide/*.lsrk', 'paged/*.lsrk',
        # The independent Apple client has its own K tests and sweep manifest.
        'oracle/guards.lsrk', 'oracle/negative.lsrk', 'oracle/vendor_test.lsrk',
        'oracle/pages_test.lsrk', 'oracle/replay.lsrk',
        'oracle/mutation*.tsv', 'oracle/page-mutations.tsv', 'mutation-survivors.tsv',
        'oracle/baseline-10.json', 'oracle/wasm.js', 'oracle/pages_wasm.js',
        'oracle/vectors.bin.gz', 'oracle/capture*', 'oracle/edges.rs',
    ]
    modules = 'source widen pages page_check check vectors parity edges mutations corpus fault recheck wide_check'
    patterns.extend(f'oracle/{m}.py' for m in modules.split())
    return {str(p):digest(p.read_bytes()) for pat in patterns for p in Path('.').glob(pat) if p.is_file()}

def rows(path):
    with path.open('rb') as f:
        while h:=f.read(36):
            n=sum(struct.unpack_from('<5I',h,16))
            b=f.read(n)
            if len(b)!=n:raise ValueError('short vector')
            yield digest(h+b)

def witnesses():
    # A concurrent capture can permute calls and repeat requests. Preserve
    # the exact failing record of each seed, including its expected answer.
    base=json.loads(Path('oracle/baseline-10.json').read_text())
    counts=[s for e in base['rungs']['2'] for s in e['counts']]
    seeds,=[s for s in counts if s.startswith('refused 52/52 mutations')]
    if 'refused 96/96 previously accepted mutations' not in counts or not base['complete']:
        raise ValueError('incomplete seed run')
    cases=dict(re.findall(r'([^ ]+)=(\d+)',seeds))
    if len(cases)!=52:raise ValueError('missing case numbers')
    return base,cases

def record():
    base,cases=witnesses()
    stream=D/'faults.bin'
    ids=list(rows(stream))
    assert len(ids)==85979
    return dict(compiler=base['compiler'],exact3=base['exact3'],inputs=hashes(),
                original_stream_sha256=digest(stream.read_bytes()),
                witnesses={name:ids[int(i)-1] for name,i in cases.items()},
                paging=dict(seed=10,maximum=40,jobs=2,fast='python3 oracle/page_check.py fast',
                            run='python3 oracle/page_check.py full',initially_refused=74,
                            caught_by_short_frame=1,equivalent=5))

def verify(pin):
    stored=json.loads(Path('oracle/sweeps.json').read_text())
    base,cases=witnesses()
    if pin!=stored['compiler'] or pin!=base['compiler']:
        raise ValueError('compiler pin differs from recorded sweeps')
    if json.loads((D/'evidence.json').read_text())['exact3']!=stored['exact3']:
        raise ValueError('reference revision changed')
    actual=hashes()
    if actual!=stored['inputs']:
        raise ValueError('stale sweep inputs',sorted(set(actual.items())^set(stored['inputs'].items())))
    if set(cases)!=set(stored['witnesses']):raise ValueError('missing seed')
    missing=set(stored['witnesses'].values())
    for name in ('edges.bin','vectors.bin'):
        missing.difference_update(rows(D/name))
    if missing:raise ValueError('missing Rust witnesses',missing)
    with open('oracle/page-mutations.tsv') as f:
        samples=list(csv.DictReader(f,delimiter='\t'))
    with open('mutation-survivors.tsv') as f:
        ledger=list(csv.DictReader(f,delimiter='\t'))
    equivalent=[r for r in ledger if r['file'].startswith('paged/')]
    s=stored['paging']
    if len(equivalent)!=s['equivalent'] or len(samples)!=80:raise ValueError('incomplete ledger')
    for f in ['paged/runtime.lsrk','paged/program.lsrk']:
        if sum(x['file']==f for x in samples)!=s['maximum']:raise ValueError(f)
    refused=0
    for row in samples:
        line=Path(row['file']).read_text().splitlines()[int(row['line'])-1]
        if not line[int(row['column'])-1:].startswith(row['was']):raise ValueError(row)
        result=row.pop('result')
        if result=='refused':
            refused+=1
        elif result!='SURVIVED':raise ValueError(row)
        elif row['file']=='paged/program.lsrk' and row['was']=='414' and row['became']=='413':
            if 'test_pg_short_frame' not in Path('oracle/pages_test.lsrk').read_text():raise ValueError(row)
        elif not any(all(item[k]==v for k,v in row.items()) for item in equivalent):
            raise ValueError(row)
    if refused!=s['initially_refused']:raise ValueError(refused)
    print('matched',len(actual),'sweep input hashes, 52 Rust witnesses and 96 saved rejections,',
          '80 paging faults (74 initial refusals, 1 short frame regression, 5 equivalent)')

if __name__=='__main__':
    if sys.argv[1:] == ['--record']:
        print(json.dumps(record(),sort_keys=True,indent=2))
    else:verify(sys.argv[1])
