"""Reproduce the independent reviewer's faults in small three-arm programs."""
import json
import os
import subprocess
from pathlib import Path

out = Path(os.environ["S"]) / "reviewer"
out.mkdir(exist_ok=True)
groups = {
    'number': 'types number number_tests',
    'evolution': 'types lib evolution evolution_tests',
    'wire': 'types lib wire records remedy ports_tests',
}
seeds = [
    ('number', 's.len-at>1', 's.len-at>2', 'seeded_one_edit_number_lexemes_are_refused'),
    ('number', 'half==0 and (tail or (q&1)!=0)', 'half==0 and tail', 'rounding_tie_parity'),
    ('evolution', 'next): return 2', 'next): return 1', 'seeded_incompatible_format_range_requires_staged_recovery'),
    ('evolution', 'for j in 0..<i:', 'for j in 1..<i:', 'duplicate_in_first_field_precedes_zero'),
    ('evolution', '*%1099511628211', '*1099511628211', 'permanent_field_numbers_are_order_independent'),
    ('wire', 'count<=remaining', 'count<remaining', 'sequence_exact_remaining'),
    ('wire', '!=tag: return 103', '!=tag: return 102', 'envelope_tag_before_payload'),
    ('number', 'e>f.max_e:', 'e>f.max_e+1:', 'exponent_saturates_at_infinity'),
]

def run(name, program):
    src = out / (name+'.lsrk')
    src.write_text(program)
    p = subprocess.run([os.environ['LASER'], 'test', src], capture_output=True, text=True)
    log = p.stdout + p.stderr
    (out / (name+'.log')).write_text(log)
    return p.returncode, log

programs = {}
for group, files in groups.items():
    names = ('vendor/base/text ' + files).split()
    programs[group] = '\n'.join(Path(n+'.lsrk').read_text() for n in names)
    code, log = run(group, programs[group])
    assert code == 0 and 'passed (Native -O3 == ASan/UBSan == Pilot)' in log, log[:500]

results = {}
for i, (group, old, new, case) in enumerate(seeds, 1):
    name = f'm{i}'
    program = programs[group]
    assert program.count(old) == 1, (name, old)
    code, log = run(name, program.replace(old, new))
    test = 'test_ca_' + case
    assert code and 'FAIL '+test+':' in log, (name, log[:600])
    results[name] = dict(file=group+'.lsrk', was=old, became=new, rejected_by=test)
    print(name, test, 'refused', flush=True)
(out/'results.json').write_text(json.dumps(results))
