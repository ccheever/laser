#!/usr/bin/env python3
"""Propose Boolean/current-NZCV invariants; Lean checks all incoming edges.

@ref LLP 0002.003#34-producers — these guesses are not semantic premises.
"""
import re

CONDITIONS = dict(eq=0,ne=1,hs=2,lo=3,mi=4,pl=5,vs=6,vc=7,hi=8,ls=9,ge=10,lt=11,gt=12,le=13,al=14,nv=15)


def propose(source, target, blocks, common):
    owners = {pc:i for i,(a,b) in enumerate(blocks) for pc in range(a,b,4)}
    predecessors = [[] for _ in blocks]
    for i,(a,b) in enumerate(blocks):
        for q in common.optimize.successors(b-4,source[b-4],source):
            if q in owners:
                predecessors[owners[q]].append(i)
    outputs = [None for _ in blocks]

    def incoming(i):
        known = [outputs[p] for p in predecessors[i] if outputs[p] is not None]
        if not known:
            return ({},i == 0)
        facts = dict(known[0][0])
        for other,_ in known[1:]:
            facts = {r:c for r,c in facts.items() if other.get(r) == c}
        return (facts,all(equal for _,equal in known))

    def walk(i, initial):
        facts,equal = dict(initial[0]),initial[1]
        constants = {}
        for pc in range(*blocks[i],4):
            old,new = source[pc],target[pc]
            if common.image.mnemonic(old) == 'bl':
                facts,constants,equal = {},{},False
                continue
            source_defs = common.optimize.effects(old)[1]
            target_defs = common.optimize.effects(new)[1]
            move = re.fullmatch(r'mov x(\d+), x(\d+)',old)
            literal = re.fullmatch(r'mov x(\d+), #(0x[0-9a-f]+|\d+)',old)
            cset = re.fullmatch(r'cset x(\d+), (\w+)',old)
            xor = re.fullmatch(r'eor x(\d+), x(\d+), (?:x(\d+)|#(0x[0-9a-f]+|\d+))',old)
            value = facts.get(int(move[2])) if move else None
            constant = constants.get(int(move[2])) if move else (int(literal[2],0) if literal else None)
            if cset and equal:
                value = CONDITIONS[cset[2]] ^ 1
            if xor and int(xor[2]) in facts:
                k = constants.get(int(xor[3])) if xor[3] else int(xor[4],0)
                if k == 1:
                    value = facts[int(xor[2])] ^ 1
            for register in source_defs:
                facts.pop(register,None)
                constants.pop(register,None)
            if 32 in target_defs:
                facts.clear()
            if 32 in source_defs or 32 in target_defs:
                equal = 32 in source_defs and 32 in target_defs
            if value is not None:
                facts[int((move or cset or xor)[1])] = value
            if constant is not None:
                constants[int((move or literal)[1])] = constant
        return (facts,equal)

    for _ in range(2*len(blocks)+1):
        changed = False
        for i in range(len(blocks)):
            value = walk(i,incoming(i))
            if value != outputs[i]:
                outputs[i] = value
                changed = True
        if not changed:
            break
    else:
        raise RuntimeError('Boolean proposal did not converge')
    return [dict(flagsEqual=incoming(i)[1],claims=sorted(incoming(i)[0].items())) for i in range(len(blocks))]
