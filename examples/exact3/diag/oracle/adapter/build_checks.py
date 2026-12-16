"""Exercise the actual Cargo builder in fresh, isolated fixture roots."""
import errno
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

work, results = map(Path, sys.argv[1:])
adapter = os.fsdecode((work / 'builder').read_bytes())
reference = Path((results / 'reference.path').read_text().strip())
[stock] = [a['filenames'][0] for a in map(json.loads, (reference/'artifacts.json').read_text().splitlines())
           if a.get('reason') == 'compiler-artifact' and a['target']['kind'] == ['custom-build']
           and Path(a['target']['src_path']).parent.name == 'diag']
ops = list(map(int, (work/'operations').read_text().split()))
root = Path(tempfile.mkdtemp(dir=work))
(root/'tables').mkdir()
(root/'tables/diagnostics.toml').write_text("""budget.ids=1
[[diagnostic]]
id='a.b'
layer='x'
class='finding'
severity='error'
title='Title'
rule='x'
""")
fixture = root/'fixtures/a.b'
inputs = fixture/'input'
(inputs/'src').mkdir(parents=True)
for name in ['src/lib.rs', 'src-old.txt', 'a.rs', 'a/b.rs', 'x/y', 'x-y', 'x.y', 'x0', 'z\\k']:
    f = inputs/name
    f.parent.mkdir(exist_ok=True)
    f.write_bytes(b'file')
(fixture/'record.json').write_text('{}')


def run(exe, op=None, reply=b'', status=0, overwrite=False):
    out = Path(tempfile.mkdtemp(dir=work))
    env = dict(os.environ, OUT_DIR=str(out), CARGO_MANIFEST_DIR=str(root))
    env.pop('DG_BUILDER', None)
    if op is not None:
        (out/'reply').write_bytes(reply)
        env.update(DG_REPLACE=str(op), DG_STATUS=str(status))
    if overwrite:
        env['DG_OVERWRITE'] = stock
    proc = subprocess.run([exe], cwd=root, env=env, capture_output=True)
    if overwrite:
        assert proc.returncode and b'discarded K output for ' in proc.stderr, proc.stderr
    elif op in [21, 25, 43, 44, 45]:
        assert proc.returncode == 1 and b'\x60a.b\x60 has no fixture' in proc.stderr, (op, proc.stderr)
    elif status:
        assert proc.returncode == 1 and proc.stderr == b'error: '+reply+b'\n', (op, proc.stderr)
    else:
        assert proc.returncode == 0, (op, proc.stderr)
    return out


def paths(out):
    return re.findall(r'FixtureFile\s*\{\s*path:\s*"([^"]*)"', (out/'catalog.rs').read_text())


def frame(data):
    return len(data).to_bytes(4, 'little') + data


original = run(stock)
normal = run(adapter)
assert paths(original) == paths(normal) and 'src/lib.rs' in paths(normal)
assert paths(normal).index('src/lib.rs') < paths(normal).index('src-old.txt')
assert 'z/k' in paths(normal) and r'z\\k' in (normal/'catalog.rs').read_text()
run(adapter, overwrite=True)
# Remove all input entries through a single substituted request or reply.
absent = {21: b'', 25: b'', 43: b'', 44: b'', 45: b'\0'}
outputs = {26: 'ids.rs', 27: 'catalog.rs', 41: 'applicability.txt'}
checked = []
for op in ops:
    marker = f'replaced {op}'.encode()
    if op in absent:
        run(adapter, op, absent[op])
    elif op in outputs:
        assert (run(adapter, op, marker)/outputs[op]).read_bytes() == marker
    elif op in (28, 42):
        run(adapter, op, marker, 3 << 32)
    elif op == 24:
        schedule = (frame(b'a.b') + b'\2' + frame(b'a.b/input/src') + b'\1'
                    + frame(b'a.b/record.json') + b'\2' + frame(b'a.b/repaired'))
        assert paths(run(adapter, op, schedule)) == ['lib.rs']
    else:
        raise AssertionError(f'untested build operation {op}')
    checked.append(op)
assert set(checked) == {*absent, *outputs, 24, 28, 42}
# Filesystems may reject invalid bytes. Rust PathBuf vector replay is unconditional.
try:
    bad = os.open(os.fsencode(inputs)+b'/bad\xff.txt', os.O_WRONLY | os.O_CREAT, 0o600)
except OSError as exc:
    if exc.errno not in (errno.EINVAL, errno.EILSEQ):
        raise
    invalid = f'filesystem rejected byte name ({exc.errno})'
else:
    os.close(bad)
    actual = paths(run(adapter))
    assert paths(run(stock)) == actual and 'bad\ufffd.txt' in actual
    invalid = 'matched'
summary = dict(operations=checked, substituted=len(checked), stock_overwrite_refused=True,
               fixture_names=paths(normal), invalid_name=invalid)
(results/'build-controls.json').write_text(json.dumps(summary, indent=2)+'\n')
print('Diagnostic build controls:', summary)
