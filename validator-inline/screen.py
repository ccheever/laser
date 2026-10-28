#!/usr/bin/env python3
"""M0: build, compare, count and time the separately compiled inline candidate.

@ref LLP 0002.003#36-benchmark-discipline — check every binary before two rotated sessions.
@ref LLP 0002.003.001#72-promotion-and-inlining-on-v2-and-the-table-free-control — canonical pool, table-free route (b).
Generated files and executable handoff stay in raw/inline. No receipt is issued.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import statistics
import struct
import subprocess
import sys

PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parent
EXPERIMENT = ROOT / 'showcase/lexer/arm-d/experiments'
RAW = PACKAGE / 'raw/inline'
CAT = ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat'
sys.path.insert(0, str(EXPERIMENT))
import image
import instrument
import optimize
import promote
import shape

image.RAW = shape.RAW = RAW
ENV = {**os.environ, 'PYTHONDONTWRITEBYTECODE': '1', 'LEAN_NUM_THREADS': '1',
       'RUSTFLAGS': '-C target-cpu=native'}
NAMES = ['v2', 'inline']
PIN = 'f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf'


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(name, value):
    (RAW / name).write_text(json.dumps(value, indent=2)+'\n')


def run(args, label, cwd=ROOT):
    args = list(map(str, args))
    with (RAW / 'commands.txt').open('a') as log:
        log.write(repr(args)+'\n')
    with (RAW / (label+'.log')).open('w') as log:
        result = subprocess.run(args, cwd=cwd, env=ENV, stdout=log, stderr=subprocess.STDOUT)
    if result.returncode:
        raise RuntimeError((RAW / (label+'.log')).read_text()[-6000:])
    print(label+': PASS', flush=True)


def stamp(label):
    now = subprocess.check_output(['date', '-u', '+%Y-%m-%dT%H:%M:%SZ'], text=True).strip()
    with (RAW / 'milestones.txt').open('a') as log:
        log.write(now+' '+label+'\n')
    print(now+' '+label, flush=True)


def metadata(name):
    return json.loads((RAW / (name+'.json')).read_text())


def load(name):
    m, code, functions = instrument.load_generated(name)
    frames = {f['name']: f for f in metadata(name)['frames']}
    return m, code, [{**frames[f['name']], **f} for f in functions]


def bind_image(name):
    m, _, _ = instrument.load_generated(name)
    data = instrument.object_text(RAW / (name+'-count-source.o'))
    pin = json.loads((ROOT / 'showcase/lexer/arm-d/image/s4v2/lexer-image.json').read_text())
    frozen = struct.pack('<8324I', *[int(w, 0) if isinstance(w, str) else w for w in pin['words']])
    assert hashlib.sha256(frozen).hexdigest() == PIN
    assert data[m['codeWords']*4:] == frozen[pin['codeWords']*4:]
    assert len(data[m['codeWords']*4:]) == 312
    if name == 'v2':
        assert data == frozen, 'fresh recipe compilation must reproduce the proved V2 bytes'
    else:
        assert m['codeWords'] > 0
    (RAW / (name+'.bin')).write_bytes(data)
    write(name+'-image.json', dict(codeWords=m['codeWords'], words=len(data)//4,
          imageSha256=hashlib.sha256(data).hexdigest(), poolBytes=309, paddingBytes=3))


def bind_binary(name):
    binary = RAW / 'bins' / name
    symbols = {}
    for line in subprocess.check_output(['nm', '-n', binary], text=True).splitlines():
        fields = line.split()
        if len(fields) == 3 and fields[2] in ('_experiment_image', '_experiment_image_end'):
            symbols[fields[2]] = int(fields[0], 16)
    start, end = symbols['_experiment_image'], symbols['_experiment_image_end']
    data = binary.read_bytes()
    assert struct.unpack_from('<I', data)[0] == 0xfeedfacf
    pos = 32
    for _ in range(struct.unpack_from('<I', data, 16)[0]):
        kind, size = struct.unpack_from('<II', data, pos)
        if kind == 0x19:
            for j in range(struct.unpack_from('<I', data, pos+64)[0]):
                section = pos+72+80*j
                address, length, offset = struct.unpack_from('<QQI', data, section+32)
                if address <= start < end <= address+length:
                    extent = data[offset+start-address:offset+end-address]
                    expected = instrument.object_text(RAW / (name+'-linked.o'))
                    assert extent == expected, name
                    write(name+'-linked.json', dict(bytes=len(extent),
                          imageSha256=hashlib.sha256(extent).hexdigest(), executableSha256=digest(binary)))
                    return
        pos += size
    raise ValueError('missing complete image extent')


def build(names):
    (RAW / 'bins').mkdir(parents=True, exist_ok=True)
    shutil.copy2(EXPERIMENT / 'raw/bins/arm-b', RAW / 'bins/arm-b')
    for name in names:
        bind_image(name)
        instrument.count_image(name)
        for variant in (name, name+'-count'):
            shape.build_binary(variant, metadata(name)['frameBytes'])
            run(['clang', '-c', RAW / (variant+'.s'), '-o', RAW / (variant+'-linked.o')],
                variant+'-linked-assemble')
            bind_binary(variant)
    stamp('M0 BUILD: '+', '.join(names))


def verify(names):
    shape.verify(names, 'inline-'+'-'.join(names))
    checked = RAW / 'checked.json'
    values = json.loads(checked.read_text()) if checked.exists() else {}
    values.update({name: digest(RAW / 'bins' / name) for name in names})
    write('checked.json', values)
    stamp('M0 EQUALITY: '+', '.join(names))


def checked(name):
    binary = RAW / 'bins' / name
    assert json.loads((RAW / 'checked.json').read_text())[name] == digest(binary), name
    return binary


def count(names):
    for name in names:
        args = [str(checked(name+'-count')), '--counts', str(CAT)]
        with (RAW / 'commands.txt').open('a') as log:
            log.write(repr(args)+'\n')
        with (RAW / (name+'-counts.txt')).open('w') as out, (
                RAW / (name+'-counts.err')).open('w') as err:
            subprocess.run(args, check=True, stdout=out, stderr=err, env=ENV)
        instrument.summarize(name)
    stamp('M0 COUNTS: '+', '.join(names))


def promotion(names):
    """One fixed diagnostic; no new allocator or search, no layer-2 proof."""
    for source in names:
        m, code, functions = load(source)
        changes, stats = promote.allocate(code, functions)
        name = source+'-promoted'
        image.emit(m, code, functions, name+'-allocated', changes)
        m2, code2, fs2 = instrument.load_generated(name+'-allocated')
        original = dict(code2)
        for _ in range(12):
            if not (optimize.forward(code2, fs2)+optimize.dead(code2)+optimize.branch_layout(code2)):
                break
        image.emit(m2, original, fs2, name,
                   {pc: ([text] if text else []) for pc, text in code2.items() if text != original[pc]})
        write(name+'-promotion.json', stats)
        write(name+'.json', metadata(source))


def bench(names, session):
    order = list(names) if session == 1 else list(reversed(names))
    target = RAW / ('timing-'+str(session)+'.jsonl')
    assert not target.exists(), 'retain existing sessions'
    run(['node', ROOT / 'showcase/lexer/bench/run.mjs', *[checked(n) for n in order],
         '--input', CAT, '--rounds', 9, '--iters', 50, '--warmup', 5, '--unofficial',
         '--out', target], 'timing-'+str(session))
    stamp('M0 SESSION '+str(session))


def summary():
    result = dict(inputSha256=digest(CAT), sessions=[], images={})
    for session in (1, 2):
        groups = {}
        rows = [json.loads(line) for line in (RAW / ('timing-'+str(session)+'.jsonl')).read_text().splitlines()]
        for row in rows:
            assert row['official'] is False and 'error' not in row
            assert (row['bytes_consumed'], row['tokens'], row['refusals']) == (1451061, 259741, 0)
            groups.setdefault(Path(row['binary']).name, []).append(row['ns_median']/1e6)
        times = {n: dict(medianMs=statistics.median(xs), minMs=min(xs), maxMs=max(xs), rows=len(xs))
                 for n, xs in groups.items()}
        assert all(t['rows'] == 9 for t in times.values())
        gain = 1-times['inline']['medianMs']/times['v2']['medianMs']
        diagnostic = (1-times['inline-promoted']['medianMs']/times['v2-promoted']['medianMs']
                      if 'inline-promoted' in times else None)
        result['sessions'].append(dict(session=session, rows=len(rows), times=times,
              inlineElapsedReduction=gain, promotedInlineElapsedReduction=diagnostic))
    result['go'] = all(s['inlineElapsedReduction'] >= .03 for s in result['sessions'])
    for name in result['sessions'][0]['times']:
        result['images'][name] = dict(image=metadata(name+'-image'),
              dynamic=metadata(name+'-dynamic'), binarySha256=digest(checked(name)))
    write('results.json', result)
    print(json.dumps(result, indent=2))


def manifest(names):
    paths = [RAW / 'bins' / n for n in ['arm-b', *names]]
    paths += [RAW / (n+suffix) for n in names for suffix in ('.bin', '.s', '-image.json')]
    (RAW / 'SHA256SUMS').write_text(''.join(digest(p)+'  '+str(p.relative_to(RAW))+'\n' for p in paths))
    commands = ['#!/bin/sh', 'set -eu',
                'bundle=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)',
                '(cd "$bundle" && shasum -a 256 -c SHA256SUMS)',
                'cd "$bundle/../../.."']
    for session in (1, 2):
        order = names if session == 1 else list(reversed(names))
        commands.append('node showcase/lexer/bench/run.mjs '+
                        ' '.join('"$bundle/bins/'+n+'"' for n in order)+
                        ' --input showcase/lexer/bench/raw/dev-accepted.cat --rounds 9 --iters 50 --warmup 5'+
                        ' --out "$bundle/studio-a-'+str(session)+'.jsonl"')
    (RAW / 'rerun-interleaved.sh').write_text('\n'.join(commands)+'\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['build', 'verify', 'count', 'promotion', 'bench', 'summary', 'manifest'])
    parser.add_argument('names', nargs='*')
    parser.add_argument('--session', type=int, choices=[1, 2], default=1)
    args = parser.parse_args()
    if args.action == 'bench':
        bench(args.names or NAMES, args.session)
    elif args.action == 'summary':
        summary()
    else:
        globals()[args.action](args.names or NAMES)
