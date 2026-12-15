"""Compare successful ABI returns at each call boundary against the required calls."""
from pathlib import Path
import csv, json, statistics
from probe import verify

here=Path(__file__).parent

def records(path):
    ops={}
    current=None
    for line in Path(path).read_text().splitlines():
        prefix,name=line.split()
        if prefix=='BEGIN':
            assert current is None and name not in ops
            current=name
            ops[current]=[]
        elif prefix=='END':
            assert current==name
            current=None
        elif prefix=='PAGES_RETURN':
            if current: ops[current].append(name)
        else: raise AssertionError(line)
    assert not current
    return ops

required={op:set(symbols) for op,*symbols in map(str.split,(here/'dispatch.txt').read_text().splitlines())}
assert required and all(required.values())
def missing(calls):
    return sorted(op for op,needed in required.items() if not needed.issubset(calls.get(op,[])))

stock=records('stock.calls')
linked=records('linked.calls')
assert stock.keys()==linked.keys()==required.keys()
assert not missing(linked),('missing K returns',missing(linked))
assert missing(stock)==sorted(required), 'full Rust substitution escaped'
refused=[]
for op in required:
    # Replace only this operation with the successful stock invocation.
    trial=dict(linked)
    trial[op]=stock[op]
    assert missing(trial)==[op],op
    refused.append(op)
    print('refused stock substitution',op)

# Give each required return its own omission control while keeping
# the other returns and the full Rust answer intact.
omissions=0
for op, names in required.items():
    for name in names:
        trial=dict(linked)
        trial[op]=[item for item in linked[op] if item!=name]
        assert missing(trial)==[op],(op,name)
        omissions+=1
print('refused individual K return omissions',omissions)
observed=verify(Path('probe.log').read_text())
try:
    verify(Path('stock.calls').read_text())
except SystemExit:
    print('refused full stock client with identical answers')
else:
    raise AssertionError('stock executable passed runtime gate')

def allocations(side):
    with open(side+'.csv') as stream:
        rows=list(csv.reader(stream))
    values={}
    for kind in ('map','set'):
        sizes={}
        for n in (1000,4000,16000,64000):
            cases=[int(row[4]) for row in rows if row[0]==kind and int(row[1])==n]
            assert len(cases)==3
            sizes[n]=statistics.median(cases)
        # Allow a pool doubling and depth growth, forbid full-key copies.
        assert sizes[64000]<4*sizes[1000],(side,kind,sizes)
        values[kind]=sizes
    return values

result=dict(operations=linked,return_omissions_refused=omissions,stock_substitutions_refused=refused,
            original_test_returns=observed,
            bytes_per_edit={side:allocations(side) for side in ['stock','linked']})
Path('dispatch.json').write_text(json.dumps(result,indent=2)+'\n')
print('original tests observed',len(observed),'distinct successful K returns')
print('bytes allocated per retained edit',result['bytes_per_edit'])
