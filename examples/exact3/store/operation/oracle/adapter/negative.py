"""Prove the three audited public paths reach K in the Rust tests."""
import json
import os
from pathlib import Path
import subprocess

s = Path(os.environ['S'])
crate = s / 'overlay/store/operation'
rustc = subprocess.check_output(['rustup', 'which', 'rustc'], cwd=crate, text=True).strip()
library = s/'libaudit.rlib'
subprocess.run([rustc, '--edition=2021', '-O', '--crate-name', 'exact_operation',
                '--crate-type=rlib', str(crate/'src/lib.rs'), '-o', str(library)], check=True)
tests = {
    'probe_id': ('entries[x]=catalog[p]', 'entries[x]=catalog[p]^1', 'probe_id_and_prefix'),
    'op_probe': ('entries[x+6]=ev[14]', 'entries[x+6]=0',
                 'agent::seeded_affordance_probe_separates_ready_and_refused'),
    'op_diff': ('result[1]=field', 'result[1]=field+%1',
                'agent::seeded_receipt_detects_toctou_drift_without_allocating'),
    'op_checked': ('owned[i]=data[i]', 'owned[i]=0',
                   'generated::seeded_generated_bytes_round_trip_and_decode_safely_without_allocating'),
}
source = (s/'operation.lsrk').read_text()
for name, (before, after, test) in tests.items():
    assert source.count(before) == 1
    path = s/f'changed_{name}.lsrk'
    path.write_text(source.replace(before, after))
    abi = s/f'abi_{name}'
    subprocess.run([os.environ['LASER'], 'build', str(path), '--target=native64', '--release',
                    '--lean', '--emit-abi', str(abi)], check=True, stdout=subprocess.DEVNULL)
    obj = path.with_suffix('.o')
    subprocess.run(['clang', '-std=c11', '-O3', '-ffp-contract=off', '-c',
                    str(abi/(path.stem+'.c')), '-o', str(obj)], check=True)
    exe = s/f'test_{name}'
    entry = Path('oracle/adapter/edges.rs') if name == 'probe_id' else crate/'tests/checks/main.rs'
    subprocess.run([rustc,'--test','--edition=2021','-O',str(entry),
                    '--extern',f'exact_operation={library}','-C',f'link-arg={obj}','-o',str(exe)],check=True)
    result = subprocess.run([str(exe), '--exact', test], text=True, capture_output=True)
    (s/f'{name}_negative.log').write_text(result.stdout + result.stderr)
    assert result.returncode == 101 and f'test {test} ... FAILED' in result.stdout, result.stdout[:400]
(s/'negative.json').write_text(json.dumps({name: row[2] for name,row in tests.items()}))
