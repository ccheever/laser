#!/usr/bin/env python3
"""Unproved promotion/inlining ablations on V2RETUNE's canonical final stack.

@ref LLP 0002.003#118-s4-the-route — keep the pool; measure before proof work.
@ref LLP 0002.003.001#71-the-v2-retune — decision 16 separates prerequisites.
No accepted image, frozen IR, validator package or Lean source is written.
"""
import argparse
import json
import re
import shutil
import subprocess

import image
import instrument
import optimize
import parity
import parity_recipes as recipes
import parity_cache
import parity_schedule
import v2retune_recipes
import promote
import v2retune

HERE, ROOT, OLD = image.HERE, image.ROOT, image.RAW
SOURCE = OLD / 'v2retune'
RAW = OLD / 'v2promo'
CONTROLS = ['arm-c', 'v2', 'loop-cache', 'parity-loop-cache']
TIMED = ['arm-c', 'v2', 'loop-cache', 'cleanup', 'promote', 'inline', 'inline-trimmed',
         'combined', 'combined-state', 'call-homes', 'final-state', 'parity-loop-cache', 'parity-ranges']


def configure():
    parity.RAW = v2retune.RAW = RAW


def write(name, value):
    (RAW / name).write_text(json.dumps(value, indent=2)+'\n')


def init():
    (RAW / 'bins').mkdir(parents=True, exist_ok=True)
    for n in ['arm-b', *CONTROLS]:
        shutil.copy2(SOURCE / 'bins' / n, RAW / 'bins' / n)
        if n == 'arm-b':
            continue
        shutil.copy2(SOURCE / 'bins' / (n+'-count'), RAW / 'bins' / (n+'-count'))
        for suffix in ('.s', '-blocks.json', '-dynamic.json'):
            shutil.copy2(SOURCE / ('gap-'+n+suffix), RAW / ('gap-'+n+suffix))
    shutil.copy2(SOURCE / 'v2-frames.json', RAW / 'v2-frames.json')
    write('inputs.json', dict(start='2026-10-27T08:02:26Z', deadline='2026-10-27T13:02:26Z',
        head=subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip(),
        inputSha256=parity.digest(parity.CAT), inputBytes=parity.CAT.stat().st_size,
        framesSha256=parity.digest(RAW / 'v2-frames.json'),
        sourceAssemblySha256=parity.digest(SOURCE / 'gap-loop-cache.s')))
    (RAW / 'milestones.txt').write_text('2026-10-27T08:02:26Z START (date -u); hard stop 13:02:26Z\n')
    for n in ['v2', 'loop-cache']:
        v2retune.pool_check(n)
        v2retune.linked_check(n)


def load(name):
    m, code, fs = v2retune.load(name)
    frames = v2retune.frames()
    return m, code, [{**frames[f['name']], **f} for f in fs]


def promotion(source, name, all_homes=False):
    m, code, fs = load(source)
    if all_homes:
        import v2promo_alloc
        changes, stats = v2promo_alloc.allocate(code, fs, v2retune.frames())
    else:
        changes, stats = promote.allocate(code, fs)
    write(name+'-promotion.json', stats)
    with parity.raw_at(RAW):
        image.emit(m, code, fs, name+'-promoted', changes)
        m, code, fs = instrument.load_generated(name+'-promoted')
    original = dict(code)
    for _ in range(12):
        n = optimize.forward(code, fs)+optimize.dead(code)+optimize.branch_layout(code)
        recipes.cleanup(code, fs, True)
        if n == 0:
            break
    recipes.emit(name, code, original, m, fs)
    v2retune.pool_check(name)
    print({k:v for k,v in stats.items() if k != 'allocation'}, flush=True)


