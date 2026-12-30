"""Compare to the Python oracle and inspect linked paths on macOS ARM64."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile

from variants import HERE, LASER, ROOT, NAMES, generate, replace


# The shared JSON oracle leaves ctypes arguments unspecified. Specialize
# its bindings for Laser on this platform without changing the test cases.
BINDINGS = """
        p, n, u = c.c_void_p, c.c_size_t, c.c_uint32
        for name, types in {
            "parse": [p,p,n], "root": [p], "kind": [p,u], "len": [p,u],
            "item": [p,u,u], "find": [p,u,p,n], "set": [p,u,p,n,p,n],
            "remove": [p,u,p,n], "write": [p,u,p], "copy": [p,p,n],
            "end": [p], "end_out": [p]
        }.items():
            fn = getattr(self.lib, "json_" + name)
            fn.argtypes = types
            fn.restype = None if name.startswith("end") else u
"""


def oracle(d, lib, env):
    text = (ROOT / 'one/json/check.py').read_text()
    file = d / 'oracle.py'
    hook = '            setattr(self, n, f)'
    file.write_text(replace(text, hook, hook + BINDINGS))
    return run([sys.executable, '-B', file, lib, '31002', '3000'], env)


def run(args, env):
    done = sp.run(args, env=env, text=True, capture_output=True, timeout=150)
    text = done.stdout + done.stderr
    if done.returncode:
        raise RuntimeError((args, done.returncode, text[-1800:]))
    return text.strip()


def paths(lib, env):
    # Positive instruction check on this linked build, not a proof about lowering.
    asm = run(['otool', '-tvV', lib], env)
    sections = re.split(r'^(_\w+):\n', asm, flags=re.M)
    functions = dict(zip(sections[1::2], sections[2::2]))

    def vector_path(name, seen=()):
        body = functions[name].split('\n_', 1)[0]
        if 'umaxv.16b' in body and 'cmeq.16b' in body:
            return [*seen, name]
        for target in re.findall(r'\t(?:b|bl)\t(_f_(?:find|segment|plain_end))\b', body):
            if target not in seen and target in functions:
                if path := vector_path(target, (*seen, name)):
                    return path
        return []

    return {n: vector_path(n) for n in ('_probe', '_f_string')}


def native(d, text, env):
    # Count attempted exits in a distinct test copy, never in the timed library.
    marked, sites = re.subn(r'i = lo_; goto (up0|plain);', r'++surrendered; i = lo_; goto \1;', text)
    (d / 'counted.c').write_text('unsigned long long surrendered;\n' + marked)
    run(['clang', '-O2', '-fsanitize=address,undefined', '-fno-sanitize-recover=all',
         '-I', d, d / 'counted.c', HERE / 'native.c', '-o', d / 'counted'], env)
    scans, docs, exits = map(int, run([d / 'counted'], env).split())
    return dict(probes=scans, parses=docs, exit_sites=sites, exits=exits)


def inspect(folder, name):
    d = folder / name
    src = generate(d, name)
    env = dict(os.environ, LASER_CACHE=str(d / 'cache'))
    for var in ('LASER_PROOFS', 'LASER_BLOCKS'):
        env.pop(var, None)
    code, lib = d / 'reader.c', d / 'reader.dylib'
    header = d / 'reader.h'
    log = run([sys.executable, '-B', LASER, 'build', src, '-o', code, '-o', lib, '-o', header], env)
    text = code.read_text()
    selected = name in ('checked16', 'checked32', 'giveup')
    if name == 'badblock':
        assert 'plain loop ships' in log and 'differs' in log, log
    else:
        assert 'plain loop ships' not in log, log
    assert ('loop_find(' in text) == selected
    for symbol in ('json_parse', 'probe'):
        edge, = [row for row in text.splitlines() if 'DOOR(' + symbol + ')(' in row]
        assert 'size_t n_text' in edge and edge.index('n_text > MOST') < edge.index('(u32)n_text')
    if selected:
        width = 32 if name == 'checked32' else 16
        assert f'top0: while (end0 - i >= {width})' in text
        assert f'i = end1 - {width}' in text
    found = paths(lib, env)
    if selected:
        assert all(found.values()), found
    control = native(d, text, env)
    assert (control['exit_sites'] > 0) == selected
    assert (control['exits'] > 0) == (name == 'giveup'), control
    answer = oracle(d, lib, env)
    assert '3000 documents' in answer, answer
    return dict(name=name, selected=selected, build=log, paths=found, native=control,
                differential=answer, sha256={f.name: hashlib.sha256(f.read_bytes()).hexdigest()
                                            for f in (d / 'read.lsr', header, code, lib)})


def main():
    with tempfile.TemporaryDirectory() as tmp:
        results = []
        for name in NAMES:
            results.append(inspect(Path(tmp), name))
            print(name, results[-1]['native'], file=sys.stderr)
    print(json.dumps(results, indent=2))


if __name__ == '__main__':
    main()
