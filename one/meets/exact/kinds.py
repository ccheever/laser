"""What conflicts, and how it was resolved. Reads merges.jsonl and hunks.jsonl."""
import json,collections,re,os
H=[json.loads(l) for l in open('hunks.jsonl')]
M=[json.loads(l) for l in open('merges.jsonl')]
print('merges',len(M),'conflicting',sum(bool(m.get('files')) for m in M), collections.Counter((m.get('kind'),bool(m.get('files'))) for m in M))
print('rows',collections.Counter(h['type'] for h in H))
def cls(f):
    b=os.path.basename(f)
    if b in('pieces.toml',): return 'pieces.toml (size ceilings)'
    if b in('Cargo.lock','bun.lock','package-lock.json'): return 'lock file'
    if 'ratchet' in f or 'ledger' in b or 'budget' in b or 'ceiling' in b or b in('owners.toml',) : return 'ratchet, ledger, owners'
    if f.startswith('loop/tables') or f.startswith('copied/') or f.startswith('defects'): return 'check tables'
    if f.endswith('.md') or f.endswith('.html'): return 'prose'
    e=os.path.splitext(f)[1]
    if e in('.toml','.json','.jsonl','.yml','.yaml','.txt','.csv'): return 'other data'
    if re.search(r'(^|/)tests?/|_tests?\.|\.test\.|Tests?\.swift$',f): return 'code: tests'
    if e in('.rs','.swift','.kt','.ts','.js','.mjs','.c','.h','.cpp','.py','.sh','.contract','.css','.m','.metal','.wgsl','.lean','.tsx','.java'): return 'code'
    return 'other'
C=collections.Counter(cls(h['file']) for h in H); print('\nhunks by class'); [print(f'{n:6} {100*n/len(H):5.1f}% {k}') for k,n in C.most_common()]
bym=collections.defaultdict(set)
for h in H: bym[h['m']].add(cls(h['file']))
n=len(bym); print('\nconflicting merges',n)
only=collections.Counter(tuple(sorted(v)) for v in bym.values())
for k,v in only.most_common(14): print(f'{v:5} {100*v/n:5.1f}%',' + '.join(k))
hasn=collections.Counter(); [hasn.update(v) for v in bym.values()]
print('\nmerges that touch the class'); [print(f'{v:5} {100*v/n:5.1f}% {k}') for k,v in hasn.most_common()]
print('\nresolution by class'); 
R=collections.defaultdict(collections.Counter)
for h in H: R[cls(h['file'])][h.get('how') or h['type']]+=1
for k,v in R.items(): print(k,dict(v.most_common()))
F=collections.Counter(h['file'] for h in H); mf=collections.defaultdict(set); [mf[h['file']].add(h['m']) for h in H]
print('\nfiles by merges in which they conflict'); 
for f,s in sorted(mf.items(),key=lambda x:-len(x[1]))[:40]: print(len(s),F[f],f)
