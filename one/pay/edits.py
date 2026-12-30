"""Compare identical edits with and without cached work."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess as sp
import sys
import tempfile
import time

from variants import HERE, LASER, generate, replace

CLAIMS = ['find', 'plain_end', 'segment', 'copy_segment', 'string', 'probe']
EDITS = ['same', 'step1', 'step2', 'body', 'helper', 'prefix', 'terminal', 'layout', 'option', 'badblock', 'checker']


def sha(data):
    return hashlib.sha256(data).hexdigest()


def change(folder, step):
    """Apply a frozen patch only to the exact original bytes."""
    for name, entry in json.loads((HERE / 'changes.json').read_text())[str(step)].items():
        path = folder / name
        assert sha(path.read_bytes()) == entry['base']
        lines = path.read_text().splitlines(keepends=True)
        for at, before, after in reversed(entry['edits']):
            start = at - 1
            assert lines[start:start+len(before)] == before
            lines[start:start+len(before)] = after
        path.write_text(''.join(lines))
        assert sha(path.read_bytes()) == entry['result']


def prepare(folder, name, weak):
    generate(folder, 'checked16')
    if name.startswith('step'):
        change(folder, 1)
    if name == 'step2':
        change(folder, 2)
    scan, read = folder / 'scanner.lsr', folder / 'read.lsr'
    s, t = scan.read_text(), read.read_text()
    if weak:
        s = re.sub(r'^\t+(?:gives each |gives result == |keep each ).*$', '', s, flags=re.M)
        t = re.sub(r'^\tneeds (?:each c in |stop == ).*$', '', t, flags=re.M)
    if name in ('prefix', 'terminal'):
        head, tail = s.split('fn segment(')
        marker = 'gives each' if name == 'prefix' else 'gives result =='
        claim, = [l for l in tail.splitlines() if marker in l]
        s = head + 'fn segment(' + replace(tail, claim, '')
    if name == 'badblock':
        s = replace(s, 'lt(u8x16(32))', 'lt(u8x16(31))')
    if name == 'body':
        s = replace(s, 'text[i] < 32:', 'text[i] <= 31:')
    if name == 'helper':
        s = replace(s, 'return plain_end(text, from)', 'let p = plain_end(text, from)\n\treturn p')
    if name == 'layout':
        a, b = t.split('record Got:')
        ls = b.splitlines(True)
        ls[1], ls[2] = ls[2], ls[1]
        t = a + 'record Got:' + ''.join(ls)
    scan.write_text(s)
    read.write_text(t)


# Observe checker calls. The wrapper changes cache identity and calls the same binary.
DRIVER = r"""
import hashlib, os, runpy, sys, shlex
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import judge
if os.getenv('ALT'):
    tool = Path(os.environ['ALT'])
    tool.write_text('#!/bin/sh\nexec ' + shlex.quote(str(judge.TOOL)) + ' "$@"\n')
    tool.chmod(0o700)
    judge.TOOL = tool
def record(what, text):
    with open(os.environ['TRACE'], 'a') as stream:
        print(what, hashlib.sha256(text.encode()).hexdigest(), file=stream)
ask, answer = judge.ask, judge.answer
def asked(text,*a,**k):
    record('asked',text)
    return ask(text,*a,**k)
def checked(text,*a,**k):
    record('checked',text)
    return answer(text,*a,**k)
