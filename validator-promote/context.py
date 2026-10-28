#!/usr/bin/env python3
"""Propose call-context demand facts; never alter the executable or allocator.

@ref LLP 0002.003#118-s4-the-route — match returns to their actual call sites when validating live placement.
"""
import collections
import json
from pathlib import Path

RAW = Path(__file__).resolve().parent / 'raw/promote'


def export():
    source = json.loads((RAW / 'certificate.json').read_text())
    refined = json.loads((RAW / 'refined.json').read_text())
    nodes = {4*row['index']: row for row in refined['rows']}
    original = {row['pc']: row for row in source['nodes']}
    functions = {f['start']: f for f in source['functions']}
    allocation = {100000+int(offset): reg for offset, reg in source['allocation'].items()}
    taken = {100000+offset for offset in refined['taken']}
    contexts, expanded = [], {}

    def instantiate(start, stack, continuation=None):
        ident = len(contexts)
        function = functions[start]
        contexts.append(dict(id=ident, function=start, stack=stack, continuation=continuation))
        for pc in range(start, function['end'], 4):
            node = nodes[pc]
            successors = [(ident,4*next) for next in node['successors']]
            if node['mode'] == 'call':
                target = int(original[pc]['text'].split()[1],0)
                assert target not in [contexts[c]['function'] for c,_ in stack]
                child = instantiate(target, stack+[(ident,pc)], (ident,pc+4))
                successors = [(child,target)]
            elif node['mode'] == 'return':
                successors = [continuation] if continuation else []
            expanded[ident,pc] = dict(node, successors=successors)
        return ident

    instantiate(0, [])
    live = {key:set() for key in expanded}
    changed, iterations = True, 0
    while changed:
        changed = False
        iterations += 1
        for key,node in reversed(expanded.items()):
            out = set().union(*(live[next] for next in node['successors'])) if node['successors'] else set()
            if key[0] == 0 and node['mode'] == 'return':
                out |= {0,1,2,6,*range(19,29)}
            defs = set(node['definitions'])
            demand = bool(out & defs)
            # Restore the full, not already demand-pruned, original effects.
            old = original[key[1]]
            physical = {v for v in old['uses'] if v<100000 and v!=30}
            if node['mode'] == 'private-load':
                import re
                off = int(re.search(r'#(0x[0-9a-f]+|\d+)', old['text'])[1],0) if '#' in old['text'] else 0
                uses = {6} | ({100000+off} if demand else set())
            elif node['mode'] == 'private-store':
                uses = {6} | (physical-{6} if demand else set())
            elif node['mode'] == 'load':
                uses = physical | (taken if demand and old['text'].startswith('ldr x') else set())
            elif node['mode'] == 'pure':
                uses = physical if demand else set()
            else:
                uses = set(node['uses'])
            before = uses | (out-defs)
            if before != live[key]:
                live[key] = before
                changed = True
            node['neededUses'], node['out'] = uses,out

    def place(loc, function):
        if loc not in allocation:return loc
        return allocation[loc] if function['frame'] <= loc-100000 < function['frame']+function['bytes'] else loc

    failures=[]
    for key,node in expanded.items():
        function=functions[contexts[key[0]]['function']]
        if node['mode'] not in ('call','return','link'):
            for destination in node['definitions']:
                for other in node['out']-{destination}:
                    if place(destination,function) == place(other,function):
                        failures.append(dict(context=key[0],pc=key[1],destination=destination,other=other))
    entries=[]
    for context in contexts:
        function=functions[context['function']]
        values=live[context['id'],function['start']]
        entries.append(dict(id=context['id'],name=function['name'],physical=sorted(v for v in values if v<100000),
            activePromoted=sorted(v for v in values if v in allocation and place(v,function)<100000)))
    rows=[dict(context=key[0],index=key[1]//4,mode=node['mode'],live=sorted(live[key]),out=sorted(node['out']),
        uses=sorted(node['neededUses']),definitions=node['definitions'],successors=[[s[0],s[1]//4] for s in node['successors']]) for key,node in sorted(expanded.items())]
    (RAW/'context.json').write_text(json.dumps(dict(contexts=contexts,rows=rows,failures=failures),indent=2)+'\n')
    summary=dict(contexts=len(contexts),rows=len(rows),iterations=iterations,maximumLive=max(map(len,live.values())),
        entries=entries,failures=len(failures),failurePairs=sorted(set((f['destination'],f['other']) for f in failures)))
    (RAW/'context-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
    print(json.dumps(summary,indent=2))


if __name__=='__main__':export()
