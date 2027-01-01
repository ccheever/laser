"""Every merge in the branches of these pull requests, done again with plain git: merges.py REPOSITORY OUT. Their heads have to be there as refs/pr/NUMBER."""
import subprocess,json,sys,os,concurrent.futures as cf,collections
G=sys.argv[1]; OUT=sys.argv[2]
def git(*a,ok=(0,)):
    r=subprocess.run(['git','-C',G,'-c','merge.conflictStyle=diff3','-c','core.attributesFile=/dev/null']+list(a),capture_output=True)
    if ok and r.returncode not in ok: raise RuntimeError((a[:3],r.returncode,r.stderr[:200]))
    return r
refs=[l.split() for l in git('for-each-ref','--format=%(refname) %(objectname)','refs/pr').stdout.decode().splitlines()]
prs=collections.defaultdict(list); parents={}; dates={}
def one(x):
    ref,o=x
    t=git('log','--merges','--format=%H %ct %P',o,'^main').stdout.decode()
    return ref.split('/')[-1],[l.split() for l in t.splitlines()]
with cf.ThreadPoolExecutor(8) as ex:
    for n,ms in ex.map(one,refs):
        for m in ms:
            prs[m[0]].append(int(n)); parents[m[0]]=m[2:]; dates[m[0]]=int(m[1])
two=[m for m in parents if len(parents[m])==2]
main=set(git('rev-list','main').stdout.decode().split())
print(len(two),'distinct branch merges', file=sys.stderr)
def rep(m):
    a,b=parents[m]
    r=git('--attr-source=main','merge-tree','--write-tree','--name-only','-z',a,b,ok=None)
    if r.returncode not in(0,1): return dict(m=m,err=r.stderr.decode()[:200])
    parts=r.stdout.decode('utf8','replace').split('\0'); tree=parts[0].strip(); files=[]
    if r.returncode==1:
        for p in parts[1:]:
            if p=='': break
            files.append(p)
    msgs=[p for p in parts if p.startswith('CONFLICT')]
    return dict(m=m,prs=prs[m],a=a,b=b,t=dates[m],kind='main' if b in main else ('main-first' if a in main else 'branch'),tree=tree,files=files,msgs=msgs[:40],evil=None)
with cf.ThreadPoolExecutor(10) as ex, open(OUT,'w') as f:
    n=c=0
    for d in ex.map(rep,two):
        f.write(json.dumps(d)+'\n'); n+=1; c+=bool(d.get('files'))
print(n,'replayed;',c,'with conflicts')
