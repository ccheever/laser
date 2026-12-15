"""Compile each published module through its sibling test client on both targets."""
from pathlib import Path
import json
import os


def exercise_shared(work, run, verify, digest):
    laser = os.environ['LASER']
    checks = {}
    for unit in sorted(Path('shared').glob('*.lsrk')):
        if unit.name.endswith('_test.lsrk'):
            continue
        client = unit.with_name(unit.stem+'_test.lsrk')
        assert 'from "'+unit.name+'" import ' in client.read_text(), unit
        result = json.loads(run(laser, 'test', client, '--json'))
        assert result['ok'] and result['passed'] > 0 and not result['failed']
        module = work/(unit.stem+'-shared.wasm')
        run(laser, 'build', client, '--target=wasm32', '--release', '--lean', '-o', module)
        count = int(run('node', 'oracle/wasm.js', module))
        assert count == result['passed']
        checks[str(unit)] = dict(source_sha256=digest(unit.read_text()),
            client_sha256=digest(client.read_text()), tests=count, wasm_tests=count,
            arms=result['arms'], native64=verify(client, 'native64'), wasm32=verify(client, 'wasm32'))
    return checks
