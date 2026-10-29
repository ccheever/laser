#!/usr/bin/env python3
"""Table-free, post-clean ablations; every candidate is checked before timing.

@ref LLP 0002.003#34-producers — untrusted proposals, never proof evidence.
@ref LLP 0002.003#36-benchmark-discipline — development inputs only.
"""
import argparse
import importlib.util
import json
import re
from pathlib import Path
import shutil
import statistics
import struct
import sys

PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parent
RAW = PACKAGE / 'raw/tune'
PIN = '99cc5f2fad17ba8488425cc67f86d6d5e122e7917616ba141c6cd6751f43ce2c'


def configure():
    spec = importlib.util.spec_from_file_location('inline_screen', ROOT / 'validator-inline/screen.py')
    common = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(common)
    common.RAW = common.image.RAW = common.shape.RAW = RAW
    # Fail even if an imported helper were accidentally changed to invoke layout.
    def forbidden(*_args, **_kwargs):
        raise RuntimeError('deferred block layout is forbidden')
    setattr(common.optimize, 'branch_'+'layout', forbidden)
    original_bind = common.bind_image
    def bind(name):
        if name != 'tuned':
            return original_bind(name)
        m, _, _ = common.instrument.load_generated(name)
        data = common.instrument.object_text(RAW / (name+'-count-source.o'))
        assert len(data) == 24420
        assert data[24108:] == (RAW / 'clean.bin').read_bytes()[24108:]
        assert data[4*m['codeWords']:24108] == bytes(24108-4*m['codeWords'])
        (RAW / (name+'.bin')).write_bytes(data)
        common.write(name+'-image.json',dict(codeWords=m['codeWords'],words=len(data)//4,
            imageSha256=common.digest(RAW / (name+'.bin')),poolBytes=309,paddingBytes=3,
            gapWords=6027-m['codeWords']))
    common.bind_image = bind
    return common


def schedule(code, fs, common):
    moved = 0
    for start, end in common.image.blocks(code, fs):
        pcs = list(range(start, end, 4))
        for i in range(1, len(pcs)):
            if not code[pcs[i]].startswith(('ldr ', 'ldrb ')):
                continue
            uses, defs = common.optimize.effects(code[pcs[i]])
            j = i
            while j:
                previous = code[pcs[j-1]]
                if common.image.mnemonic(previous).startswith(('ldr', 'str', 'b', 'cb', 'tb', 'adr')) or previous == 'ret':
                    break
                pu, pd = common.optimize.effects(previous)
                if defs & (pu | pd) or uses & pd:
                    break
                code[pcs[j]], code[pcs[j-1]] = previous, code[pcs[j]]
                moved += 1
                j -= 1
    return moved


def route_results(code, fs, common):
    """Route explicit producers only; MOVK implicitly reads its destination."""
    live, succ = common.optimize.liveness(code)
    count = 0
    protected = {6,18,29,30}
    for start,end in common.image.blocks(code,fs):
        for pc in range(start,end,4):
            move = re.fullmatch(r'mov x(\d+), x(\d+)',code[pc])
            if not move:
                continue
            dst,src = map(int,move.groups())
            if dst == src or {dst,src} & protected:
                continue
            after = set().union(*(live.get(q,set()) for q in succ[pc]))
            if src in after:
                continue
            for producer in range(pc-4,start-1,-4):
                uses,defs = common.optimize.effects(code[producer])
                if dst in uses | defs:
                    break
                if src not in defs:
                    continue
                if common.image.mnemonic(code[producer]) == 'movk':
                    break
                first = re.match(r'(\S+ [wx])'+str(src)+r'\b',code[producer])
                if first and common.image.mnemonic(code[producer]) != 'bl':
                    code[producer] = code[producer][:first.start(0)]+first[1]+str(dst)+code[producer][first.end():]
                    for q in range(producer+4,pc,4):
                        code[q] = re.sub(r'\b([wx])'+str(src)+r'\b',lambda m:m[1]+str(dst),code[q])
                    code[pc] = ''
                    count += 1
                break
    return count


