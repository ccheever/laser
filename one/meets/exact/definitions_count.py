"""Adds up what definitions.py found. Reads defs.jsonl.*. With --examples it shows some."""
import json,collections,glob
R=[json.loads(l) for p in glob.glob('defs.jsonl.[0-9]') for l in open(p)]
print(len(R),'merges;',sum(r['both']>0 for r in R),'with files changed on both sides')
rows=[(r,x) for r in R for x in r['rows']]
print('code files changed differently on both sides:',len(rows))
C=collections.Counter((x['git'],x['defs']>0) for r,x in rows)
print('files: git conflict & definition conflict',C[(True,True)],'| git only',C[(True,False)],'| definitions only',C[(False,True)],'| neither',C[(False,False)])
W=[r for r in R if r['rows']]
M=collections.Counter((any(x['git'] for x in r['rows']),any(x['defs'] for x in r['rows'])) for r in W)
print('merges with such files',len(W),': both rules conflict',M[(True,True)],'| only git',M[(True,False)],'| only definitions',M[(False,True)],'| neither',M[(False,False)])
for name,sel in (('all',rows),('git conflicts',[z for z in rows if z[1]['git']]),('git is clean',[z for z in rows if not z[1]['git']])):
    k=collections.Counter(); [k.update(x['kinds']) for r,x in sel]; n=sum(k.values())
    print('\n',name,'- definitions that both sides changed differently:',n); [print(f'   {v:6} {100*v/n:5.1f}% {a}') for a,v in k.most_common()]
# file-level best case for git conflicts: what would solve them
g=[x for r,x in rows if x['git']]; k=collections.Counter()
for x in g:
    s=set(x['kinds'])
    if not s: k['definitions alone solve it']+=1
    elif s<= {'both change it, tokens merge'}: k['definitions, and tokens inside of them']+=1
    elif 'both add it differently' in s and len(s)==1: k['same name added twice, differently']+=1
    elif any('removes' in a for a in s) and not any('tokens conflict' in a for a in s): k['changed here, moved or removed there']+=1
    else: k['a real clash inside of a definition']+=1
print('\nfiles in which git conflicts',len(g)); [print(f'   {v:6} {100*v/len(g):5.1f}% {a}') for a,v in k.most_common()]
ex=collections.defaultdict(list); [ex[w].append((x['file'],n)) for r,x in rows for n,w in x['names']]
import random, sys; random.seed(1)
for w,v in ex.items() if '--examples' in sys.argv else (): print('\n',w); [print('    ',a) for a in random.sample(v,min(7,len(v)))]
