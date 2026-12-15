"""Extract proof baselines from an actual build, never from source literals."""
import json
import os
from pathlib import Path
import re
import sys

scratch = Path(os.environ['S'])


def counts(native, wasm):
    log = (scratch / native).read_text()
    portable = (scratch / wasm).read_text()
    accepted, sites, residual = map(int, re.search(
        r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual', log).groups())
    wasm_pair = tuple(map(int, re.search(r'LEAN (\d+)/(\d+)\)', portable).groups()))
    assert wasm_pair == (accepted, sites), (native, wasm_pair, accepted, sites)
    assert accepted > 0 and sites - accepted == residual
    emitted = int(re.search(r'emitted=(\d+)', log)[1])
    assert int(re.search(r'emitted=(\d+)', portable)[1]) == emitted
    return dict(approved=accepted, residual=residual, emitted=emitted)


def measured():
    return dict(pin=(scratch/'compiler-pin').read_text().strip(),
                core=counts('build.log', 'wasm.log'),
                redirect=counts('redirect.log', 'redirect-wasm.log'))


if __name__ == '__main__':
    result = measured()
    baseline = Path('oracle/proof-baseline.json')
    if sys.argv[1:] == ['--record']:
        baseline.write_text(json.dumps(result, indent=2) + '\n')
    else:
        expected = json.loads(baseline.read_text())
        assert result == expected, (result, expected)
        (scratch/'proofs.json').write_text(json.dumps(result))
