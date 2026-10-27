#!/usr/bin/env python3
"""Unproved loop-invariant descriptor/pool caching and block load scheduling.

@ref LLP 0002.003#118-s4-the-route — measure shared addresses across loop backedges.
Only single-entry loops and the existing private descriptors/pools are cached.
"""
import argparse
import collections
import json
import re

import image
import instrument
import optimize
import parity
import parity_recipes as recipes


def hoist(source, name, frames=None):
    with parity.raw_at(parity.RAW):
        m, original, fs = instrument.load_generated('gap-'+source)
    if frames is None:
        frames = {f['name']: f for f in json.loads((parity.OLD / 'shape-all-base.json').read_text())['frames']}
    code = dict(original)
    live, _ = optimize.liveness(code)
    changes = {pc: [text] for pc, text in code.items()}
    backedges = collections.defaultdict(list)
    for pc, text in code.items():
        op = image.mnemonic(text)
        if op == 'b' or op.startswith(('b.', 'cb', 'tb')):
            target = image.target(pc, text)
            if target is not None and target <= pc:
                backedges[target].append(pc)
    summaries = []
    claimed = set()
    # Inner loops get the spare registers before wider loops are considered.
    for header, backs in sorted(backedges.items(), key=lambda x: max(x[1])-x[0]):
        end = max(backs)+4
        pcs = set(range(header, end, 4))
        if pcs & claimed:
            continue
        f = next(f for f in fs if f['start'] <= header < f['end'])
        if end > f['end']:
            continue
        # All external edges enter the preheader, including fallthrough.
        if any(q in pcs-{header} for p, t in code.items() if p not in pcs
               for q in optimize.successors(p, t, code)):
            continue
        data = frames[f['name']]
        descriptors = set(range(data['frame']+8*len(data['homes']),
                               min(data['results'] or data['temporaries']), 8))
        candidates = collections.defaultdict(list)
        for pc in sorted(pcs):
            pm = image.private_memory(code[pc])
            if pm and pm[0] and pm[3] == 8 and pm[2] in descriptors:
                candidates[('descriptor', pm[2])].append((pc, pm[1]))
            if image.mnemonic(code[pc]) == 'adr':
                reg = int(re.match(r'adr x(\d+)', code[pc])[1])
                candidates[('pool', image.target(pc, code[pc]))].append((pc, reg))
        hoisted = []
        for key, sites in candidates.items():
            if key[0] == 'descriptor' and any(
                    (image.private_memory(code[p]) and not image.private_memory(code[p])[0]
                     and image.private_memory(code[p])[2] == key[1]) for p in pcs):
                continue
            calls = [p for p in sorted(pcs) if image.mnemonic(code[p]) == 'bl']
            regs = {r for _, r in sites}
            own = next(iter(regs)) if len(regs) == 1 else None
            if (own is not None and not calls and own not in live[header]
                    and all(own not in optimize.effects(code[p])[1] for p in pcs-{q for q, _ in sites})):
                cached = own
            else:
                used = set().union(*(optimize.registers(code[p]) for p in pcs)) | live[header]
                cached = next((r for r in [17, 16, 5, 8, 7, 2, 3, 4]+list(range(9, 16))+list(range(19, 29))
                               if r not in used), None)
            if cached is None:
                continue
            def recipe(pc):
                if key[0] == 'descriptor':
                    return f'ldr x{cached}, [x6, #{key[1]}]'
                return f'adr x{cached}, #{key[1]-pc}'
            hoisted.append(recipe(header))
            for pc, reg in sites:
                changes[pc] = [] if reg == cached else [f'mov x{reg}, x{cached}']
            for pc in calls:
                changes[pc].append(recipe(pc))
            summaries.append(dict(function=f['name'], header=header, end=end,
                                  kind=key[0], value=key[1], register=cached,
                                  sites=len(sites), call_reloads=len(calls)))
            # One register per loop keeps this bounded experiment simple.
            break
        if hoisted:
            label = f'Lparity_loop_{header:x}'
            changes[header] = hoisted+[label+':']+changes[header]
            for pc in backs:
                changes[pc] = [re.sub(r'0x[0-9a-f]+$', label, t) for t in changes[pc]]
            claimed.update(pcs)
    with parity.raw_at(parity.RAW):
        image.emit(m, original, fs, name+'-hoist-source', changes)
        m2, code2, fs2 = instrument.load_generated(name+'-hoist-source')
    before = dict(code2)
    recipes.cleanup(code2, fs2, True)
    recipes.emit(name, code2, before, m2, fs2)
    (parity.RAW / (name+'-hoists.json')).write_text(json.dumps(summaries, indent=2)+'\n')
    print(summaries)


def schedule(source, name):
    with parity.raw_at(parity.RAW):
        m, original, fs = instrument.load_generated('gap-'+source)
    code = dict(original)
    moved = 0
    for start, end in image.blocks(code, fs):
        pcs = list(range(start, end, 4))
        # Schedule loads before independent ALU operations. Memory order and
        # control order are retained; RAW/WAR/WAW and NZCV dependencies bind.
        for i in range(1, len(pcs)):
            pc = pcs[i]
            if not code[pc].startswith(('ldr ', 'ldrb ')):
                continue
            uses, defs = optimize.effects(code[pc])
            j = i
            while j > 0:
                previous = code[pcs[j-1]]
                if image.mnemonic(previous).startswith(('ldr', 'str', 'b', 'cb', 'tb', 'adr')) or previous == 'ret':
                    break
                pu, pd = optimize.effects(previous)
                if defs & (pu | pd) or uses & pd:
                    break
                code[pcs[j]], code[pcs[j-1]] = previous, code[pcs[j]]
                moved += 1
                j -= 1
    recipes.emit(name, code, original, m, fs)
    print('load swaps', moved)


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['hoist', 'schedule'])
    p.add_argument('source')
    p.add_argument('name')
    a = p.parse_args()
    {'hoist': hoist, 'schedule': schedule}[a.action](a.source, a.name)
