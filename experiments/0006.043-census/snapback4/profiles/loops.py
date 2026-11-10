#!/usr/bin/env python3
"""Match measured inline source locations to reviewed lexical loop spans.
Usage: python3 loops.py RAW_DIR CANDIDATES_JSON OUTPUT_DIR
Writes exact counted CPU microseconds; nested loop rows overlap. Self means
innermost frame is first-party AND inside the loop's lexical source span.
first_party_under counts first-party leaves anywhere below the loop; inclusive
counts all leaves (including dependencies, allocator and system calls).
"""
import collections
import gzip
import json
import pathlib
import sys
from summarize import category, shortpath
raw, definitions, output = map(pathlib.Path,sys.argv[1:])
loops=json.loads(definitions.read_text())
all_results={}
for path in sorted(raw.glob('*.stacks.json.gz')):
    work=path.name.removesuffix('.stacks.json.gz')
    result={loop[0]:collections.Counter() for loop in loops}
    total=0
    first_party=0
    coverage=collections.Counter()
    for us,stack in json.load(gzip.open(path)):
        total+=us
        leaf=stack[-1]
        leaf_first=category(leaf[0],leaf[1],leaf[3]).startswith('first-party')
        if leaf_first:first_party+=us
        selected=False
        bulk=False
        for id,file,start,end in loops:
            def match(frame):
                return shortpath(frame[1])==file and frame[2] is not None and start<=frame[2]<=end
            if any(match(frame) for frame in stack):
                selected=True
                if id=='check-complete-image':bulk=True
                result[id]['inclusive_us']+=us
                if leaf_first:result[id]['first_party_under_us']+=us
            if leaf_first and match(leaf):result[id]['self_us']+=us
        if selected:
            coverage['all_cpu_us']+=us
            if leaf_first:coverage['first_party_us']+=us
        if bulk:
            coverage['bulk_all_cpu_us']+=us
            if leaf_first:coverage['bulk_first_party_us']+=us
    all_results[work]={'cpu_us':total,'first_party_us':first_party,'loops':result,'coverage':coverage}
(output/'loop-metrics.json').write_text(json.dumps(all_results,indent=2)+'\n')
print('Loop: per-workload self/inclusive % of total sampled CPU (>=0.9% inclusive)')
for id,*_ in sorted(loops,key=lambda loop:max(v['loops'][loop[0]]['inclusive_us']/v['cpu_us'] for v in all_results.values()),reverse=True):
    matches=[]
    for work,value in all_results.items():
        m=value['loops'][id]; share=m['inclusive_us']/value['cpu_us']*100
        if share>=.9:matches.append(f"{work} {m['self_us']/value['cpu_us']*100:.2f}/{share:.2f}")
    if matches: print(id,', '.join(matches))
