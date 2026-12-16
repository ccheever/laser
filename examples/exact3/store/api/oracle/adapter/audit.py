"""Link the staged adapter and original crate side by side for public API checks."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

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
prefix = '#include <stdint.h>\n#include <string.h>\n'
getter = 'uint64_t audit_hits(const char *name) {\n'
for symbol in symbols:
    prefix += f'static _Thread_local uint64_t hits_{symbol};\n'
    getter += f'if (!strcmp(name, "{symbol}")) return hits_{symbol};\n'
    code, n = re.subn(r'^uint32_t ' + symbol + r'\(.*\) \{', r'\g<0> ++hits_' + symbol + ';', code, flags=re.M)
    assert n == 1, symbol
(audit/'calls.c').write_text(prefix + getter + 'return UINT64_MAX;\n}\n' + code)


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
Path(id+'-calls.json').write_text(json.dumps(dict(entries=symbols, probes=len(probes), generated=counts)))
