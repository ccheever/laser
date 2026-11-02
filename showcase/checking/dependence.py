#!/usr/bin/env python3
"""Classify replay time by transitive constant dependencies (analysis only).
Usage: python3 showcase/checking/dependence.py lz4|s3|layout
Requires PREFIX-deps.tsv.deps.tsv and derived.json from analyze.py. Seeds literal
image constants plus literal instruction/path definitions in *Words modules.
Writes raw/cc0/PREFIX-dependence.json and marginal/fixed selection files. The
classification is an inference for analogous images, not a cache implementation.
"""
import collections,json,re,statistics,sys
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]

def main():
    prefix=sys.argv[1]; raw=ROOT/'raw/cc0'
    nodes={}; reverse=collections.defaultdict(set)
    for line in (raw/(prefix+'-deps.tsv.deps.tsv')).read_text().splitlines():
        c=line.split('\t'); n,m,safe,*deps=c
        nodes[n]={'module':m,'safe':safe,'deps':deps}
        for d in deps: reverse[d].add(n)
    data=json.loads((raw/'derived.json').read_text())['profiles']
    prof=data.get(prefix+'-project',data.get(prefix+'-image'))
    if prefix=='lz4':
        seeds={'Lz4W.Image.words','Lz4W.Image.instructions'}
        for d in prof['declarations']:
            if d['kind']=='def' and d['module'].startswith('Lz4W.Paths.') and d['module'].endswith('Words'):
                seeds.add(d['name'])
    elif prefix=='s3':
        # A new lowering of the same source can change allocation, symbolic
        # snapshots, labels, resolved chunks and the final image independently.
        # Seeding only lexerImage would omit the upstream concrete certificates.
        seeds={d['name'] for d in prof['declarations'] if d['kind']=='def' and
               d['module'].startswith('Validator.Lower.FragmentV1Alloc.') and
               d['name'].startswith('Validator.Lower.FragmentV1Alloc.lexer') and
               d['name']!='Validator.Lower.FragmentV1Alloc.lexerCompilation'}
        # The baked audit hash string changes without a stored term reference.
        seeds.add('Validator.S3.Audit.checkedSourceHashes')
    else:
        seeds={n for n,d in nodes.items() if d['module'] in {
            'Layout.Dscan.SliceG.Words','Layout.Dscan.SliceG.Map','Layout.Dscan.SliceG.Hint'}}
    affected=set(seeds); queue=collections.deque(seeds)
    while queue:
        for n in reverse[queue.popleft()]:
            if n not in affected: affected.add(n);queue.append(n)
    groups={'image':[],'cached':[]}
    for d in prof['declarations']:
        groups['image' if d['name'] in affected else 'cached'].append(d)
    def ancestors(n):
        seen=set(); q=[n]
        while q:
            x=q.pop()
            if x in seen: continue
            seen.add(x); q.extend(nodes.get(x,{}).get('deps',[]))
        return seen
    headline={'lz4':'Lz4W.headline','s3':'Validator.S3.lexer_encoded_refines'}.get(
        prefix,'Layout.Dscan.lexer_layout_dscan_refines')
    needed=ancestors(headline)
    result={'seeds':sorted(seeds),'affected':sorted(affected),
            'kernel_seconds':{k:sum(d['seconds'] for d in v) for k,v in groups.items()},
            'counts':{k:len(v) for k,v in groups.items()},
            'headline_reaches_ZContract_proof':'LaserFragment.program_contract._proof_1_1' in needed,
            'headline_reachable_constants':len(needed),
            'cached_top30':sorted(groups['cached'],key=lambda d:d['seconds'],reverse=True)[:30],
            'image_top30':sorted(groups['image'],key=lambda d:d['seconds'],reverse=True)[:30]}
    if prefix=='lz4':
        lookups=[]
        for decl in prof['declarations']:
            match=re.fullmatch(r'Lz4W\.Paths\.E\.word(\d+)',decl['name'])
            if match: lookups.append((int(match[1]),decl['seconds']))
        buckets={}
        for lo,hi in [(0,49),(50,99),(100,199),(200,249)]:
            times=[t for i,t in lookups if lo<=i<=hi]
            if times: buckets[f'{lo}-{hi}']={'count':len(times),'median_seconds':statistics.median(times),'total_seconds':sum(times)}
        result['index_cost']={'buckets':buckets,'EWords_total_seconds':sum(t for i,t in lookups)}
        (raw/'lz4-index-cost.json').write_text(json.dumps(result['index_cost'],indent=2))
    (raw/(prefix+'-dependence.json')).write_text(json.dumps(result,indent=2))
    (raw/(prefix+'-marginal.selection')).write_text('\n'.join('decl '+n for n in sorted(affected) if n in nodes)+'\n')
    (raw/(prefix+'-fixed.selection')).write_text(''.join('decl '+d['name']+'\n' for d in
                                                       sorted(groups['cached'],key=lambda d:d['name'])))
    print(json.dumps({k:v for k,v in result.items() if k in ['kernel_seconds','counts','headline_reaches_ZContract_proof','headline_reachable_constants']}))
    return 0

if __name__=='__main__': sys.exit(main())
