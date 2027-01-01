"""Every conflicting piece of these merges, with what the author made of it: pieces.py REPOSITORY merges.jsonl hunks.jsonl"""
import subprocess,json,sys,re,threading,queue,concurrent.futures as cf,collections
G=sys.argv[1]; IN=sys.argv[2]; OUT=sys.argv[3]
class Cat:
    def __init__(s): s.p=subprocess.Popen(['git','-C',G,'cat-file','--batch'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
    def get(s,spec):
        s.p.stdin.write(spec.encode()+b'\n'); s.p.stdin.flush()
        h=s.p.stdout.readline().split()
        if len(h)<3 or h[-1]==b'missing': return None
        d=s.p.stdout.read(int(h[2])); s.p.stdout.read(1)
        return d
loc=threading.local()
def cat(spec):
    if not hasattr(loc,'c'): loc.c=Cat()
    return loc.c.get(spec)
def split(text):
    segs=[[]]; hunks=[]; st=0; h=None
    for l in text.split('\n'):
        if st==0 and l.startswith('<<<<<<< '): h=[[],[],[]]; st=1
        elif st==1 and (l.startswith('||||||| ') or l=='|||||||'): st=2
        elif st in(1,2) and l=='=======': st=3
        elif st==3 and l.startswith('>>>>>>> '): hunks.append(h); segs.append([]); st=0
        elif st==0: segs[-1].append(l)
        else: h[{1:0,2:1,3:2}[st]].append(l)
    return segs,hunks,st
def find(hay,needle,start):
    n=len(needle)
    if n==0: return start
    for i in range(start,len(hay)-n+1):
        if hay[i]==needle[0] and hay[i:i+n]==needle: return i
    return -1
def resolved(segs,hunks,res):
    out=[]; pos=0
    for k in range(len(hunks)):
        got=None
        for ctx in (6,3,1):
            before=segs[k][-ctx:] if segs[k] else []; after=segs[k+1][:ctx]
            i=find(res,before,pos)
            if i<0: continue
            s=i+len(before)
            if not before and k==0: s=0
            j=find(res,after,s) if after else len(res)
            if j<0: continue
            got=res[s:j]; pos=max(s,j-1); break
        out.append(got)
    return out
def norm(x): return [re.sub(r'\s+',' ',l).strip() for l in x if l.strip()]
def work(d):
    rows=[]
    if not d.get('files'): return rows
    for f in d['files']:
        raw=cat(f"{d['tree']}:{f}"); fin=cat(f"{d['m']}:{f}")
        base=dict(m=d['m'],prs=d['prs'],kind=d['kind'],t=d['t'],file=f)
        try: txt=raw.decode() if raw is not None else None
        except UnicodeDecodeError: rows.append(dict(base,type='binary')); continue
        if txt is None or '<<<<<<< ' not in txt: rows.append(dict(base,type='tree',msg=[x for x in d['msgs'] if f in x][:1])); continue
        segs,hunks,st=split(txt)
        fl=fin.decode('utf8','replace').split('\n') if fin is not None else None
        rs=resolved(segs,hunks,fl) if fl is not None else [None]*len(hunks)
        for i,(h,r) in enumerate(zip(hunks,rs)):
            o,b,t=h; no,nb,nt=norm(o),norm(b),norm(t); nr=norm(r) if r is not None else None
            if nr is None: how='file deleted' if fl is None else 'unaligned'
            elif nr==no: how='ours'
            elif nr==nt: how='theirs'
            elif nr==nb: how='base'
            elif nr in(no+nt,nt+no): how='both, one after the other'
            elif collections.Counter(nr)==collections.Counter(no)+collections.Counter(nt)-collections.Counter(nb): how='both, mixed'
            else:
                S=set(no)|set(nt)|set(nb); new=[l for l in nr if l not in S]
                how='only existing lines' if not new else 'new text'
            rows.append(dict(base,type='content',i=i,n=len(hunks),ours=o,base=b,theirs=t,res=r,how=how,ctx=segs[i][-3:]))
    return rows
D=[json.loads(l) for l in open(IN)]; D=[d for d in D if d.get('files')]
with cf.ThreadPoolExecutor(8) as ex, open(OUT,'w') as f:
    n=0
    for rows in ex.map(work,D):
        for r in rows: f.write(json.dumps(r)+'\n'); n+=1
print(n,'rows')
