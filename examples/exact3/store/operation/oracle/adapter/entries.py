"""Require a named test to depend on each adapter entry's K result.

Only the Rust binding sees these interceptors. Internal K calls cannot
satisfy a control for an entry the adapter skips. One binary per suite
serves all single-entry faults, with an unmodified control for each.
"""
from pathlib import Path
import json
import os
import re
import subprocess

s = Path(os.environ['S'])
crate = s/'overlay/store/operation'
rustc = subprocess.check_output(['rustup', 'which', 'rustc'], cwd=crate, text=True).strip()
entries = set()
for path in (crate/'src').glob('*.rs'):
    entries.update(re.findall(r'ffi::(op_\w+)\(', path.read_text()))

receipt = 'agent::seeded_receipt_detects_toctou_drift_without_allocating'
notes = 'notes::seeded_notes_fields_are_encoded_once_at_every_alignment'
tests = {
    'op_to_hex': 'hex_encode',
    'op_from_hex': 'hex_decode',
    'op_begin': notes, 'op_append': notes, 'op_finish': notes,
    'op_describe': notes, 'op_word': notes,
    'op_checked': 'generated::seeded_generated_bytes_round_trip_and_decode_safely_without_allocating',
    'op_call': receipt, 'op_diff': receipt,
    'op_footprint': 'agent::seeded_footprint_classifies_reads_writes_and_digest',
    'op_probe': 'probe_id_and_prefix',
    'op_sha_feed': 'sha256::tests::fips_180_4_vectors',
}
assert entries == set(tests), ('uncovered or bypassed adapter entries', entries ^ set(tests))

out = s/'entry-controls'
(out/'integration').mkdir(parents=True, exist_ok=True)
(out/'types.rs').write_bytes((s/'types.rs').read_bytes())
bindings = (s/'integration/operation.rs').read_text()
header = (s/'integration/operation.h').read_text()
with (out/'controls.c').open('w') as file:
    print('#include "operation.h"\n#include <stdlib.h>\n#include <string.h>', file=file)
    for name in sorted(entries):
        args = re.search(rf'uint32_t laser_{name}\((.*)\);', header)[1]
        params = ', '.join(re.findall(r'(\w+)(?:,|$)', args))
        bindings = bindings.replace('laser_'+name+'(', 'control_'+name+'(')
        # Corrupt a byte in a successful hex result, leaving its status intact.
        edit = '*out_ret ^= 1;'
        if name in ('op_to_hex', 'op_from_hex'):
            edit = 'if (*out_ret) dst.ptr[0] ^= 1;'
        print(f'''uint32_t control_{name}({args}) {{
    uint32_t status = laser_{name}({params});
    const char *fault = getenv("OP_CORRUPT");
    if (!status && fault && !strcmp(fault, "{name}")) {{ {edit} }}
    return status;
}}''', file=file)
(out/'integration/operation.rs').write_text(bindings)
subprocess.run(['clang', '-std=c11', '-I', str(s/'integration'), '-c', str(out/'controls.c'),
                '-o', str(out/'controls.o')], check=True)
lib = out/'libcontrols.rlib'
flags = [rustc, '--edition=2021', '-O']
env = dict(os.environ, S=str(out))
subprocess.run(flags + ['--crate-type=rlib', '--crate-name', 'exact_operation',
                        str(crate/'src/lib.rs'), '-o', str(lib)], env=env, check=True)
for suite, source in [('edges', Path('oracle/adapter/edges.rs')),
                      ('checks', crate/'tests/checks/main.rs'), ('unit', crate/'src/lib.rs')]:
    cmd = flags + ['--test', str(source), '-C', f'link-arg={out}/controls.o',
                   '-C', f'link-arg={s}/operation.o', '-o', str(out/suite)]
    if suite != 'unit':
        cmd += ['--extern', f'exact_operation={lib}']
    subprocess.run(cmd, env=env, check=True)
for name, test in tests.items():
    suite = 'unit' if test.startswith('sha256::') else 'checks' if '::' in test else 'edges'
    for fault in ['', name]:
        result = subprocess.run([str(out/suite), '--exact', test], env=dict(env, OP_CORRUPT=fault),
                                text=True, capture_output=True)
        (out/f'{name}-{bool(fault)}.log').write_text(result.stdout + result.stderr)
        status = 'FAILED' if fault else 'ok'
        assert result.returncode == (101 if fault else 0) and f'test {test} ... {status}' in result.stdout, (
            name, fault, result.stdout[:500], result.stderr[:200])
(out/'refused.json').write_text(json.dumps(tests))
