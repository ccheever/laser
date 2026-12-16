"""Refuse seeded changes with the frozen K replay first, then the K suite."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from test_report import complete

id, directory = sys.argv[1:]
d = Path(directory)
common = Path(__file__).parent
src = Path(id+'_tests.lsrk')
mutant = Path(id+'_mutant.lsrk')
table = d/'oracle/mutations.tsv'
changes = [line.split('\t') for line in table.read_text().splitlines()]
names = [row[0] for row in changes]
assert names and len(set(names)) == len(names)
inputs = [src, table, *(d/'oracle'/('vectors.'+ext) for ext in ('lsrk','in.gz','out.gz')),
          *(common/f for f in ('run.sh','check.sh','mutate.py','limit.py','test_report.py'))]
if id != 'sfl':
    inputs.append(d.parents[1]/'store/api/native/backing.lsrk')
hashes = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in inputs}
pin = os.environ['K_PIN']
saved = json.loads((d/'evidence.json').read_text())
prior = saved['rungs']['2']
record = Path(id+'-mutations.json')
if (saved['compiler_pin'] == pin and prior.get('mutation_inputs') == hashes
        and prior['mutations'] == names and prior['refused'] == len(names)):
    print(id, 'verified hashes for', len(names), 'recorded refusals')
    record.write_text(json.dumps(dict(inputs=hashes, refused=names)))
    sys.exit(0)

def command(*args, allowed=(0,)):
    proc = subprocess.run([sys.executable, str(common/'limit.py'), '60', *args],
                          capture_output=True, text=True)
    if proc.returncode not in allowed:
        raise RuntimeError((args, proc.returncode, proc.stdout[-500:], proc.stderr[-500:]))
    return proc

laser = os.environ['LASER']
Path('fast.c').write_text('''#include "fixed.h"
int main(void) {
    bool ok = false;
    if (laser_fixed_replay(&ok)) return 2;
    return ok ? 0 : 1;
}
''')

def fixed(source):
    # The same ROM replay as laser test. Only an explicit false counts.
    Path('fixed.lsrk').write_text(source + f"""
@export_abi
fn fixed_replay() -> bool:
\tfacets no_gc, fuel
\treturn test_{id}_rust_vectors()
""")
    command(laser,'build','fixed.lsrk','--target=native64','--emit-abi','fixed')
    command('clang','-std=c11','-O0','-Ifixed','fast.c','fixed/fixed.c','-o','fast')
    return command('./fast',allowed=(0,1,2)).returncode

def decode(text):
    return text.replace(r"\n","\n").replace(r"\t","\t")

source = src.read_text()
assert fixed(source) == 0, 'unmodified fixed replay failed'
results = []
for name, before, after in changes:
    before = decode(before)
    assert source.count(before)==1,(name,source.count(before))
    altered = source.replace(before,decode(after))
    # A nonzero ABI status is inconclusive. Require a failed Laser test.
    if fixed(altered) != 1:
        mutant.write_text(altered)
        proc = command(laser,'test',str(mutant),'--target=native64','--json',allowed=(0,1))
        Path(id+'-mutation-'+name+'.log').write_text(proc.stdout+proc.stderr)
        result = json.loads(proc.stdout)
        complete(result, str(mutant))
        assert proc.returncode == 1 and not result['ok'] and result['failed']>0,(name,result)
        stage = 'suite'
    else:
        stage = 'ROM'
    results.append(name)
    print(id,'refused',name,stage,flush=True)
record.write_text(json.dumps(dict(inputs=hashes, refused=results)))
