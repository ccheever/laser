"""Collect focused vectors alongside the independently batched full stream."""
import os
from pathlib import Path

s = Path(os.environ['S'])
# Laser test calls zero-argument native and Pilot tests. The wasm harness
# lends one persistent region above the module's data and stack instead.
for wasm in (False, True):
    with (s/('wasm_cases.lsrk' if wasm else 'fixtures.lsrk')).open('w') as out:
        for i, path in enumerate(sorted((s/'cases').glob('*'))):
            if i:
                print(file=out)
            lines = path.read_text().splitlines()
            scratch = any('op_check_form(' in line or 'op_limit_retry(' in line for line in lines)
            params = 'edit workspace: Slice[u8]' if scratch and wasm else ''
            print(f'pub fn test_op_{path.name}({params}) -> bool:\n\tfacets no_gc, fuel', file=out)
            if scratch and not wasm:
                print('\tvar workspace: FixedArray[u8,24900]=fixed_new()', file=out)
            for line in lines:
                for name, arg in [('op_check_form', 'bytes'), ('op_limit_retry', 'buf')]:
                    if f'{name}(' in line:
                        buf = 'workspace' if wasm else 'workspace.as_mut_slice()'
                        line = line.replace('): return false', f', edit {arg}: {buf}): return false')
                print('\t' + line, file=out)
            print('\treturn true', file=out)
