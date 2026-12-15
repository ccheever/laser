"""Decode the boundary run. Preserve ordered K requests after the stock comparison."""
from collections import Counter
from pathlib import Path
import struct, re, zlib, json
here=Path(__file__).parent
def frames(offsets):
    b=Path('calls.bin').read_bytes()
    i=0
    def take(n):
        nonlocal i
        start=i
        i+=n
        assert i<=len(b)
        return b[start:i]
    def u32(): return int.from_bytes(take(4),'little')
    def words():
        n=u32()
        return struct.unpack(f'<{n}I',take(n*4))
    def data(): return take(u32())
    while i<len(b):
        offsets.append(i)
        yield (u32(),u32(),words(),data(),words(),words(),words(),data(),data(),
               u32(),u32(),words(),words(),data(),words())
def refusals(path='refusals.bin'):
    # Steps K refused for short scratch: the step's inputs, then the dst
    # and event lengths it had and the refusal status.
    b=Path(path).read_bytes()
    i=0
    def take(n):
        nonlocal i
        start=i
        i+=n
        assert i<=len(b)
        return b[start:i]
    def u32(): return int.from_bytes(take(4),'little')
    def words():
        n=u32()
        return struct.unpack(f'<{n}I',take(n*4))
    def data(): return take(u32())
    while i<len(b):
        yield (u32(),u32(),words(),data(),words(),words(),words(),data(),data()),u32(),u32(),u32()
def emit_short(filename='short.lsrk',path='refusals.bin'):
    # Replay each refused step with exactly the lengths it had. A fault
    # that ignores a short loan then reads or writes past it, or answers.
    kept=skipped=0
    with open(filename,'w') as stream:
        for i,(x,dst,events,status) in enumerate(refusals(path)):
            if len(x[2])>528 or len(x[5])>320 or len(x[6])>16 or dst>512 or events>64:
                skipped+=1
                continue
            raw=b''.join(map(encode,x))
            literal=''.join('\\x%02x'%c for c in raw)
            print(f'pub fn test_cs_view_op{x[0]}_short_{i}() -> bool:\n  return cs_view_replay(data: b"{literal}", bytes: {dst}, slots: {len(x[5])}, marks: {events}, refused: {status})',file=stream)
            kept+=1
    return kept,skipped
def u(n):return struct.pack('<I',n)
def encode(item):
    if isinstance(item,int):return u(item)
    if isinstance(item,bytes):return u(len(item))+item
    return u(len(item))+b''.join(bytes([x]) if x<254 else b'\xfe' if x==0xffffffff else b'\xff'+u(x) for x in item)

def selected(items):
    # One example per progress transition. Keep all distinct diagnostic
    # bodies, synthetic values and completed CST sequences.
    seen=set()
    for x in items:
        op,pos,tokens,text,f,rows,keys,names,ctx,s,k,g,result,out,events=x
        key=(op,f[0],s,g[0],k if k<=6 or s==0 else None,out,
             tuple(events[2::4]),f[20]==2, text if op==30 else None, names if op==20 else None, f[7] if op in (7,8,29) else None)
        if key in seen:continue
        seen.add(key)
        yield x
def emit(items, filename="frames.lsrk"):
    with open(filename,'w') as stream:
        for i,x in enumerate(items):
            raw=b''.join(map(encode,x))
            literal=''.join('\\x%02x'%c for c in raw)
            print(f'pub fn test_cs_view_op{x[0]}_{i}() -> bool:\n  return cs_view_request(data: b"{literal}")',file=stream)
def compare_exits(items,offsets):
    # The Rust functions can complete after the K frame has delegated to a
    # child. Match each direct K exit within the same raw or CST parse.
    statuses={int(k):name for k,name in re.findall(r'(\d+) => "(.*?)"',(here/'adapter/bridge.rs').read_text())}
    groups=[]
    for line in Path('exits.txt').read_text().splitlines():
        if line=='@':groups.append(Counter())
        else:groups[-1][line]+=1
    starts=list(map(int,Path('offsets.txt').read_text().splitlines()))
    assert len(groups)==len(starts)==2*len(Path('expected.out').read_bytes().splitlines())
    index=0
    count=0
    for i,(x,off) in enumerate(zip(items,offsets)):
        while index+1<len(starts) and starts[index+1]<=off:index+=1
        op,pos,tokens,text,f,rows,keys,names,ctx,s,k,g,result,out,events=x
        if 0<s<400: continue
        desc='ok' if s==0 else statuses[s]+' '+out.decode()
        if op==19 and s==0 and i+1<len(items) and items[i+1][0]==20 and items[i+1][9]==417:
            desc=statuses[417]+' '+items[i+1][13].decode()
        key=f'{op} {g[1]} {g[2]} {desc}'
        assert groups[index][key]>0,(index,key,groups[index])
        groups[index][key]-=1
        count+=1
    return count

def match(path,data):
    if data!=zlib.decompress((here/path).read_bytes()):
        raise SystemExit(f'changed {path}')
if __name__=='__main__':
    match('answers.zlib',Path('expected.out').read_bytes())
    match("calls.zlib",Path("calls.bin").read_bytes())
    match("refusals.zlib",Path("refusals.bin").read_bytes())
    short,unreplayed=emit_short()
    offsets=[]
    items=list(frames(offsets))
    counts=Counter(x[0] for x in items)
    assert sorted(counts)==list(range(1,31))
    exits=compare_exits(items,offsets)
    chosen=list(selected(items))
    emit(chosen)
    emit(items,"all.lsrk")
    result=dict(requests=len(items),selected=len(chosen),rust_exits=exits,per_op=counts,
                short_loans=short,short_loans_too_large=unreplayed)
    print(json.dumps(result))
    Path('traces.json').write_text(json.dumps(result))
