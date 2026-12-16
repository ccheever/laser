"""ABI edges: every literal bound a writer's guards compare its words or
lengths with, taken one below, at and one above on a Rust vector.

These inputs are malformed adapter encodings or in-range neighbours of a
Rust input. Rust has no answer for them, so the expected class comes from
K and pins the ABI contract: -2 (invalid text), -3 (malformed words), or
"ok" (answered without refusal). They exist so that every guard has a
test on each side of it (R5). Rows that K answers are never compared
byte for byte; the Rust vectors do that. `./check.sh edges` regenerates
oracle/edges.tsv from the committed K; the replay checks it in K."""
import os, re, subprocess, sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parent))
import faults

OPS=r'(==|!=|>=|<=|>|<)'
def bounds(src):
    words=set();lens=set();datas=set()
    for i,_,c in re.findall(r'\bm\[(\d+)\]\s*'+OPS+r'\s*(\d+)\b',src): words.add((int(i),int(c)))
    for _,c in re.findall(r'\bm\.len\s*'+OPS+r'\s*(\d+)\b',src): lens.add(int(c))
    for _,c in re.findall(r'\bdata\.len\s*'+OPS+r'\s*(\d+)\b',src): datas.add(int(c))
    return words,lens,datas

def cases(body,tests,lines):
    by={}
    for line in lines:
        name,m,data,want=line.split('\t')
        by.setdefault(name,[]).append(([int(x) for x in m.split(',')] if m else [],bytes.fromhex(data)))
    out=[]
    for name in sorted(by):
        src=faults.closure(body,tests,[name])
        src=src[:src.index('pub fn test_web_')]
        words,lens,datas=bounds(src)
        vs=sorted(by[name],key=lambda v:(len(v[0]),len(v[1])))
        # One base per arity and leading word (operation or mode), so a
        # multiplexed entry has its guards probed in every operation.
        groups={}
        for v in vs: groups.setdefault((len(v[0]),v[0][0] if v[0] else None),v)
        base=[vs[0],vs[-1],vs[len(vs)//2]]+list(groups.values())[:12]
        seen=set()
        def add(m,d):
            key=(tuple(m),d)
            if key in seen: return
            seen.add(key)
            out.append((name,m,d))
        for m,d in base:
            for i,c in words:
                if i>=len(m): continue
                for v in (c-1,c,c+1):
                    if 0<=v<1<<32: add(m[:i]+[v]+m[i+1:],d)
            for c in lens:
                for n in (c-1,c,c+1):
                    if 0<=n<=len(m)+4: add((m+[0]*n)[:n],d)
            for c in datas:
                for n in (c-1,c,c+1):
                    if 0<=n<=4096: add(m,(d+b'a'*n)[:n])
            # Short word lists reach the arity checks that span guards make.
            for n in (0,1,2,len(m)-2,len(m)-1):
                if 0<=n<len(m): add(m[:n],d)
            add(m,d+b'\xff')
            if d: add(m,b'\xff'+d[1:])
    return out

def generate(work,laser,body,tests,lines):
    rows=cases(body,tests,lines)
    path=work/'edge-cases.tsv'
    path.write_text(''.join(f'{n}\t{",".join(map(str,m))}\t{d.hex()}\n' for n,m,d in rows))
    result=subprocess.run(['node','oracle/edges.mjs',str(work/'history.wasm'),str(path)],check=True,text=True,capture_output=True).stdout.split()
    assert len(result)==len(rows)
    keep=[]
    for (n,m,d),r in zip(rows,result):
        if r=='trap': raise SystemExit(f'K traps on {n} {m} {d.hex()}')
        r=int(r)
        if r==-1: continue
        keep.append(f'{n}\t{",".join(map(str,m))}\t{d.hex()}\t{r if r<0 else "ok"}\n')
    return ''.join(keep)
