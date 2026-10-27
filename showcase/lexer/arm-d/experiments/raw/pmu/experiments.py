#!/usr/bin/env python3
"""Counter-directed, unproved ordinary images; verify before interleaved timing.

@ref LLP 0002.003#118-s4-the-route — measure reversible changes before proof work.
@ref LLP 0002.003#36-benchmark-discipline — preserve controls and verify executable hashes.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import statistics
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[5]
SOURCE = HERE.parent / 'regstate'
OUT = HERE / 'experiments'
EXPERIMENTS = HERE.parents[1]
CAT = ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat'
BASES = ['arm-c', 'tables-scavenge', 'ranges-predicates']


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write_json(path, value):
    with path.open('x') as stream:
        json.dump(value, stream, indent=2)
        stream.write('\n')


def run(argv, label, env=None):
    argv = list(map(str, argv))
    with (OUT / 'commands.jsonl').open('a') as stream:
        stream.write(json.dumps(dict(argv=argv, label=label)) + '\n')
    with (OUT / (label + '.log')).open('x') as log:
        result = subprocess.run(argv, cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, env=env)
    if result.returncode:
        print((OUT / (label + '.log')).read_text()[-2500:])
        raise RuntimeError(f'{label}: exit {result.returncode}')
    print(label + ': PASS', flush=True)


def binary(name):
    return SOURCE / 'bins' / name if name in BASES else OUT / 'bins' / name


def build(base, name, lines, change):
    assembly = OUT / (name + '.s')
    with assembly.open('x') as stream:
        stream.write('\n'.join(lines) + '\n')
    obj = assembly.with_suffix('.o')
    assert not obj.exists() and not binary(name).exists()
    run(['clang', '-c', assembly, '-o', obj], name + '-assemble')
    deps = EXPERIMENTS / 'target/release/deps'
    common = next(deps.glob('liblexer_common-*.rlib'))
    usage = SOURCE / 'usage.o'
    assert usage.is_file()
    argv = ['rustc', '--edition=2021', '-C', 'opt-level=3', '-C', 'target-cpu=native',
            '--extern', f'lexer_common={common}', '-L', f'dependency={deps}',
            '-C', f'link-arg={obj}', '-C', f'link-arg={usage}', '-C', 'link-arg=-lm',
            EXPERIMENTS / 'gap_driver.rs', '-o', binary(name)]
    if base != 'arm-c':
        argv += ['--cfg', 'gap_private']
    run(argv, name + '-link', env={**os.environ, 'GAP_BLOCKS': '0'})
    return dict(name=name, base=base, change=change, sha256=digest(binary(name)),
                sourceSha256=digest(assembly), inputSha256=digest(CAT))


def align():
    maps = json.loads((HERE / 'block-maps.json').read_text())
    results = []
    for base in BASES:
        blocks = maps[base]
        labels = {label: block for block in blocks for ins in block['instructions'] for label in ins['labels']}
        heads = set()
        for block in blocks:
            for ins in block['instructions']:
                op, *rest = ins['text'].split(None, 1)
                if not rest or not (op in ['b', 'cbz', 'cbnz', 'tbz', 'tbnz'] or op.startswith('b.')):
                    continue
                target = labels.get(rest[0].rsplit(',', 1)[-1].strip())
                if target and target['address'] <= block['address'] and target['visits'] >= 100000:
                    heads.add(target['id'])
        text = (SOURCE / ('gap-'+base+'.s')).read_text().splitlines()
        label_lines = {line.split(':', 1)[0].strip(): i for i, line in enumerate(text)
                       if re.match(r'^\s*[\w.]+:', line)}
        starts = {min(label_lines[l] for l in block['instructions'][0]['labels'])
                  for block in blocks if block['id'] in heads}
        for power in [4, 5, 6]:
            lines = []
            for i, line in enumerate(text):
                if i in starts:
                    lines.append(f'.p2align {power}')
                lines.append(line)
            results.append(build(base, base+'-align'+str(1 << power), lines,
                                 dict(alignment=1 << power, loopBlocks=sorted(heads))))
    write_json(OUT / 'alignment-images.json', results)


def identifier_layout():
    maps = json.loads((HERE / 'block-maps.json').read_text())
    results = []
    for base, classifier, increment, hyphen in [('tables-scavenge', 335, 345, 336),
                                               ('ranges-predicates', 333, 343, 334)]:
        blocks = {b['id']: b for b in maps[base]}
        c, inc, hyp = [blocks[x] for x in [classifier, increment, hyphen]]
        text = (SOURCE / ('gap-'+base+'.s')).read_text().splitlines()
        label_lines = {line[:-1]: i for i, line in enumerate(text) if re.fullmatch(r'[\w.]+:', line)}
        start = min(label_lines[l] for l in inc['instructions'][0]['labels'])
        stop = inc['instructions'][-1]['line'] + 1
        moved = text[start:stop]
        terminal = c['instructions'][-1]['line']
        assert text[terminal].startswith('b.ne '), text[terminal]
        target = hyp['instructions'][0]['labels'][-1]
        assert text[terminal].split()[1] in inc['instructions'][0]['labels']
        lines = []
        for i, line in enumerate(text):
            if start <= i < stop:
                continue
            if i == terminal:
                lines.append('b.eq ' + target)
                lines.extend(moved)
            else:
                lines.append(line)
        results.append(build(base, base+'-ident-layout', lines,
                             dict(classifier=classifier, increment=increment, hyphen=hyphen,
                                  operation='invert membership branch and move increment to fallthrough')))
    write_json(OUT / 'identifier-images.json', results)


def classifier():
    results = []
    for source in ['ranges-predicates', 'ranges-predicates-ident-layout']:
        base = 'ranges-predicates'
        path = SOURCE / ('gap-'+source+'.s') if source == base else OUT / (source+'.s')
        text = path.read_text().splitlines()
        instructions = [(i, line.strip()) for i, line in enumerate(text)
                        if re.match(r'^[a-z][a-z0-9.]*\s', line) or line.strip() in ['ret', 'nop']]
        changes = {}
        sites = []
        for j, (line, ins) in enumerate(instructions):
            match = re.fullmatch(r'orr (x\d+), (x\d+), #0x20', ins)
            if not match or j+10 >= len(instructions):
                continue
            tmp, char = match.groups()
            dst_match = re.fullmatch(r'cset (x\d+), ls', instructions[j+3][1])
            if not dst_match:
                continue
            dst = dst_match[1]
            expected = [f'orr {tmp}, {char}, #0x20', f'sub {tmp}, {tmp}, #0x61',
                f'cmp {tmp}, #0x19', f'cset {dst}, ls', f'sub {tmp}, {char}, #0x30',
                f'cmp {tmp}, #0x9', f'cset {tmp}, ls', f'orr {dst}, {dst}, {tmp}',
                f'cmp {char}, #0x5f', f'cset {tmp}, eq', f'orr {dst}, {dst}, {tmp}']
            if [ins for _, ins in instructions[j:j+11]] != expected:
                continue
            assert len({tmp, char, dst}) == 3
            body = [f'orr {tmp}, {char}, #0x20', f'sub {tmp}, {tmp}, #0x61',
                f'sub {dst}, {char}, #0x30', f'cmp {char}, #0x5f',
                f'ccmp {dst}, #10, #0, ne', f'ccmp {tmp}, #26, #0, hs', f'cset {dst}, lo',
                # The original temporary held the underscore predicate. Preserve it
                # even though the current classifier branch does not consume it.
                f'cmp {char}, #0x5f', f'cset {tmp}, eq']
            changes[line] = body
            for k, _ in instructions[j+1:j+11]:
                changes[k] = []
            sites.append(dict(line=line, character=char, temporary=tmp, result=dst))
        assert len(sites) == 2, sites
        lines = []
        for i, line in enumerate(text):
            lines.extend(changes.get(i, [line]))
        results.append(build(base, source+'-ccmp', lines,
                             dict(operation='two word classifiers use ccmp', sites=sites,
                                  source=source, preservesTemporary=True)))
    write_json(OUT / 'classifier-images.json', results)


def trace_layout():
    maps = json.loads((HERE / 'block-maps.json').read_text())
    results = []
    inverse = {'b.eq': 'b.ne', 'b.ne': 'b.eq', 'b.hs': 'b.lo', 'b.lo': 'b.hs',
               'b.hi': 'b.ls', 'b.ls': 'b.hi', 'b.ge': 'b.lt', 'b.lt': 'b.ge',
               'b.gt': 'b.le', 'b.le': 'b.gt', 'cbz': 'cbnz', 'cbnz': 'cbz',
               'tbz': 'tbnz', 'tbnz': 'tbz'}
    for base in ['tables-scavenge', 'ranges-predicates']:
        all_blocks = maps[base]
        blocks = [b for b in all_blocks if b['function'] == '_ir_lex_spans']
        labels = {l: b['id'] for b in blocks for ins in b['instructions'] for l in ins['labels']}
        outgoing = {b['id']: [] for b in blocks}
        incoming = {b['id']: [] for b in blocks}
        weights = {}
        for b in blocks:
            text = b['instructions'][-1]['text']
            op, *args = text.split(None, 1)
            assert op not in ['bl', 'blr', 'br']
            successors = []
            if op == 'b' or op in inverse:
                successors.append(labels[args[0].rsplit(',', 1)[-1].strip()])
            if op != 'b' and op != 'ret':
                successors.append(b['id']+1)
            for target in dict.fromkeys(successors):
                edge = (b['id'], target)
                outgoing[b['id']].append(edge)
                incoming[target].append(edge)
                weights[edge] = None
        changed = True
        while changed:
            changed = False
            for b in blocks:
                for edges in [outgoing[b['id']], incoming[b['id']] if b['id'] else []]:
                    unknown = [edge for edge in edges if weights[edge] is None]
                    if len(unknown) == 1:
                        value = b['visits'] - sum(weights[e] for e in edges if weights[e] is not None)
                        assert value >= 0, (b['id'], value)
                        weights[unknown[0]] = value
                        changed = True
        unresolved = sum(v is None for v in weights.values())
        for (source, target), value in list(weights.items()):
            if value is None:
                weights[(source, target)] = min(blocks[source]['visits'], blocks[target]['visits']) / 2
        chains = [[b['id']] for b in blocks]
        chain_of = {b['id']: chain for b, chain in zip(blocks, chains)}
        for (source, target), value in sorted(weights.items(), key=lambda x: -x[1]):
            if not value:
                continue
            left, right = chain_of[source], chain_of[target]
            if left is right or left[-1] != source or right[0] != target or right[0] == 0:
                continue
            left.extend(right)
            for node in right:
                chain_of[node] = left
            chains.remove(right)
        entry = chain_of[0]
        rest = sorted([c for c in chains if c is not entry],
                      key=lambda c: (-sum(blocks[n]['visits'] for n in c), c[0]))
        order = [n for c in [entry] + rest for n in c]
        assert len(order) == len(set(order)) == len(blocks) and order[0] == 0
        text = (SOURCE / ('gap-'+base+'.s')).read_text().splitlines()
        label_lines = {line[:-1]: i for i, line in enumerate(text) if re.fullmatch(r'[\w.]+:', line)}
        def start(b):
            return min(label_lines[l] for l in b['instructions'][0]['labels'])
        starts = {b['id']: start(b) for b in all_blocks}
        lines = text[:starts[0]]
        changes = dict(unresolvedEdgeWeights=unresolved, order=order,
                       removedStaticBranches=0, addedStaticBranches=0,
                       invertedStaticBranches=0, dynamicInstructionDelta=0)
        for j, node in enumerate(order):
            b = blocks[node]
            next_node = order[j+1] if j+1 < len(order) else None
            lines.append(f'Lpmu_layout_{node}:')
            chunk = text[starts[node]:starts[node+1]]
            last_line = b['instructions'][-1]['line'] - starts[node]
            ins = chunk[last_line]
            op, *args = ins.split(None, 1)
            if op == 'b':
                target = labels[args[0].strip()]
                if target == next_node:
                    chunk[last_line] = ''
                    changes['removedStaticBranches'] += 1
                    changes['dynamicInstructionDelta'] -= b['visits']
            elif op in inverse:
                target = labels[args[0].rsplit(',', 1)[-1].strip()]
                fallthrough = node+1
                if next_node == target:
                    operands = args[0].rsplit(',', 1)
                    operands[-1] = f'Lpmu_layout_{fallthrough}'
                    chunk[last_line] = inverse[op]+' '+','.join(operands)
                    changes['invertedStaticBranches'] += 1
                elif next_node != fallthrough:
                    chunk.insert(last_line+1, f'b Lpmu_layout_{fallthrough}')
                    changes['addedStaticBranches'] += 1
                    # Only the fallthrough execution reaches the inserted branch.
                    changes['dynamicInstructionDelta'] += weights[(node, fallthrough)]
            elif op != 'ret' and next_node != node+1:
                chunk.insert(last_line+1, f'b Lpmu_layout_{node+1}')
                changes['addedStaticBranches'] += 1
                changes['dynamicInstructionDelta'] += b['visits']
            lines.extend(chunk)
        lines.extend(text[starts[len(blocks)]:])
        results.append(build(base, base+'-trace-layout', lines, changes))
    write_json(OUT / 'trace-layout-images.json', results)


def rows():
    result = []
    for name in ['alignment-images.json', 'identifier-images.json', 'classifier-images.json', 'trace-layout-images.json']:
        if (OUT / name).exists():
            result.extend(json.loads((OUT / name).read_text()))
    return result


def verify(names, label):
    assert names
    original = json.loads((HERE / 'verification-commands.json').read_text())
    for source in original[:3]:
        argv = source['argv']
        options = argv[argv.index('--input'):] if '--input' in argv else []
        run(['node', ROOT / 'showcase/lexer/bench/same-spans.mjs', binary('arm-c'),
             *[binary(n) for n in names], *options], label + '-' + source['label'])
    for name in names:
        run([binary(name), '--goldens', ROOT / 'ladder/02-lexer/fixtures'], label+'-goldens-'+name)
    write_json(OUT / (label+'-checked.json'), {n: digest(binary(n)) for n in names})


def bench(names, label):
    checked = {}
    for path in OUT.glob('*-checked.json'):
        checked.update(json.loads(path.read_text()))
    for name in names:
        if name not in BASES:
            assert checked[name] == digest(binary(name)), name
    out = OUT / (label+'.jsonl')
    assert not out.exists() and not out.is_symlink(), out
    run(['node', ROOT / 'showcase/lexer/bench/run.mjs', *[binary(n) for n in names],
         '--input', CAT, '--rounds', '9', '--iters', '50', '--warmup', '5',
         '--unofficial', '--out', out], label)
    summarize(out)


def summarize(path):
    groups = {}
    for row in map(json.loads, path.read_text().splitlines()):
        assert 'error' not in row and row['official'] is False
        assert (row['bytes_consumed'], row['tokens'], row['refusals']) == (1451061, 259741, 0)
        groups.setdefault(Path(row['binary']).name, []).append(row['ns_median']/1e6)
    for name, values in groups.items():
        assert len(values) == 9
        print(name, f'{statistics.median(values):.5f}',f'[{min(values):.5f},{max(values):.5f}]',flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['align', 'identifier', 'classifier', 'layout', 'verify', 'bench', 'summary'])
    parser.add_argument('names', nargs='*')
    parser.add_argument('--label', default='experiment')
    args = parser.parse_args()
    OUT.mkdir(exist_ok=True)
    (OUT / 'bins').mkdir(exist_ok=True)
    if args.action == 'align':
        align()
    elif args.action == 'identifier':
        identifier_layout()
    elif args.action == 'classifier':
        classifier()
    elif args.action == 'layout':
        trace_layout()
    elif args.action == 'verify':
        verify(args.names or [r['name'] for r in rows()], args.label)
    elif args.action == 'bench':
        bench(args.names or BASES + [r['name'] for r in rows()], args.label)
    elif args.action == 'summary':
        summarize(OUT / (args.label+'.jsonl'))


if __name__ == '__main__':
    main()
