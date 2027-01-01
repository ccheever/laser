"""If the long lines that list many things had one item per line: which of these conflicts would git still see, and is what it makes the same as what the author made by hand?"""
import json, collections, re, subprocess, tempfile, os
rows=[json.loads(l) for l in open('hunks.jsonl')]; R=[r for r in rows if r.get('ours') is not None]
def one_line(r):
    b,o,t=r['base'],r['ours'],r['theirs']
    return len(o)==len(t)==len(b)==1 and max(map(len,o+t))>200 and len(re.findall(r'[,|]',b[0]))>5
def items(l):
    # split at commas and bars that stand outside of quotes
    out,now,q=[],'',None
    for ch in l:
        if q: now+=ch; q=None if ch==q else q
        elif ch in '"': now+=ch; q=ch
        elif ch in ',|': out.append(now.strip()+ch); now=''
        else: now+=ch
    return [x for x in out+[now.strip()] if x]
def merge(b,o,t):
    with tempfile.TemporaryDirectory() as d:
        ps=[]
        for n,x in (('o',o),('b',b),('t',t)):
            p=os.path.join(d,n); open(p,'w').write('\n'.join(x)+'\n'); ps.append(p)
        g=subprocess.run(['git','merge-file','-p',*ps],capture_output=True,text=True); return g.returncode, g.stdout.split('\n')[:-1]
norm=lambda xs:sorted({re.sub(r'[,|]$','',x) for x in xs})
C=collections.defaultdict(collections.Counter)
for r in R:
    if not one_line(r): continue
    b,o,t=(items(x[0]) for x in (r['base'],r['ours'],r['theirs'])); f=r['file'] if r['file']=='apple/Cargo.toml' else 'others'
    res=items(r['res'][0]) if r.get('res') and len(r['res'])==1 else None
    B,O,T=map(set,map(norm,(b,o,t))); union=sorted((O&T)|(O-B)|(T-B)); C[f]['all']+=1
    if res is not None and norm(res)==union: C[f]['the author made the plain union of both edits']+=1
    c1,m1=merge(b,o,t); s=lambda x:[y+',' for y in norm(x)]; c2,m2=merge(s(b),s(o),s(t))
    C[f]['one per line, order as written: git merges']+=c1==0
    C[f]['one per line, sorted: git merges']+=c2==0
    C[f]['one per line, sorted: git merges to what the author made']+=c2==0 and res is not None and norm(m2)==norm(res)
for f,c in C.items():
    print(f); [print(f'   {v:4}  {k}') for k,v in c.items()]
