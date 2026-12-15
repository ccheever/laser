"""Small deterministic Rust fixtures for the independent source mutation run."""
import base64
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import zlib

root = Path(__file__).resolve().parents[1]
fixture = root / 'oracle' / 'audit-vectors.json'


def vectors(directory):
    raw = {name:(directory / (name+'.bin')).read_bytes()
           for name in ('refusals','words','ease','mix','bell_0_8_0','bell_0_8_1')}
    data = (directory / 'sample.bin').read_bytes()
    raw['sample'] = data[:64*1600]+data[64*5400:64*5800]+data[64*27000:64*27380]+data[-64*200:]
    return raw


def literal(data):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'


def read(name):
    return (root/name).read_text()


def run(which):
    raw = {k:zlib.decompress(base64.b64decode(v)) for k,v in json.loads(fixture.read_text()).items()}
    if which == 'compare':
        assert raw == vectors(Path.cwd())
        return
    if which in ('index','structure'):
        # Exercise link invariants before a full traversal can hit a cycle.
        checks = read('oracle/structure.lsrk')
        split = checks.index('pub fn test_gc_motion_heap')
        status = test('rotation',read('index.lsrk') + checks[:split])
        if status:
            return status
        status = test('structure',read('index.lsrk') + checks[split:])
        if status or which == 'structure':
            return status
    if which in ('sampling','guards'):
        code = read('sampling.lsrk') + read('guards.lsrk') + read('oracle/refusals.lsrk')
        code += read('oracle/odd-phase.lsrk')
        replay = read('oracle/replay.lsrk')
        code += replay[replay.index('fn gc_motion_words'):]
        for name in ('refusals','words','ease','mix','sample'):
            code += f'pub fn test_gc_{name}_audit() -> bool:\n\treturn gc_motion_{name}({literal(raw[name])})\n'
    else:
        assert which in ('index','deadlines')
        code = read('index.lsrk') + read('deadlines.lsrk') + read('oracle/edges.lsrk') + read('oracle/keeper-audit.lsrk') + read('oracle/bells.lsrk')
        for name in ('bell_0_8_1',):
            code += f'''pub fn test_gc_{name}() -> u32:
\tvar s: FixedArray[u64,192]=fixed_new()
\tvar batch: FixedArray[u64,320]=fixed_new()
\tvar prior: FixedArray[u64,1]=fixed_new()
\treturn gc_motion_bells(data: {literal(raw[name])}, fault: 0, edit s: s.as_mut_slice(), edit batch: batch.as_mut_slice(), edit prior: prior.as_mut_slice())
'''
    return test('audit',code)


def test(stem,code):
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as work:
        (Path(work)/(stem+'.lsrk')).write_text(code)
        return subprocess.run([os.environ['LASER'],'test',stem+'.lsrk'],cwd=work).returncode


if __name__ == '__main__':
    sys.exit(run(sys.argv[1]))
