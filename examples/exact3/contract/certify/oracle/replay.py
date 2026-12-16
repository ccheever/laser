from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import ctypes as c
import json
import subprocess
import sys
import os

class Slice(c.Structure):
    _fields_=[('ptr',c.c_void_p),('n',c.c_uint)]

def literal(b):
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in (34,92) else f'\\x{x:02x}' for x in b)+'"'

def suite(prefix,src,vectors):
    p=prefix
    out=[]
    # The Debug text of a component goes through tmp and its walk through
    # check, so give each test at least its pinned minima of both.
    pinned=Path(__file__).parent/'workspace.txt'
    minima=[list(map(int,l.split())) for l in pinned.read_text().splitlines()] if pinned.exists() else []
    for i,(data,answer) in enumerate(vectors):
        least=minima[i] if i<len(minima) else [0]*5
        # K writes report rows into d as it goes and a later Rust panic
        # replaces them, so an exact-size d or a small h is a refusal to
        # retry. The native probes test those refusals; give tests room.
        cap=max(16384,len(data)*2)
        args=''
        temps=''
        if p=='cc':
            cap=max(4096,cap)
            temps=f'''  var check: FixedArray[u32, {max(8192,least[1])}]=fixed_new()
  var tmp: FixedArray[u8, {max(4096,least[2])}]=fixed_new()
  var errors: FixedArray[u8, 1024]=fixed_new()
  var cache: FixedArray[u8, {max(4096,2*len(answer)+1024)}]=fixed_new()
'''
            args='edit check: check.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit errors: errors.as_mut_slice(), edit cache: cache.as_mut_slice(), '
        out.append(f'''
pub fn test_{p}_vector_{i}() -> bool:
  facets no_gc, fuel
  var h: FixedArray[u32, {cap}]=fixed_new()
{temps}  var d: FixedArray[u8, {len(answer)+4096}]=fixed_new()
  let n={p}_run(t: {literal(data)}, edit h: h.as_mut_slice(), {args}edit d: d.as_mut_slice())
  if n!={len(answer)}: return false
  let expected={literal(answer)}
  for j in 0..<expected.len:
    if expected[j]!=d[j]: return false
  return true
''')
    return src+''.join(out)

def native(p,base,cases,mutations):
    def replay_one(item):
        i,(name,old,new)=item
        # Keep the mutable workspaces and the generated C and ABI files
        # private to each seed. The unmangled entry point is the same.
        bufs=[c.create_string_buffer(4*262144) for _ in range(2 if p=='vl' else 6)]
        args=[Slice(c.addressof(b),262144) for b in bufs]
        source=Path(p+'.c')
        if i:
            assert old in base,(name,old)
            work=Path('seeds')/str(i)
            work.mkdir(parents=True,exist_ok=True)
            (work/'mutant.lsrk').write_text(base.replace(old,new,1))
            with (work/'mutation.log').open('w') as log:
                subprocess.run([os.environ['LASER'],'build','mutant.lsrk','--release','--lean',
                                '--target=native64','--emit-abi','.'],cwd=work,stdout=log,check=True)
            source=work/'mutant.c'
        so=f'./check{i}.so'
        subprocess.run(['clang','-O2','-ffp-contract=off','-shared','-fPIC',source,'-o',so],check=True)
        run=getattr(c.CDLL(so),'laser_'+p+'_run')
        for idx,(data,expected) in enumerate(cases):
            b=c.create_string_buffer(data)
            n=c.c_uint()
            if p=='cc':c.memset(c.addressof(bufs[-2]),0,8)
            status=run(Slice(c.addressof(b),len(data)),*args,c.byref(n))
            got=bufs[-1].raw[:n.value]
            if status or got!=expected:
                if not i:raise AssertionError((idx,status,n.value,got[:1000],expected[:1000]))
                return f'{name} refused at {idx} status {status}'
            if not i:
                original=int.from_bytes(data[:4],'little')
                for size in [79,original-1,original,original+1,original+40,original+256,
                             original+512,original+800,original+1200,original+2000]:
                    if p=='cc':c.memset(c.addressof(bufs[-2]),0,8)
                    args[0].n=size
                    status=run(Slice(c.addressof(b),len(data)),*args,c.byref(n))
                    assert status==0,(idx,size,status)
                    if n.value==0xffffffff:
                        if p=='cc':assert bufs[-2].raw[:4]==bytes(4)
                    else:
                        assert bufs[-1].raw[:n.value]==expected,(idx,size,n.value)
                args[0].n=262144
        if i:raise AssertionError('survived '+name)
        # The smallest size of each loan that answers each vector, the
        # others at full size: h, then (certify) check, tmp and errors, then
        # d. The session cache keeps its own refusal. K's footprint is part
        # of its answer (a refusal below it), so oracle/workspace.txt pins
        # it and oracle/mutate.py requires the answer at each minimum.
        loans=[0,1,2,3,5] if p=='cc' else [0,1]
        def answers(data,expected,k,cap):
            if p=='cc':c.memset(c.addressof(bufs[-2]),0,8)
            args[k].n=cap
            b=c.create_string_buffer(data)
            status=run(Slice(c.addressof(b),len(data)),*args,c.byref(n))
            args[k].n=262144
            assert status==0
            if n.value==0xffffffff:return False
            assert n.value<=cap or k!=len(args)-1,('workspace',k,cap)
            assert bufs[-1].raw[:n.value]==expected,('workspace',k,cap)
            return True
        rows=[]
        for data,expected in cases:
            row=[]
            for k in loans:
                lo,hi=0,262144
                while lo<hi:
                    m=(lo+hi)//2
                    if answers(data,expected,k,m):hi=m
                    else:lo=m+1
                row.append(lo)
            rows.append(' '.join(map(str,row)))
        Path('workspace.txt').write_text(''.join(r+'\n' for r in rows))
        pinned=Path(__file__).parent/'workspace.txt'
        if not pinned.exists() or pinned.read_text()!=Path('workspace.txt').read_text():
            raise AssertionError('workspace minima differ from oracle/workspace.txt; the new ones are in '+str(Path('workspace.txt').resolve()))
        return f'{len(cases)} native vectors, {len(rows)} rows of loan minima'

    print(replay_one((0,('reference','',''))),flush=True)
    with ThreadPoolExecutor(max_workers=2) as pool:
        for result in pool.map(replay_one,enumerate(mutations,start=1)):
            print(result,flush=True)

if __name__=='__main__':
    p=sys.argv[1]
    src=Path(p+'.lsrk').read_text()
    cases=[tuple(map(bytes.fromhex,line.split(' '))) for line in Path('vectors.txt').read_text().splitlines()]
    Path('vectors.lsrk').write_text(suite(p,src,cases))
    if len(sys.argv)>2:native(p,src,cases,json.load(open(sys.argv[2])))