def newline(code, fs, common):
    sites = [p for p,t in code.items() if t == 'cmp x13, x9' and code.get(p+4) == 'cset x0, lo'
             and code.get(p+8) == 'mov x3, x0']
    assert len(sites) == 1, sites
    start = sites[0]
    end = start+88
    expected = ['cmp x13, x9','cset x0, lo','mov x3, x0','cmp x13, x9','cset x0, lo',
        f'cbz x0, 0x{start+68:x}','lsr x0, x13, #0','ldr x1, [x6, #0x4ca0]',
        'add x0, x1, x0','ldrb w0, [x0]','mov x3, x0','cmp x3, #0xa','cset x0, eq',
        'mov x1, #0x1','eor x0, x0, x1','mov x3, x0',f'b 0x{start+68:x}',
        'mov x0, x3',f'cbz x0, 0x{end:x}','add x0, x13, #0x1','mov x13, x0',f'b 0x{start:x}']
    assert [code[p] for p in range(start,end,4)] == expected
    live,_ = common.optimize.liveness(code)
    assert not ({0,1,2,3,4,32} & live[end]), live[end]
    replacement = ['cmp x13, x9',f'b.hs 0x{end:x}','ldr x1, [x6, #0x4ca0]',
        'ldrb w0, [x1, x13]','cmp x0, #10',f'b.eq 0x{end:x}',
        'add x13, x13, #1',f'b 0x{start:x}']
    for p in range(start,end,4):
        code[p] = replacement[(p-start)//4] if p < start+4*len(replacement) else ''
    return len(expected)-len(replacement)


def transform(common, source, name, steps):
    import gap_recipes
    import parity_recipes as recipes
    import v2retune_recipes as port
    import v2promo_alloc
    m, original, fs = common.load(source)
    code = dict(original)
    stats = []
    if steps == ['caller']:
        frames = {f['name']: f for f in common.metadata(source)['frames']}
        changes, allocation = v2promo_alloc.allocate(code, fs, frames)
        common.image.emit(m, original, fs, name+'-allocated', changes)
        m, code, positions = common.instrument.load_generated(name+'-allocated')
        original = dict(code)
        fs = [{**frames[f['name']], **f} for f in positions]
        stats.append(dict(allocation=allocation))
        steps = ['routing']
    if 'newline' in steps:
        stats.append(dict(newline=newline(code,fs,common)))
        steps = [s for s in steps if s != 'newline']
    for iteration in range(6):
        row = {}
        for step in steps:
            if step == 'routing':
                row[step] = gap_recipes.route(code, fs)+route_results(code, fs, common)
            elif step == 'addresses':
                row[step] = port.indexed_addresses(code, fs)
            elif step == 'flags':
                row[step] = recipes.flag_branches(code, fs)
            elif step == 'immediates':
                row[step] = recipes.immediate_operands(code, fs)
            elif step == 'schedule':
                row[step] = schedule(code, fs, common)
            else:
                raise ValueError(step)
        if steps != ['schedule']:
            row['dead'] = common.optimize.dead(code)
        stats.append(row)
        if not any(row.values()):
            break
    common.image.emit(m, original, fs, name,
        {pc: [t] if t else [] for pc, t in code.items() if t != original[pc]})
    if name == 'tuned':
        path = RAW / (name+'.s')
        content = path.read_text()
        gap = 4*(6027-sum(bool(t) for t in code.values()))
        content = content.replace('_experiment_code_end:\n', f'_experiment_code_end:\n.space {gap}, 0\n')
        path.write_text(content)
    common.write(name+'.json', common.metadata(source))
    common.write(name+'-steps.json', stats)
    point = 0
    rows = []
    for pc,text in code.items():
        rows.append(dict(index=pc//4, point=point, kept=bool(text), source=original[pc], target=text))
        point += bool(text)
    common.write(name+'-map.json', dict(points=[r['point'] for r in rows]+[point], widths=[r['kept'] for r in rows], rows=rows))
    print(name, sum(bool(t) for t in code.values()), stats[-1], flush=True)


def prepare(common, inputs_only=False):
    RAW.mkdir(parents=True, exist_ok=True)
    if not inputs_only:
        (RAW / 'bins').mkdir(exist_ok=True)
        common.stamp('PREPARE; lane start 2026-10-29T01:28:12Z; eight-hour stop 09:28:12Z')
    base = ROOT / 'validator-clean/raw/clean'
    assert common.digest(base / 'promotion-clean.bin') == PIN
    for suffix in ('.s', '.json', '.bin', '-image.json'):
        shutil.copy2(base / ('promotion-clean'+suffix), RAW / ('clean'+suffix))
    if inputs_only:
        return
    # Historical endpoints are controls only. Their producers are not executed.
    endpoint = ROOT.parent / 'sc-s4v2fin/showcase/lexer/arm-d/experiments/raw/v2promo'
    for name in ('arm-c', 'final-state', 'parity-ranges'):
        for suffix in ('', '-count'):
            shutil.copy2(endpoint / 'bins' / (name+suffix), RAW / 'bins' / (name+suffix))
    standalone = ['routing', 'addresses', 'flags', 'immediates', 'schedule', 'caller']
    names = ['clean']
    for step in standalone:
        name = 'only-'+step
        transform(common, 'clean', name, [step])
        names.append(name)
    source = 'clean'
    for step in standalone[:-1]:
        name = 'stack-'+step
        transform(common, source, name, [step])
        names.append(name)
        source = name
    transform(common, source, 'stack-caller', ['caller'])
    names.append('stack-caller')
    common.write('candidates.json', names)
    common.stamp('M0 CANDIDATES')


def verify(common, names):
    checked_names = ['arm-c', *[n for n in names if n != 'arm-c']]
    binaries = [RAW/'bins'/n for n in checked_names]
    comparator = ROOT/'showcase/lexer/bench/same-spans.mjs'
    common.run(['node',comparator,*binaries],'direct-dev')
    common.run(['node',comparator,*binaries,'--input',common.CAT],'direct-cat')
    fixtures = sorted((ROOT/'ladder/02-lexer/fixtures').rglob('*.exact'))
    assert len(fixtures) == 32
    common.run(['node',comparator,*binaries,*[arg for file in fixtures for arg in ['--input',file]]],
        'direct-golden-spans')
    for name,binary in zip(checked_names,binaries):
        if name != 'arm-c':
            common.run([binary,'--goldens',ROOT/'ladder/02-lexer/fixtures'],'direct-goldens-'+name)

    checked = RAW / 'checked.json'
    values = json.loads(checked.read_text()) if checked.exists() else {}
    values.update({n: common.digest(RAW / 'bins' / n) for n in checked_names})
    common.write('checked.json', values)
    common.stamp('M0 EQUALITY: '+str(len(checked_names))+' binaries')


def summary(common, label='timing'):
    output = []
    for session in (1, 2):
        rows = [json.loads(s) for s in (RAW / f'{label}-{session}.jsonl').read_text().splitlines()]
        groups = {}
        for row in rows:
            assert not row['official'] and 'error' not in row
            assert (row['bytes_consumed'], row['tokens'], row['refusals']) == (1451061,259741,0)
            common.checked(Path(row['binary']).name)
            groups.setdefault(Path(row['binary']).name, []).append(row['ns_median']/1e6)
        assert all(len(xs) == 9 for xs in groups.values())
        medians = {n: statistics.median(xs) for n,xs in groups.items()}
        result = {n: dict(ms=t, overC=t/medians['arm-c'], savedC=(medians['clean']-t)/medians['arm-c'])
                  for n,t in medians.items()}
        output.append(dict(session=session, rows=len(rows), times=result))
    common.write(label+'-results.json', output)
    for n in output[0]['times']:
        print(n, *[f"{s['times'][n]['ms']:.5f} ms {s['times'][n]['overC']:.4f}x" for s in output])


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['prepare','build','verify','count','bench','summary','manifest','transform'])
    p.add_argument('names', nargs='*')
    p.add_argument('--session', type=int, choices=[1,2], default=1)
    p.add_argument('--label', default='timing')
    p.add_argument('--inputs-only', action='store_true',
        help='prepare only source inputs, or build image bytes without benchmark executables')
    a = p.parse_args()
    if a.inputs_only and a.action not in ('prepare', 'build'):
        p.error('--inputs-only requires prepare or build')
    common = configure()
    if a.action == 'prepare':
        prepare(common, a.inputs_only)
    elif a.action == 'transform':
        transform(common, a.names[0], a.names[1], a.names[2:])
    elif a.action == 'summary':
        summary(common,a.label)
    else:
        names = a.names or common.metadata('candidates')
        if a.action == 'build' and a.inputs_only:
            for name in names:
                common.bind_image(name)
        elif a.action == 'bench':
            if a.label == 'timing':
                common.bench(names, a.session)
            else:
                out = RAW / f'{a.label}-{a.session}.jsonl'
                assert not out.exists()
                order = names if a.session == 1 else names[::-1]
                common.run(['node',ROOT/'showcase/lexer/bench/run.mjs',*[common.checked(n) for n in order],
                    '--input',common.CAT,'--rounds',9,'--iters',50,'--warmup',5,'--unofficial','--out',out],
                    f'{a.label}-{a.session}')
                common.stamp(f'M0 {a.label} SESSION {a.session}')
        elif a.action == 'verify':
            verify(common, names)
        else:
            getattr(common,a.action)(names)


if __name__ == '__main__':
    main()
