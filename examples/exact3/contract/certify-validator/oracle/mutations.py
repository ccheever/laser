"""Rebuild one changed implementation at a time and replay the Rust outputs."""
import ctypes as c
import json
import os
from pathlib import Path
import subprocess

class Slice(c.Structure):
    _fields_ = [('ptr', c.c_void_p), ('length', c.c_uint32)]

p = 'cv'
cases = list(zip(Path('cases.jsonl').read_bytes().splitlines(),
                 map(json.loads, Path('answers.jsonl').read_bytes().splitlines()), strict=True))
# The adapter receives an already constructed Certificate. Its expected
# answer comes from validate(&cert), independent of text deserialization.
typed, answer = Path('typed.jsonl').read_bytes().splitlines()
base = Path(p + '.lsrk').read_text()
store = c.create_string_buffer(4 * 262144)
tmp = c.create_string_buffer(65536)
dst = c.create_string_buffer(65536)
for i, (name, old, new) in enumerate(json.load(open('seeds.json'))):
    assert old in base, name
    Path('changed.lsrk').write_text(base.replace(old, new, 1))
    with open('mutation.log', 'w') as log:
        subprocess.run([os.environ['LASER'], 'build', 'changed.lsrk', '--release', '--lean',
                        '--target=native64', '--emit-abi', '.'], check=True, stdout=log)
    lib = f'./changed{i}.so'
    subprocess.run(['clang','-O3','-ffp-contract=off','-shared','-fPIC','changed.c','-o',lib],check=True)
    library = c.CDLL(lib)
    trials = [(library.laser_cv_value, 'cv_value', typed, answer)]
    trials.extend((library.laser_cv_run, idx, line, None if expected is None else expected.encode())
                  for idx, (line, expected) in enumerate(cases))
    for run, idx, line, expected in trials:
        src = c.create_string_buffer(line)
        n = c.c_uint64()
        status = run(Slice(c.addressof(src),len(line)),Slice(c.addressof(store),262144),
                     Slice(c.addressof(tmp),65536),Slice(c.addressof(dst),65536),c.byref(n))
        got = dst.raw[:n.value-1] if n.value else None
        if status or n.value > len(dst)+1 or got != expected:
            print(name, 'refused at', idx, 'status', status, flush=True)
            break
    else:
        # A native survivor still has to pass Pilot, forced checks and all
        # private tests. Refuse only a named test failure, never a build error.
        suite=Path('vectors.lsrk').read_text()
        assert suite.startswith(base)
        Path('changed_tests.lsrk').write_text(suite.replace(old,new,1))
        attempt=subprocess.run([os.environ['LASER'],'test','changed_tests.lsrk','--target=native64'],
                               stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        Path('changed-tests.log').write_text(attempt.stdout)
        if attempt.returncode==0:raise AssertionError('survived: '+name)
        assert 'test_' in attempt.stdout and 'passed' in attempt.stdout,attempt.stdout[-600:]
        print(name,'refused at three-arm test',attempt.stdout[-300:],flush=True)
