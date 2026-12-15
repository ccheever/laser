"""Construct K replay calls from Rust job polls and complete seed output."""
from collections import Counter
import json
import lzma
from pathlib import Path
from vectors import raw

def protocol():
    checks=[]
    counts=Counter()
    omit=[]
    skipped={}
    for line in lzma.open('oracle/events.jsonl.xz'):
        tag,*params=json.loads(line)
        counts[tag]+=1
        if tag=='start':
            kind,width,advance=params
            polls=[]
        if tag=='poll':
            event,n=params
            polls.extend([event,n])
            counts['tickets']+=n
            if event in (3,4):
                checks.append(f'lci_check_job(kind: {kind}, width: {width}, advance: {advance}, steps: {raw(polls)})')
        if tag=='omit': omit.append(params)
        if tag=='skip': skipped[params[0]]=params[1]
        if tag=='rows':
            family,rule,output=params
            differing=''.join(name+'\n' for name,excluded in skipped.items() if excluded)
            results=iter(output.splitlines(keepends=True))
            decisions=[]
            for name,unpublished,edge,lost in omit:
                decisions.extend([unpublished,lost,int(edge is not None),int(name in skipped)])
                if name not in skipped: continue
                assert lost==0 and unpublished==0 and edge
                row='' if skipped[name] else next(results)
                if row: counts['published']+=1
                checks.append(f'lci_check_turn(family: {raw(family)}, name: {raw(name)}, edge: {raw(edge)}, differing: {raw(differing)}, expected: {raw(row)})')
            assert next(results,None) is None
            checks.append(f'lci_check_omit(data: {raw(decisions)})')
            omit=[]
            skipped={}
    assert not omit and not skipped
    source=Path('oracle/protocol.lsrk').read_text()
    source+='\n'.join(f'pub fn test_lc_protocol_{i}() -> bool:\n\tfacets fuel\n\treturn {expr}\n' for i,expr in enumerate(checks))
    return source,counts
