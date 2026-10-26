#!/usr/bin/env python3
"""Count the exact original assembly trace, including clang's inlined functions.

@ref LLP 0002.003#118-s4-the-route — measure the residual walker/lowering gap before proof.
All new generated files live in raw/. No instrumented executable is timed.
"""
import argparse
import collections
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
from datetime import datetime, timezone

import image

HERE, ROOT, RAW = image.HERE, image.ROOT, image.RAW


def stamp(label):
    line = datetime.now(timezone.utc).isoformat(timespec='seconds')+' '+label
    with (RAW / 'gap-milestones.txt').open('a') as f:
        f.write(line+'\n')
    print(line, flush=True)


def run(args, label, env=None, cwd=ROOT):
    args = [str(a) for a in args]
    with (RAW / 'gap-commands.txt').open('a') as out:
        out.write(repr(args)+'\n')
    with (RAW / f'gap-{label}.log').open('w') as out:
        p = subprocess.run(args, cwd=cwd, env=env, stdout=out, stderr=subprocess.STDOUT)
    if p.returncode:
        print((RAW / f'gap-{label}.log').read_text()[-5000:])
        raise RuntimeError(f'{label}: {p.returncode}')
    print(label+': PASS', flush=True)


def source(name):
    if name == 'walker':
        return HERE / 'vector_ceiling.c'
    return next((ROOT / 'showcase/lexer/arm-c/target/release/build').glob('*/out/bridge-O3.c'))


def flags(name):
    opts = ['-std=c11', '-O1' if name == 'O1' else '-O3', '-ffp-contract=off',
            '-mcpu=native', '-g', '-w', '-fno-strict-aliasing', '-DLSR_COUNT_ALLOC']
    if name == 'noinline':
        opts.append('-fno-inline')
    if name == 'walker':
        opts.remove('-DLSR_COUNT_ALLOC')
        opts += ['-DVECTOR_BLOCKS=0', '-DVECTOR_SCALAR=1', '-I', RAW]
    return opts


def instruction(line):
    text = line.split(';', 1)[0].strip()
    return text if re.match(r'^[a-z][a-z0-9.]*\s', text) or text in ('ret', 'nop') else None


def instrument(name):
    lines = (RAW / f'gap-{name}.s').read_text().splitlines()
    functions, instructions, pending = [], [], []
    current, loc, sites = None, None, []
    # Only actual branch/function targets split blocks. Debug/LOH labels are
    # deliberately not split: a probe between a LOH pair would invalidate it.
    targets = set()
    for line in lines:
        text = instruction(line)
        if text:
            op, *rest = text.split(None, 1)
            if op in ('b', 'bl', 'cbz', 'cbnz', 'tbz', 'tbnz') or op.startswith('b.'):
                targets.add(rest[0].rsplit(',', 1)[-1].strip())
    for i, line in enumerate(lines):
        text = line.split(';', 1)[0].strip()
        if re.match(r'^_[\w.]+:$', text):
            current = text[:-1]
            functions.append(current)
            pending.append(current)
        elif re.match(r'^[\w.]+:$', text):
            pending.append(text[:-1])
        if text.startswith('.loc'):
            m = re.match(r'\.loc\s+(\d+)\s+(\d+)\s+(\d+)', text)
            if m:
                loc = [int(x) for x in m.groups()]
                sites = [(a, int(b)) for a, b in re.findall(r'([-\w.]+\.c):(\d+):\d+', line)]
        ins = instruction(line)
        if current and ins:
            instructions.append(dict(line=i, function=current, text=ins,
                                     labels=pending, loc=loc, sites=sites))
            pending = []
        if text == '.cfi_endproc':
            current, pending, loc, sites = None, [], None, []
    blocks, prev = [], None
    for ins in instructions:
        op = prev['text'].split()[0] if prev else ''
        terminal = op in ('b', 'bl', 'blr', 'br', 'ret', 'cbz', 'cbnz', 'tbz', 'tbnz') or op.startswith('b.')
        if (prev is None or ins['function'] != prev['function'] or terminal
                or targets.intersection(ins['labels']) or any(l.startswith('LBB') for l in ins['labels'])):
            blocks.append(dict(id=len(blocks), function=ins['function'], instructions=[]))
        blocks[-1]['instructions'].append(ins)
        prev = ins
    assert len(blocks)*8 < 32768, len(blocks)
    starts = {b['instructions'][0]['line']: b['id'] for b in blocks}
    replacements = {}
    for j, ins in enumerate(instructions[:-1]):
        if re.match(r'adr\s+x\d+, LBB', ins['text']):
            load = instructions[j+1]
            assert re.match(r'ldrb\s+w\d+, \[x\d+, x\d+\]', load['text']), load
            replacements[load['line']] = re.sub(r'^ldrb', 'ldr', load['text']).replace(']', ', lsl #2]')
    jump_entries = sum(bool(re.match(r'\s*\.byte\s+\(LBB', l)) for l in lines)
    assert bool(replacements) == bool(jump_entries)
    out = []
    for i, line in enumerate(lines):
        if i in starts:
            offset = 8*starts[i]
            # Darwin leaf code may use the 128-byte red zone. Place saves
            # below it; preserve both scratch registers, NZCV and original SP.
            out += ['sub sp, sp, #160', 'stp x16, x17, [sp]', 'mrs x16, nzcv',
                    'str x16, [sp, #16]', 'adrp x16, _gap_counts@PAGE',
                    'add x16, x16, _gap_counts@PAGEOFF', f'ldr x17, [x16, #{offset}]',
                    'add x17, x17, #1', f'str x17, [x16, #{offset}]',
                    'ldr x16, [sp, #16]', 'msr nzcv, x16', 'ldp x16, x17, [sp]',
                    'add sp, sp, #160']
        # Probes expand branch distances beyond clang's byte jump table.
        # Widen entries/load together; this preserves one original instruction.
        line = replacements.get(i, line)
        if re.match(r'\s*\.byte\s+\(LBB', line):
            line = line.replace('.byte', '.long', 1)
        m = re.match(r'\s*(tbz|tbnz)\s+(.*),\s*(LBB\w+)', line)
        if m:
            inverse = 'tbnz' if m[1] == 'tbz' else 'tbz'
            # Only instrumented distance is enlarged; retain the original
            # single branch's weight, excluding this trampoline's words.
            line = f'{inverse} {m[2]}, LGAP_skip_{i}\nb {m[3]}\nLGAP_skip_{i}:'
        out.append(line)
    out += [f'.zerofill __DATA,__bss,_gap_counts,{len(blocks)*8},3', '.globl _gap_counts']
    (RAW / f'gap-{name}-count.s').write_text('\n'.join(out)+'\n')
    (RAW / f'gap-{name}-blocks.json').write_text(json.dumps(blocks, indent=2)+'\n')
    print(name, len(instructions), 'instructions', len(blocks), 'blocks', len(functions), 'functions')
    return len(blocks)


