#!/usr/bin/env python3
"""Propose return-matched demand and block boundaries for the pinned cleanup.

@ref LLP 0002.003#34-producers — proof-only proposals; no new executable search.
"""
import collections
import importlib.util
import json
import hashlib
import re
from pathlib import Path
import sys

PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parent
RAW = PACKAGE / 'raw/clean'
sys.path.insert(0, str(ROOT / 'showcase/lexer/arm-d/experiments'))
import image
import optimize


def export():
    certificate = json.loads((RAW / 'certificate.json').read_text())
    rows = certificate['rows']
    code = {4*r['index']: r['source'] for r in rows}
    functions = json.loads((RAW / 'functions.json').read_text())
    by_start = {f['start']//4: f for f in functions}
    taken = json.loads((ROOT / 'validator-promote/raw/promote/refined.json').read_text())['taken']
    links = {f['link'] for f in json.loads((ROOT / 'validator-promote/raw/promote/certificate.json').read_text())['functions']}
    basic_blocks = image.blocks({4*r['index']: r['target'] for r in rows}, functions)
    contexts, graph = [], {}

    def instantiate(entry, parent=None, stack=()):
        assert entry not in stack
        context = len(contexts)
        fn = by_start[entry]
        start, stop = fn['start']//4, fn['end']//4
        contexts.append(dict(id=context, entry=start, stop=stop, parent=parent, first=0))
        for index in range(start, stop):
            text = rows[index]['source']
            op = image.mnemonic(text)
            if op == 'bl':
                child = instantiate(image.target(4*index, text)//4, [context,index], stack+(entry,))
                successors = [[child,contexts[child]['entry']]]
            elif op == 'ret':
                successors = [[parent[0],parent[1]+1]] if parent else []
            elif op == 'cbz' and not rows[index]['width']:
                successors = [[context,index+1]]
            else:
                successors = [[context,pc//4] for pc in optimize.successors(4*index,text,code)]
            uses, defs = optimize.effects(text)
            uses.discard(30)
            defs.discard(30)
            memory = image.private_memory(text)
            if op in ('bl','ret'):
                mode, uses, defs = op, {6}, set()
            elif memory:
                load, reg, offset, size = memory
                assert size == 8
                if reg == 30:
                    mode, uses, defs = 'link', {6}, set()
                else:
                    slot = 100000+offset
                    mode = 'private-load' if load else 'private-store'
                    uses, defs = {6}, {reg} if load else {slot}
            elif op.startswith('ldr'):
                mode = 'load'
            elif op.startswith('str'):
                mode = 'store'
            elif op.startswith(('b','cb','tb')):
                mode = 'branch'
            elif op == 'adr':
                mode = 'adr'
            else:
                mode = 'pure'
            graph[context,index] = dict(context=context,index=index,mode=mode,
                successors=successors,rawUses=sorted(uses),definitions=sorted(defs))
        return context

    instantiate(0)
    live = {key:set() for key in graph}
    iteration = 0
    changed = True
    while changed:
        iteration += 1
        changed = False
        for key,row in reversed(sorted(graph.items())):
            out = set().union(*(live[tuple(n)] for n in row['successors'])) if row['successors'] else set()
            if row['mode'] == 'ret' and row['context'] == 0:
                out.update({0,1,2,6,*range(19,29)})
            definitions = set(row['definitions'])
            demanded = bool(out & definitions)
            text = rows[row['index']]['source']
            uses = set(row['rawUses'])
            if row['mode'] == 'private-load':
                load, reg, offset, size = image.private_memory(text)
                if demanded:
                    uses.add(100000+offset)
            elif row['mode'] == 'private-store':
                load, reg, offset, size = image.private_memory(text)
                if demanded:
                    uses.add(reg)
            elif row['mode'] == 'pure':
                uses = uses if demanded else set()
            elif row['mode'] == 'load':
                # Unknown word reads can access address-taken private cells.
                if demanded and text.startswith('ldr x'):
                    uses.update(100000+off for off in taken)
            before = uses | (out-definitions)
            if before != live[key]:
                live[key] = before
                changed = True
            row.update(live=sorted(before), out=sorted(out), uses=sorted(uses))
    numbered, blocks = [], []
    for context in contexts:
        context['first'] = len(numbered)
        for index in range(context['entry'],context['stop']):
            numbered.append(graph[context['id'],index])
        for start,stop in basic_blocks:
            if context['entry'] <= start//4 < context['stop']:
                first, end = start//4, stop//4
                blocks.append(dict(context=context['id'], start=first, stop=end,
                    live=graph[context['id'],first]['live'],
                    out=graph[context['id'],end-1]['out']))
    output = dict(contexts=contexts, rows=numbered, blocks=blocks, taken=taken, links=sorted(links), iterations=iteration)
    (RAW / 'analysis.json').write_text(json.dumps(output,indent=2)+'\n')
    summary = dict(contexts=len(contexts),rows=len(numbered),blocks=len(blocks),
        iterations=iteration, maximumLive=max(map(len,live.values())),
        rootLive=numbered[0]['live'], privateLocations=len(set(q for row in numbered for q in row['live'] if q>=100000)))
    (RAW / 'analysis-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
    pin = hashlib.sha256((RAW / 'analysis.json').read_bytes()).hexdigest()
    for name in (() if '--inputs-only' in sys.argv else ('BlockData', 'Demand')):
        source = PACKAGE / 'SClean' / (name+'.lean')
        if source.exists():
            text = re.sub(r'\n-- Analysis proposal SHA-256: [0-9a-f]+\n?', '\n', source.read_text())
            source.write_text(text.rstrip()+'\n\n-- Analysis proposal SHA-256: '+pin+'\n')
    print(json.dumps(summary))


if __name__ == '__main__':
    export()