def inline(source, name, trimmed=False):
    """Clone exact machine bodies; preserve frame offsets and argument snapshots.

    The original protocol remains initially. Cleanup and a separate promotion
    row expose its cost without silently including an allocator in inline.
    """
    m, code, fs = load(source)
    by_start = {f['start']: f for f in fs}
    selected = {'emit', 'ident_end', 'punct'} | ({'trimmed_end'} if trimmed else set())
    changes = {}
    sites = []
    for caller in fs:
        if caller['name'] not in ('scan_line', 'lex_spans'):
            continue
        for pc in range(caller['start'], caller['end'], 4):
            if image.mnemonic(code[pc]) != 'bl':
                continue
            callee = by_start[image.target(pc, code[pc])]
            if callee['name'] not in selected:
                continue
            prefix = f'Lv2promo_{pc:x}_'
            body = []
            for q in range(callee['start'], callee['end'], 4):
                body.append(prefix+f'{q:x}:')
                text = code[q]
                pm = image.private_memory(text)
                if pm and pm[1] == 30 and pm[2] == callee['link']:
                    continue
                op = image.mnemonic(text)
                target = image.target(q, text)
                if op == 'ret':
                    text = f'b 0x{pc+4:x}'
                elif target is not None:
                    if callee['start'] <= target < callee['end'] and op != 'bl':
                        assert op != 'adr'
                        text = re.sub(r'0x[0-9a-f]+$', prefix+f'{target:x}', text)
                    elif op == 'adr':
                        # image.emit interprets inserted ADRs at the call PC.
                        text = re.sub(r'#-?\d+', f'#{target-pc}', text)
                body.append(text)
            changes[pc] = body
            sites.append(dict(caller=caller['name'], callee=callee['name'], pc=pc,
                              words=(callee['end']-callee['start'])//4))
    with parity.raw_at(RAW):
        image.emit(m, code, fs, name+'-cloned', changes)
        m, code, fs = instrument.load_generated(name+'-cloned')
    original = dict(code)
    for _ in range(12):
        n = optimize.forward(code, fs)+optimize.dead(code)+optimize.branch_layout(code)
        recipes.cleanup(code, fs, True)
        if n == 0:
            break
    recipes.emit(name, code, original, m, fs)
    write(name+'-inline.json', sites)
    v2retune.pool_check(name)
    print('inlined sites', sites, flush=True)


def inline_state_addresses(code, fs):
    """Resolve cloned emit pointers using this program's actual root aliases.

    This is the same instance assumption as PARITY's scanner-state row,
    extended to emit's cloned formal homes in root and scanner.
    """
    frames = v2retune.frames()
    root = {h['name'].split('.')[-1]: h['offset'] for h in frames['lex_spans']['homes']
            if h['name'].startswith('s@')}
    slots = {h['offset']: root[h['name'].split('.')[-1]]
             for name in ('scan_line', 'emit') for h in frames[name]['homes']
             if h['indirect'] and '.' in h['name']}
    blocks = image.blocks(code, fs)
    eligible = {start for start, end in blocks if any(
        f['name'] in ('scan_line', 'lex_spans') and f['start'] <= start < f['end'] for f in fs)}
    predecessors = {start: set() for start, _ in blocks}
    for start, end in blocks:
        for q in optimize.successors(end-4, code[end-4], code):
            if q in predecessors:
                predecessors[q].add(start)
    outputs = {start: None for start, _ in blocks}
    changes = {}
    def walk(start, end, facts, rewrite=False):
        facts = dict(facts)
        for pc in range(start, end, 4):
            text = code[pc]
            if image.mnemonic(text) == 'bl':
                facts.clear()
                continue
            pm = image.private_memory(text)
            indirect = re.fullmatch(r'(ldr|str) ([wx]\d+), \[x(\d+)\]', text)
            address = facts.get(int(indirect[3])) if indirect else None
            if rewrite and address and address[0] == 'pointer':
                reg = indirect[2].replace('w', 'x')
                changes[pc] = f'{indirect[1]} {reg}, [x6, #{address[1]}]'
            value = None
            move = re.fullmatch(r'mov x(\d+), (?:x(\d+)|#(0x[0-9a-f]+|\d+))', text)
            add = re.fullmatch(r'add x(\d+), x6, (?:x(\d+)|#(0x[0-9a-f]+|\d+))', text)
            if move:
                value = facts.get(int(move[2])) if move[2] else ('constant', int(move[3], 0))
            if add:
                off = facts.get(int(add[2])) if add[2] else ('constant', int(add[3], 0))
                if off and off[0] == 'constant' and off[1] in root.values():
                    value = ('pointer', off[1])
            if pm and pm[0] and pm[2] in slots:
                value = ('pointer', slots[pm[2]])
            for reg in optimize.effects(text)[1]-{32}:
                facts.pop(reg, None)
            if value:
                dst = pm[1] if pm and pm[0] else int((move or add)[1])
                facts[dst] = value
        return facts
    for _ in range(len(blocks)+1):
        changed = False
        for start, end in blocks:
            if start not in eligible:
                outputs[start] = {}
                continue
            incoming = [outputs[p] for p in predecessors[start] if outputs[p] is not None]
            facts = dict(incoming[0]) if incoming else {}
            for other in incoming[1:]:
                facts = {r: v for r, v in facts.items() if other.get(r) == v}
            new = walk(start, end, facts)
            if new != outputs[start]:
                outputs[start] = new
                changed = True
        if not changed:
            break
    for start, end in blocks:
        if start not in eligible:
            continue
        incoming = [outputs[p] for p in predecessors[start] if outputs[p] is not None]
        facts = dict(incoming[0]) if incoming else {}
        for other in incoming[1:]:
            facts = {r: v for r, v in facts.items() if other.get(r) == v}
        walk(start, end, facts, True)
    code.update(changes)
    return len(changes)


def retune(source, name, aliases=False):
    m, code, fs = load(source)
    original = dict(code)
    stats = []
    for _ in range(6):
        row = dict(aliases=inline_state_addresses(code, fs) if aliases else 0,
                   indexed=v2retune_recipes.indexed_addresses(code, fs),
                   forward=optimize.forward(code, fs),
                   flags=recipes.flag_branches(code, fs),
                   immediates=recipes.immediate_operands(code, fs))
        recipes.cleanup(code, fs, True)
        optimize.branch_layout(code)
        stats.append(row)
        if not any(row.values()):
            break
    local = name+'-local'
    recipes.emit(local, code, original, m, fs)
    parity_cache.build(local, name+'-state', frames=v2retune.frames(), functions=v2retune.frames().keys())
    parity_schedule.hoist(name+'-state', name, frames=v2retune.frames())
    write(name+'-recipes.json', stats)
    v2retune.pool_check(name)
    print('new recipe sites', stats, flush=True)


def cleanup_only(source, name):
    m, code, fs = load(source)
    original = dict(code)
    for _ in range(12):
        n = optimize.forward(code, fs)+optimize.dead(code)+optimize.branch_layout(code)
        recipes.cleanup(code, fs, True)
        if n == 0:
            break
    recipes.emit(name, code, original, m, fs)
    v2retune.pool_check(name)


def main():
    configure()
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['init', 'promote', 'call-homes', 'cleanup', 'tables',
        'retune', 'retune-aliases', 'manifest', 'summary', 'inline', 'inline-trimmed',
        'build', 'verify', 'count', 'bench', 'stamp', 'cycles'])
    p.add_argument('names', nargs='*')
    p.add_argument('--session', type=int, default=1)
    p.add_argument('--label', default='table')
    a = p.parse_args()
    if a.action == 'init': init()
    elif a.action in ('promote', 'call-homes'): promotion(*a.names, all_homes=a.action == 'call-homes')
    elif a.action == 'manifest':
        v2retune.TIMED = TIMED
        v2retune.manifest()
    elif a.action == 'summary':
        import v2promo_summary
        v2promo_summary.main()
    elif a.action == 'cleanup': cleanup_only(*a.names)
    elif a.action == 'tables':
        import v2promo_tables
        v2promo_tables.build()
    elif a.action in ('retune', 'retune-aliases'): retune(*a.names, aliases=a.action == 'retune-aliases')
    elif a.action.startswith('inline'): inline(*a.names, trimmed=a.action == 'inline-trimmed')
    elif a.action == 'build': v2retune.build(a.names)
    elif a.action == 'verify': parity.verify(a.names)
    elif a.action == 'count':
        for n in a.names: parity.count(n)
    elif a.action == 'bench': parity.bench(a.names, a.session, a.label)
    elif a.action == 'stamp': parity.stamp(' '.join(a.names))
    elif a.action == 'cycles': parity.cycles(a.names, a.session)


if __name__ == '__main__':
    main()