def build(name):
    private = name in ('baseline', 'all-postopt', 'copies', 'newline')
    if private and name not in ('copies', 'newline'):
        original = 'baseline' if name == 'baseline' else 'shape-all-postopt'
        (RAW / f'gap-{name}.s').write_text((RAW / f'{original}.s').read_text())
    elif not private:
        run(['clang', *flags(name), '-S', source(name), '-o', RAW / f'gap-{name}.s'], name+'-assembly')
    blocks = instrument(name)
    deps = HERE / 'target/release/deps'
    common = next(deps.glob('liblexer_common-*.rlib'))
    run(['clang', '-O3', '-Wall', '-Wextra', '-Werror', '-c', HERE / 'gap_usage.c',
         '-o', RAW / 'gap-usage.o'], 'usage-object')
    for counter in (False, True):
        suffix = '-count' if counter else ''
        obj = RAW / f'gap-{name}{suffix}.o'
        run(['clang', '-c', RAW / f'gap-{name}{suffix}.s', '-o', obj], name+suffix+'-object')
        args = ['rustc', '--edition=2021', '-C', 'opt-level=3', '-C', 'target-cpu=native',
                '--extern', f'lexer_common={common}', '-L', f'dependency={deps}',
                '-C', f'link-arg={obj}', '-C', f'link-arg={RAW / "gap-usage.o"}',
                '-C', 'link-arg=-lm', HERE / 'gap_driver.rs',
                '-o', RAW / 'bins' / f'gap-{name}{suffix}']
        if name == 'walker':
            args += ['--cfg', 'gap_walker']
        if private:
            args += ['--cfg', 'gap_private']
        if counter:
            args += ['--cfg', 'gap_counts']
        run(args, name+suffix+'-rustc', env={**os.environ, 'GAP_BLOCKS': str(blocks)})
    stamp(name+' built')


def summarize(name):
    blocks = json.loads((RAW / f'gap-{name}-blocks.json').read_text())
    weights = dict((int(a), int(b)) for a, b in (l.split() for l in (RAW / f'gap-{name}-counts.txt').read_text().splitlines()))
    assert len(weights) == len(blocks)
    functions = collections.Counter()
    calls = collections.Counter()
    external = collections.Counter()
    all_names = {b['function'] for b in blocks}
    for b in blocks:
        b['visits'] = weights[b['id']]
        functions[b['function']] += len(b['instructions'])*b['visits']
        for ins in b['instructions']:
            text = ins['text']
            if text.startswith(('bl\t', 'bl ', 'b\t_', 'b _')):
                target = text.split()[-1]
                calls[target] += b['visits']
                if target not in all_names and target.startswith('_'):
                    external[target] += b['visits']
    result = dict(instructions=sum(functions.values()), per_byte=sum(functions.values())/1451061,
                  functions=dict(functions), calls=dict(calls), external=dict(external),
                  executableSha256=hashlib.sha256((RAW/'bins'/f'gap-{name}-count').read_bytes()).hexdigest())
    (RAW / f'gap-{name}-dynamic.json').write_text(json.dumps(result, indent=2)+'\n')
    print(name, result['instructions'], 'instructions;',
          {k: v for k, v in result['functions'].items() if v},
          'external:', {k: v for k, v in result['external'].items() if v})


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['build', 'summarize'])
    p.add_argument('names', nargs='+', choices=['arm-c', 'walker', 'O1', 'noinline', 'baseline', 'all-postopt', 'copies', 'newline'])
    args = p.parse_args()
    for name in args.names:
        (build if args.action == 'build' else summarize)(name)
