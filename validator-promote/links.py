#!/usr/bin/env python3
"""Propose exact return-origin facts on the fixed call-context graph.

@ref LLP 0002.003#118-s4-the-route — code-pointer relocation uses call origins rather than bit equality.
"""
import collections
import json
from pathlib import Path
import re

RAW=Path(__file__).resolve().parent/'raw/promote'


def export():
    context=json.loads((RAW/'context.json').read_text())
    certificate=json.loads((RAW/'certificate.json').read_text())
    source={node['pc']//4:node for node in certificate['nodes']}
    rows={(row['context'],row['index']):row for row in context['rows']}
    known={key:None for key in rows}
    pending=collections.deque()

    def merge(key,incoming):
        previous=known[key]
        result=dict(incoming) if previous is None else {k:v for k,v in previous.items() if incoming.get(k)==v}
        if previous!=result:
            known[key]=result
            pending.append(key)

    merge((0,0),{30:0})
    iterations=0
    while pending:
        key=pending.popleft();iterations+=1
        row=rows[key]; state=dict(known[key]);text=source[key[1]]['text']
        if text.startswith('bl '):state[30]=key[1]+1
        match=re.fullmatch(r'(ldr|str) x30, \[x6(?:, #(0x[0-9a-f]+|\d+))?\]',text)
        if match:
            slot=100000+(int(match[2],0) if match[2] else 0)
            destination,input=(30,slot) if match[1]=='ldr' else (slot,30)
            if input in state:state[destination]=state[input]
            else:state.pop(destination,None)
        for next in row['successors']:merge(tuple(next),state)
    failures=[];output=[]
    for key in sorted(rows):
        state=known[key]
        if source[key[1]]['text']=='ret' and state is not None:
            stack=context['contexts'][key[0]]['stack']
            expected=stack[-1][1]//4+1 if stack else 0
            if state.get(30)!=expected:failures.append(dict(key=key,expected=expected,actual=state.get(30)))
        output.append(dict(context=key[0],index=key[1],reachable=state is not None,known=sorted((state or {}).items())))
    result=dict(rows=output,iterations=iterations,failures=failures)
    (RAW/'links.json').write_text(json.dumps(result,indent=2)+'\n')
    summary=dict(rows=len(output),reachable=sum(r['reachable'] for r in output),iterations=iterations,failures=failures)
    (RAW/'links-summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary,indent=2))
    assert not failures


if __name__=='__main__':export()
