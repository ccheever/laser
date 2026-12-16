"""Seeded discovery and the input manifest verified by the ordinary package check."""
from pathlib import Path
import hashlib
import os
import subprocess

HERE = Path(__file__).resolve().parent


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def group(files):
    h = hashlib.sha256()
    for name, path in sorted(files):
        h.update((str(name)+'\0'+digest(path)+'\n').encode())
    return h.hexdigest()


def manifest(root, pin, log):
    local = sorted(root.glob('*.lsrk'))
    scripts = group((n, HERE/n) for n in ('replay.py', 'subset.py', 'wasm.js', 'sweep.py'))
    vendor = group((p.relative_to(root), p) for p in (root/'vendor').rglob('*.lsrk'))
    joined = group((p.name, p) for p in local+[root/'order'])
    cases = root/'oracle'
    vectors = digest(cases/'vectors.txt')
    private = digest(cases/'private.lsrk')
    lines = ['file\tcompiler_pin\tsource_sha256\tvectors_sha256\tprivate_sha256\tscripts_sha256\tlocal_and_order_sha256\tvendor_sha256\tresults_sha256']
    rows = log.read_text().splitlines()[1:]
    assert {row.split('\t')[0] for row in rows} == {p.name for p in local}
    for p in local:
        selected = [r for r in rows if r.startswith(p.name+'\t')]
        assert 0 < len(selected) <= 40
        result = hashlib.sha256(('\n'.join(selected)+'\n').encode()).hexdigest()
        lines.append('\t'.join([p.name, pin, digest(p), vectors, private, scripts, joined, vendor, result]))
    return '\n'.join(lines)+'\n'


def verify(root, pin):
    o = root/'oracle'
    actual = manifest(root, pin, o/'kmutate.tsv')
    assert actual == (o/'mutation-pins.tsv').read_text(), f'{root.name}: stale mutation evidence'
    return hashlib.sha256(actual.encode()).hexdigest()


def discover(root, work, env):
    work.mkdir(parents=True, exist_ok=True)
    env = dict(env, TMPDIR=str(work), MUT_DRIVER=str(HERE/'replay.py'))
    env.pop('MUT_ALL', None)
    before = group((p.relative_to(root), p) for p in root.rglob('*.lsrk'))
    vectors = digest(root/'oracle/vectors.txt')
    prefix = 'if [ -n "$BASH_ENV" ]; then . "$BASH_ENV"; fi; '
    rows = []
    for file in sorted(root.glob('*.lsrk')):
        log = work/(file.stem+'.tsv')
        env['MUT_UNIT'] = file.name
        env['MUT_BEFORE'] = str(file)
        log.unlink(missing_ok=True)
        status = subprocess.run(['kmutate', file.name, '--root', '.', '--max', '40',
            '--seed', '1', '--timeout', '600', '--jobs', '2',
            '--fast', prefix+'python3 -B "$MUT_DRIVER"',
            '--run', prefix+'MUT_ALL=1 python3 -B "$MUT_DRIVER"', '--out', log],
            env=env, cwd=root).returncode
        assert status in (0, 1) and log.is_file(), file.name
        lines = log.read_text().splitlines()
        rows.extend(lines if not rows else lines[1:])
    assert before == group((p.relative_to(root), p) for p in root.rglob('*.lsrk'))
    assert vectors == digest(root/'oracle/vectors.txt')
    out = work/'kmutate.tsv'
    out.write_text('\n'.join(rows)+'\n')
    (work/'mutation-pins.tsv').write_text(manifest(root, env['K_PIN'], out))
    return rows
