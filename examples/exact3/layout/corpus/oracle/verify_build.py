"""Check a completed fleet build offline, independently of the group test results."""
from collections import Counter
import csv
import hashlib
import json
import re
import sys
from pathlib import Path


def joined_body(path):
    # Check against the original file even if the emitted source and its
    # recorded hash changed together. Only imports, shared visibility and
    # leading pairs of spaces change when assembling the portable unit.
    body = re.sub(r'^from .*$', '', path.read_text(), flags=re.M)
    if path.parent == Path('shared'):
        body = re.sub(r'^pub fn ', 'fn ', body, flags=re.M)
    return re.sub(r'^(?:  )+', lambda m: '\t' * (len(m[0]) // 2), body, flags=re.M).encode()


def verify(out):
    if not __debug__:
        raise RuntimeError('Enable Python assertions to verify a build')
    report = json.loads((out / 'build.json').read_text())
    source = (out / 'corpus.lsrk').read_bytes()
    assert report['mode'] == ['build']
    assert hashlib.sha256(source).hexdigest() == report['sha256']
    groups = csv.DictReader(Path('GROUPS.tsv').read_text().splitlines(), delimiter='\t')
    landed = [g['group'] for g in groups if Path(g['group']).is_dir()]
    assert list(report['groups']) == landed, 'group missing or out of order'
    assert not report['checks'] and not re.search(rb'^(?:pub )?fn test_', source, re.M), 'test in build'

    # The adapter-only build used to strip imports without bringing the
    # canonical definitions into the unit. Check the K itself as well as
    # the file list, including declarations with no consumer yet.
    modules = sorted(Path('shared').glob('*.lsrk'))
    assert sorted(report['shared_modules']) == list(map(str, modules)), 'shared module missing'
    group_files = [path for paths in report['groups'].values() for path in paths]
    # Frames already names some of the shared modules. Preserve first use.
    inputs = list(dict.fromkeys([*group_files, *report['shared_modules']]))
    assert len(inputs) == report['joined_sources'], 'source count mismatch'
    end = 0
    for name in inputs:
        body = joined_body(Path(name)).strip(b'\n')
        start = source.find(body, end)
        assert start >= 0, f'{name} missing, changed or out of order'
        assert source.count(body) == 1, f'{name} joined more than once'
        end = start + len(body)
    declarations = re.compile(rb'^(?:pub )?(record|fn) (\w+)', re.M)
    emitted = Counter(declarations.findall(source))
    for module in [Path('shared.lsrk'), *modules]:
        for kind, name in declarations.findall(module.read_bytes()):
            assert emitted[kind, name] == 1, (str(module), name.decode())

    commands = [line.split() for line in report['commands']]
    for cmd in commands:
        assert cmd[:2] == ['laser', 'build'] and {'--release', '--lean'} <= set(cmd), cmd
    portable = [cmd for cmd in commands if cmd[2] == '$TMPDIR/corpus.lsrk']
    assert any('--static-lib' in cmd and '--target=wasm32' not in cmd for cmd in portable), 'native target missing'
    assert any('--target=wasm32' in cmd for cmd in portable), 'Wasm target missing'
    for artifact, magic in [('libcorpus.a', b'!<arch>\n'), ('corpus.wasm', b'\0asm')]:
        with (out / artifact).open('rb') as f:
            assert f.read(len(magic)) == magic, artifact
    for target in ('native', 'wasm32'):
        counts = report[target]
        assert 0 < counts['total'] == counts['approved'] + counts['residual'], target
    print(f"Verified {len(landed)} groups, {len(inputs)} sources, "
          f"{len(modules)} shared modules and both Lean builds")


if __name__ == '__main__':
    if len(sys.argv) != 2:
        raise SystemExit('usage: python3 -B oracle/verify_build.py BUILD_DIRECTORY')
    verify(Path(sys.argv[1]))
