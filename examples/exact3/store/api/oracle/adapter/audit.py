"""Link the staged adapter and original crate side by side for public API checks."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from faults import instrument

source = Path(sys.argv[1]).resolve()
id = os.environ['id']
directory = Path(os.environ['dir'])
common = Path(os.environ['common']) / 'adapter'
os.chdir(os.environ['S'])
audit = Path('audit')
audit.mkdir(exist_ok=True)
# Count entry to the actual emitted functions, never a call site in Rust.
# Keep this instrumentation out of the differential replay and timing runs.
code = Path(id, id + '.c').read_text()
symbols = sorted(set(re.findall(r'fn (laser_\w+)\(', source.read_text())))
assert symbols
(audit/'calls.c').write_text(instrument(code, symbols))


def run(*cmd):
    subprocess.run(cmd, check=True)


run('clang', '-O3', '-std=c11', '-ffp-contract=off', '-I'+id, '-c', 'audit/calls.c', '-o', 'audit/calls.o')
archive = audit / ('lib'+id+'.a')
archive.unlink(missing_ok=True)
run('ar', 'rcs', archive, 'audit/calls.o', *([] if id=='sfl' else ['backing.o']))
args = ['rustc', '--edition=2021', '-O', '-Cdebug-assertions=yes', '-Lnative=audit',
        *Path('debug-args').read_text().splitlines()]
run(*args, '--crate-type=rlib', '--crate-name=candidate', source, '-o', 'audit/libcandidate.rlib')
(audit/'compare.rs').write_text((common/'calls.rs').read_text() + '\n' +
                                (directory/'oracle/adapter/generated.rs').read_text())
run(*args, '--extern', 'candidate=audit/libcandidate.rlib', 'audit/compare.rs', '-o', 'audit/compare')
log = subprocess.check_output(['audit/compare'], text=True)
print(log, end='')
probes = [line.split()[1] for line in log.splitlines() if line.startswith('checked ')]
assert set(probes) == set(symbols), (symbols, probes)
counts = {label:int(count) for tag,label,count in map(str.split, log.splitlines()) if tag=='generated'}
assert counts and min(counts.values()) >= 1_000_000, counts
# Each child restores the clean prefix of operations, changes only the
# selected reply and exits before the generated families. A trap fails us.
refused = []
for index, symbol in enumerate(probes, 1):
    lines = subprocess.check_output(['audit/compare', str(index)], text=True, timeout=30).splitlines()
    assert lines[-1] == f'changed {index} {symbol}', lines[-2:]
    refused.append(symbol)
assert sorted(set(refused)) == symbols
print(id, len(refused), 'changed answers across', len(symbols), 'entries')
Path(id+'-calls.json').write_text(json.dumps(dict(entries=symbols, probes=len(probes),
    changed=len(refused), entries_refused=len(set(refused)), generated=counts)))