judge.ask, judge.answer = asked, checked
sys.argv = sys.argv[2:]
runpy.run_path(sys.argv[0], run_name='__main__')
"""


def elapsed(args, env):
    start = time.monotonic_ns()
    r = sp.run(args, capture_output=True, text=True, env=env, timeout=150)
    return r.returncode, round((time.monotonic_ns()-start)/1e6, 2), (r.stdout+r.stderr).strip()


def run(folder, name, cache):
    trace = folder / 'trace'
    trace.write_text('')
    env = dict(os.environ, LASER_CACHE=str(cache), TRACE=str(trace))
    for k in ('LASER_PROOFS','LASER_BLOCKS','ALT'):
        env.pop(k, None)
    if name == 'checker':
        env['ALT'] = str(folder / 'block-wrapper')
    src = folder / 'json.lsr'
    out = folder / 'built.c'
    if out.exists():
        out.unlink()
    build = [sys.executable, '-B', '-c', DRIVER, str(LASER.parent), str(LASER), 'build', src, '-o', out]
    if name == 'option':
        build.append('--whole')
    code, build_ms, msg = elapsed(build, env)
    if code:
        raise RuntimeError((name, code, msg))
    text = out.read_text()
    assert ('loop_find(' in text) == (name != 'badblock'), (name, msg)
    assert ('plain loop ships' in msg) == (name == 'badblock'), msg
    which = CLAIMS + (['json_parse_range'] if name.startswith('step') else [])
    code, proof_ms, output = elapsed([sys.executable, '-B', LASER, 'stops', src, *which,
                                      '--seconds', '12', '--jobs', '2'], env)
    result = re.search(r'(\d+) of (\d+) functions fail no check', output)
    prior = re.search(r'(\d+) known from before', output)
    if not result:
        raise RuntimeError((name, output))
    closed, total = map(int, result.groups())
    if name in ('prefix','terminal'):
        assert total-closed == 1 and 'string:' in output and 'copy_segment needs ' + ('each c' if name=='prefix' else 'stop ==') in output, output
    else:
        assert closed == total and code == 0, (name, output)
    normalized = re.sub(r' \([\d.]+ s(?:, \d+ known from before)?\)', '', output)
    return dict(build_ms=build_ms, proof_ms=proof_ms, code=code, closed=closed, total=total,
                prior=int(prior[1]) if prior else 0, block=trace.read_text().splitlines(),
                verdict=normalized.replace(str(folder), 'READER'),
                emitted=sha(text.replace(str(LASER.parent), 'COMPILER').encode()),
                retained=sum(f.stat().st_size for f in cache.rglob('*') if f.is_file()))


def measure(root, weak):
    folder = root / 'src'
    baseline = root / 'baseline'
    prepare(folder, 'initial', weak)
    yield dict(edit='initial', weak=weak, cold=run(folder,'initial',baseline))
    for i, name in enumerate(EDITS[:3] if weak else EDITS):
        shutil.rmtree(folder)
        prepare(folder, name, weak)
        cold, warm = root / ('cold-' + name), root / ('warm-' + name)
        shutil.copytree(root / 'warm-step1' if name == 'step2' else baseline, warm)
        order = [('warm', warm), ('cold', cold)]
        if i % 2:
            order.reverse()
        rows = {which: run(folder, name, cache) for which, cache in order}
        mismatch = [k for k in ['emitted', 'verdict', 'code'] if rows['cold'][k] != rows['warm'][k]]
        yield dict(edit=name, weak=weak, mismatch=mismatch, **rows)


def validate(rows):
    expected = [(w, e) for w in (False, True) for e in ['initial', *(EDITS[:3] if w else EDITS)]]
    if [(r['weak'], r['edit']) for r in rows] != expected:
        raise ValueError('incomplete, reordered or mixed edit history')
    for record in rows:
        name, cold = record['edit'], record['cold']
        if cold['prior'] or not any(t.startswith('checked ') for t in cold['block']):
            raise ValueError(f'{name} reference did not establish a fresh result')
        negative = name in ('prefix', 'terminal')
        if cold['code'] != int(negative) or cold['total'] - cold['closed'] != int(negative):
            raise ValueError(f'unexpected check result for {name}')
        if name == 'initial':
            continue
        warm = record['warm']
        if record['mismatch'] or any(cold[k] != warm[k] for k in ('emitted','verdict','code','closed','total')):
            raise ValueError(f'fresh and incremental runs disagree for {name}')
        if name in ('checker','badblock','step2','body'):
            checked = lambda row: [t for t in row['block'] if t.startswith('checked ')]
            if checked(warm) != checked(cold):
                raise ValueError(f'expected a fresh block check for {name}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument('--verify', type=Path)
    choice.add_argument('--materialize', nargs=2, metavar=('EDIT', 'EMPTY_DIRECTORY'))
    args = parser.parse_args()
    if args.materialize:
        name, dest = args.materialize
        if name not in ('initial', 'step1', 'step2'):
            parser.error('choose initial, step1 or step2')
        prepare(Path(dest), name, False)
    elif args.verify:
        validate([json.loads(line) for line in args.verify.read_text().splitlines()])
    else:
        records = []
        for weak in (False, True):
            with tempfile.TemporaryDirectory() as temp:
                for row in measure(Path(temp), weak):
                    records.append(row)
                    print(json.dumps(row), flush=True)
        validate(records)
