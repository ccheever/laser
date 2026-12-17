"""@ref LLP 0046.045.001#revision-after-panel-review — bounded data oracle.
Coverage describes a particular immutable table snapshot. Never use this to
justify suppressing a check. Offsets are element counts in the named array.
"""
from dataclasses import dataclass, replace
import json
from pathlib import Path
import subprocess as sp
import sys

if not __debug__:
    raise RuntimeError('Use Python with assertions enabled')

NONE,ALL=2**32-1,2**64-1
BASE=Path(__file__).resolve().parents[2]


@dataclass(frozen=True)
class Window:
    # unit is the number of source offset increments per destination row.
    root: str
    unit: int
    epoch: int
    origin: int
    size: int

    def sub(self,i,n):
        assert 0<=i<=self.size and 0<=n<=self.size-i
        return replace(self,origin=self.origin+i,size=n)

    def address(self,i):
        assert 0<=i<self.size
        return self.root,self.epoch,self.origin+i


def diagnose(table,view,local,values,coverage,stride,lane,dst,through,intent):
    # intent comes from the frozen original call site, never the observed view.
    expected,number=intent
    if coverage is None:
        return 'unvisited'
    if (view.root,view.epoch)!=(table.root,table.epoch):
        return 'stale'
    if view.unit!=table.unit or through.unit!=dst.unit:
        return 'units'
    offset=view.origin-table.origin
    if offset<0 or offset+view.size>table.size or not 0<=local<view.size:
        return 'extent'
    if stride<=0 or table.size%stride or offset%stride or view.size%stride:
        return 'shape'
    slot=offset+local
    if slot%stride!=lane:
        return 'lane'
    if slot not in coverage:
        return 'uncovered'
    if view.address(local)!=table.address(expected):
        return 'source'
    value=values[slot]
    if value!=number:
        return 'changed'
    if value==NONE:
        return 'sentinel'
    if value%table.unit or not 0<=value//table.unit<dst.size:
        return 'target'
    row=value//table.unit
    if row>=through.size:
        return 'bounds'
    return 'same' if dst.address(number//table.unit)==through.address(row) else 'different'


def solve(g,edges,scale,defs,uses,x,y,limit):
    # Compare both scratch columns after exhaustion as well as convergence.
    # Read *all* lanes into a temporary before committing a self-edge.
    width=4//scale
    for p in range(1,limit+1):
        prev=x.copy(),y.copy()
        for i in reversed(range(0,len(g),4)):
            a,b,lo,hi=g[i:i+4]
            start=i//scale
            out=[]
            for lane in range(width):
                bits=0
                for t in (a,b):
                    if t!=NONE:
                        bits|=x[t//scale+lane]
                bits &= ~defs[start+lane]
                for k in range(lo,hi,2):
                    h,reg=edges[k:k+2]
                    mask=(1<<(reg%64)) if reg//64==lane else 0
                    bits|=x[h//scale+lane] & ~mask
                out.append(bits)
            y[start:start+width]=out
            x[start:start+width]=[v|uses[start+j] for j,v in enumerate(out)]
        if prev==(x,y):
            return p
    return 0


def graph_valid(g,edges):
    n=len(g)
    if n%4 or len(edges)%2:
        return False
    last=0
    for i in range(0,n,4):
        a,b,start,end=g[i:i+4]
        if not last==start<=end<=len(edges) or end%2:
            return False
        if any(t!=NONE and (t%4 or t>=n) for t in (a,b)):
            return False
        last=end
    return last==len(edges) and all(h<n and h%4==0 for h in edges[::2])


def graphs(path,scale):
    checked=invalid=0
    for line in path.read_text().splitlines():
        graph,edges,d,u,x,y,p,sep,status,expected_x,expected_y=line.split()
        g,e,defs,uses,incoming,after=map(json.loads,[graph,edges,d,u,x,y])
        n=len(g)
        valid=(graph_valid(g,e) and int(p)!=ALL and
               all(scale*len(a)==n for a in (defs,uses,incoming,after)) and
               not any(incoming) and not any(after))
        assert sep=='=>' and valid==(int(status)!=ALL)
        if valid:
            assert solve(g,e,scale,defs,uses,incoming,after,int(p))==int(status)
        assert (incoming,after)==(json.loads(expected_x),json.loads(expected_y))
        if not valid:
            invalid+=1
            continue
        table=Window('graph words',4,0,4,n)
        dst=Window('incoming rows',1,0,1,n//4)
        coverage={i for i in range(n) if i%4<2}
        for i in sorted(coverage):
            intent=i,g[i]
            lane=i%4
            row=table.sub(i-lane,4)
            assert table.address(i)==row.address(lane)
            for view,local in [(table,i),(row,lane)]:
                kind=diagnose(table,view,local,g,coverage,4,lane,dst,dst,intent)
                assert kind==('sentinel' if g[i]==NONE else 'same')
            if g[i]!=NONE:
                assert g[i]//scale+4//scale<=len(incoming)
                checked+=1
        handlers=Window('handler words',4,0,0,len(e))
        for k in range(0,len(e),2):
            assert diagnose(handlers,handlers.sub(k,2),0,e,range(0,len(e),2),
                            2,0,dst,dst,(k,e[k]))=='same'
    print(path.name,'invalid',invalid,'non-sentinel coordinates',checked)


def scalar(w):
    for line in (w/'chain.cases').read_text().splitlines():
        raw,start,limit,sep,want=line.split()
        links,node,limit=json.loads(raw),int(start),int(limit)
        n=len(links)
        valid=all(i==NONE or i<n for i in [node,*links])
        if not valid:
            assert int(want)==ALL
            continue
        table=Window('links',1,0,3,n)
        taken=0
        while node!=NONE and taken<min(limit,n):
            suffix=table.sub(node,n-node)
            assert diagnose(table,suffix,0,links,range(n),1,0,table,table,(node,links[node])) in ('same','sentinel')
            node=links[node]
            taken+=1
        assert int(want)==(taken if node==NONE else limit+1)
    for line in (w/'swaps.cases').read_text().splitlines():
        raw,indices,sep,ok,want=line.split()
        a,pairs=json.loads(raw),json.loads(indices)
        valid=len(pairs)%2==0 and all(i<len(a) for i in pairs)
        assert valid==bool(int(ok))
        if valid:
            for i,j in zip(pairs[::2],pairs[1::2]):
                a[i],a[j]=a[j],a[i]
        assert a==json.loads(want)


def controls():
    t=Window('graph',4,0,4,12)
    r=t.sub(4,4)
    d=Window('incoming',1,0,7,3)
    g=[8,NONE,0,0,4,NONE,0,0,NONE,NONE,0,0]
    assert graph_valid(g,[]) and t.address(g[0])[2]==12
    # Local 0 + 4 would falsely classify the self-edge as adjacent.
    assert g[4]==4 and g[4]!=r.origin-t.origin+4
    state=[11,22,33]
    assert state[g[4]//4]!=state[2]
    def check(v=r,k=0,c=(4,5),dest=d,intent=(4,4)):
        return diagnose(t,v,k,g,c,4,0,d,dest,intent)
    assert check()=='same'
    assert check(dest=d.sub(1,2))=='different' and check(dest=d.sub(0,1))=='bounds'
    assert check(dest=replace(d,root='other'))=='different'
    assert check(t.sub(0,6))=='shape' and check(t.sub(1,4))=='shape'
    assert check(k=1)=='lane' and check(c=())=='uncovered'
    assert check(c=None)=='unvisited' and check(c=(0,))=='uncovered'
    assert check(t.sub(8,4),c=(8,),intent=(8,NONE))=='sentinel'
    assert check(replace(r,origin=16))=='extent'
    assert check(t.sub(0,4),c=(0,4))=='source'
    assert check(replace(r,unit=1))=='units'
    old=g[4]
    g[4]=8
    assert graph_valid(g,[]) and check()=='changed'
    assert check(intent=(4,8))=='same'
    g[4]=12
    assert old//4<d.size and check(replace(r,epoch=1))=='stale'
    assert check(intent=(4,12))=='target' and not graph_valid(g,[])
    assert not graph_valid([NONE,NONE,0,0,8,NONE,0,0],[])


def generate(root,edge,w):
    sys.path.insert(0,str(BASE/'ibex3/bytecode'))
    import construction, packed, sweep
    w.mkdir()
    sp.run(['rustc','--edition=2024','-O',BASE/'direct/holdouts/oracle.rs','-o',w/'oracle'],check=True)
    sp.run([w/'oracle'],cwd=w,check=True)
    sweep.region_cases(w,root,construction.engine(root),sorted(edge.glob('*.ibc')))
    construction.cases(w)
    packed.project(w,'all')


if __name__=='__main__':
    if len(sys.argv)==4:
        generate(*(Path(p).resolve() for p in sys.argv[1:]))
    w=Path(sys.argv[-1])
    controls()
    for name,n in [('all',749),('packed_all',585),('chain',4200),('swaps',5698)]:
        assert len((w/(name+'.cases')).read_text().splitlines())==n
    graphs(w/'all.cases',1)
    graphs(w/'packed_all.cases',4)
    scalar(w)
