"""Stage published K as siblings with the filenames each provider requires."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile


def inputs():
    plan = Path('vendor/plan/shared')
    core = Path('vendor/engine/core-plan')
    evaluation = Path('vendor/engine/core-eval/shared')
    style = Path('vendor/kernel/style')
    return {
        'session': [core / 'types.lsrk', *sorted((core / 'shared').glob('*.lsrk')),
                    core / 'session/image.lsrk'],
        'clocks': [core / 'types.lsrk'] + [core / 'clocks' / (f + '.lsrk') for f in (
            'vendor/base/006/fields', 'vendor/base/006/number', 'vendor/base/006/text',
            'vendor/base/006/libm/integral', 'vendor/base/006/libm/remainder',
            'vendor/num/records', 'vendor/num/writer', 'vendor/num/date', 'timers', 'format', 'live_time')],
        'plan': [*sorted(plan.glob('*.lsrk')), Path('shared/frames.lsrk')],
        'scope': [*sorted(evaluation.glob('*.lsrk')), Path('shared/evaluation.lsrk')],
        'style': [style / 'api.lsrk', Path('shared/projection_store.lsrk'),
                  Path('types.lsrk')],
        'computed': [Path('vendor/engine/core/shared/style.lsrk')],
    }


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def stage(root, name):
    root.mkdir(parents=True)
    files = inputs()[name]
    if name == 'clocks':
        # The clocks group publishes these functions in the combined library.
        # Follow core-plan/clocks/oracle/replay.py source() byte for byte.
        header = 'from "fields.lsrk" import base_Decimal, base_Width'
        body = files[0].read_text() + '\n'.join(p.read_text().replace(header, '') for p in files[1:])
        (root / 'clocks.lsrk').write_text(body)
    else:
        for path in files:
            if name == 'session' and path.name == 'image.lsrk':
                continue
            shutil.copyfile(path, root / path.name)
        if name == 'session':
            # Session image reads are a joined provider. Keep both original
            # bodies and import the owner's image record declarations once.
            text = (files[-1].parent.parent / 'shared/image.lsrk').read_text()
            (root / 'image.lsrk').write_text(text + '\n' + files[-1].read_text())
    path = Path('shared/adopt', name + '_test.lsrk')
    shutil.copyfile(path, root / path.name)
    return root / path.name


def run(root, name, laser):
    src = stage(root, name)
    def call(*args):
        proc = subprocess.run(args, text=True, stdout=subprocess.PIPE)
        if proc.returncode:
            print(proc.stdout, flush=True)
            proc.check_returncode()
        return proc.stdout
    output = call(laser, 'test', src, '--native-timeout-ms', '3600000')
    print(output.strip(), flush=True)
    n, total = map(int, re.search(r'(\d+)/(\d+) passed', output).groups())
    assert n == total and n
    info = dict(tests=n, sources={p.name: digest(p) for p in sorted(root.glob('*.lsrk'))})
    for target in ['native64', 'wasm32']:
        wasm = src.with_suffix('.wasm')
        emit = ['-o', wasm] if target == 'wasm32' else ['--emit-abi', root, '--static-lib', root / 'libtest.a']
        result = call(laser, 'build', src, '--release', '--lean', '--target=' + target, *emit)
        info[target] = re.search(r'LEAN (\d+/\d+)', result)[1]
    expected, extra = test_names(name)
    assert n == len(expected)
    info['wasm_tests'] = int(call('node', 'oracle/wasm_test.js', wasm, *expected, *extra))
    info['wasm_provider_tests'] = extra
    assert info['wasm_tests'] == n + len(extra)
    return info


def test_names(name):
    src = Path('shared/adopt', name + '_test.lsrk').read_text()
    expected = ['laser_' + f for f in re.findall(r'^fn (test_\w+)\(', src, re.M)]
    # Wasm also exposes the two public tests in the imported evaluator.
    extra = ['laser_test_ce_order', 'laser_test_ce_numbers'] if name == 'scope' else []
    return expected, extra


def verify_pins():
    pins = json.loads(Path('shared/adopt/sources.json').read_text())
    for name, sha in pins.items():
        assert digest(Path(name)) == sha, name
    for files in inputs().values():
        for path in files:
            if path.parts[0] == 'vendor':
                assert str(path) in pins, path


def verify(graph):
    verify_pins()
    assert graph.keys() == inputs().keys()
    with tempfile.TemporaryDirectory() as work:
        for name, result in graph.items():
            root = Path(work) / name
            stage(root, name)
            assert result['sources'] == {p.name: digest(p) for p in root.glob('*.lsrk')}, name
            expected, extra = test_names(name)
            assert result['tests'] == len(expected) > 0
            assert result['wasm_provider_tests'] == extra
            assert result['wasm_tests'] == len(expected) + len(extra)
            for target in ('native64', 'wasm32'):
                assert re.fullmatch(r'\d+/\d+', result[target])
    return sum(result['tests'] for result in graph.values())


def check(root, names):
    verify_pins()
    root.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=root) as work:
        return {name: run(Path(work) / name, name, os.environ['LASER']) for name in names}


if __name__ == '__main__':
    if sys.argv[1:2] == ['stage']:
        verify_pins()
        print(stage(Path(sys.argv[3]), sys.argv[2]))
    else:
        print(json.dumps(check(Path(os.environ['TMPDIR']), sys.argv[1:] or list(inputs())), indent=2))
