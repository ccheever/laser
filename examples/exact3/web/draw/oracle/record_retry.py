"""Preserve an interrupted cargo build and its full linked-stage retry."""
import hashlib
import json
from pathlib import Path
from integrate import binding_digest
import sys


def digest(b):
    return hashlib.sha256(b).hexdigest()


def record(first, second):
    path = Path('evidence.json')
    evidence = json.loads(path.read_text())
    retry = json.loads(Path('linked-results.json').read_text())
    for key in ('compiler_pin', 'host', 'rustc', 'rust_pin'):
        assert evidence[key] == retry[key]
    base = evidence['rung1']
    rebuilt = retry['rung1']
    for key in ('base', 'native', 'wasm32', 'sha256', 'declarations', 'commands'):
        assert base[key] == rebuilt[key], key
    assert binding_digest(first) == base['binding_sha256'] == evidence['rung3']['binding_sha256']
    assert binding_digest(second) == rebuilt['binding_sha256'] == retry['rung3']['binding_sha256']
    assert binding_digest(first) == binding_digest(second)
    initial = evidence['rung3']
    assert set(initial['results']) == {'draw'}
    failed = initial['results']['draw']
    assert failed['exit'] and failed['passed'] == 0
    assert 'No space left on device' in Path(failed['output']).read_text()
    linked = retry['rung3']
    assert linked['results']['draw']['exit'] == 0
    assert 'web_totals' in linked and 'comparison' in linked
    assert linked['comparison']['only_linked'] == []
    assert len(linked['skip_trials']) == linked['trace_check']['entries']
    evidence['interrupted_link'] = dict(stage=initial, failures=evidence['failures'])
    evidence['retry'] = dict(build=rebuilt, command='python3 -B oracle/check.py linked',
        reason='No space left on device during caltrain-home link',
        initial_comment=first.splitlines()[0].decode(), retry_comment=second.splitlines()[0].decode(),
        binding_after_first_line_sha256=digest(second.partition(b'\n')[2]))
    evidence['rung3'] = linked
    evidence['failures'] = evidence['failures'] + retry['failures']
    path.write_text(json.dumps(evidence, indent=2)+'\n')


if __name__ == '__main__':
    record(*(Path(p).read_bytes() for p in sys.argv[1:]))
