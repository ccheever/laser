"""Host completion scripts. Each step checks the exact request and publication."""
import struct
from replay import literal

def row(tag,payload):
    return struct.pack('<IB',1+len(payload),tag)+payload

def text(s):
    return row(1,s.encode())

def test_traces():
    def pair(k,v): return row(7,text(k)+text(v))
    plan=row(6,pair('z.json','Z')+pair('a.json','old')+pair('a.json','A'))
    wrong="dir must be the registry's real declarations directory"
    unknown=lambda f:f'unrecognised declaration entry dir/{f}; move it out of the declarations directory'
    drift=lambda f:f'exported declaration {f}.json is missing or drifted; run `cargo run -p exact-module-registry --bin export-declarations`'
    start=[1,2]
    end=(3,2)
    scan=start+[(3,0,'dir/a.json','a.json'),(4,0,'dir/a.json'),end]
    create=[6,7,8,9]
    io='dir: IO'
    scripts=[
        (0, start+[end, (5,0,'A'), (5,0,'Z')], 2, []),
        (0, scan+[(5,1,'IO'),(5,0,'x')], 2, [drift('a'),drift('z')]),
        (1, scan+create+create,2,[]),
        (1, scan+[(6,1,'exists'),6,(7,1,'IO'),8,(10,1,'ignored')],2,['a.json: exists','z.json: IO']),
        (1, scan+[6,7,8,(9,1,'cancelled'),10]+create,2,['a.json: cancelled']),
        (1, [(1,2)],0,[wrong]),
        (1, [(1,1,'IO')],0,[io]),
        (1, [1,(2,1,'IO')],0,[io]),
        (1, [1,2,(3,1,'IO')],0,[io]),
        (1, start+[(3,0,'dir/z.json','z.json'),(4,1,'IO')],0,[io]),
        (1, [1,2,(3,0,'dir/app.json','app.json'),(3,0,'dir/a.json','a.json'),(4,2,'dir/a.json'),end],0,[unknown('app.json'),unknown('a.json')]),
        (1, [1,2,(3,0,'dir/b','b'),(3,1,'IO')],0,[io]),
        (2, scan,0,[]),
        (2, [1,2,(3,0,'dir/app.json','app.json'),end],0,[unknown('app.json')])]
    # Each ordinary integer denotes a successful completion. A tuple carries
    # the completion status, observed data and optional raw entry name.
    for i,(mode,steps,count,errors) in enumerate(scripts):
        script=[(0,0)]+[x if isinstance(x,tuple) else (x,0) for x in steps]
        want=row(6,b''.join(text(e) for e in errors))
        yield 'step',f'''@export_abi
pub fn test_fs_{i}() -> bool:
  facets no_gc, fuel
  let plan={literal(plan)}
  var st: FixedArray[u32,6]=fixed_new()
  var errs: FixedArray[u8,{max(128,len(want))}]=fixed_new()
  var tmp: FixedArray[u8,5]=fixed_new()
'''+''.join(step(mode,item,nxt[0]) for item,nxt in zip(script,script[1:]+[(11,0)]))+f'''  return st[2]=={count} and st[3]=={len(want)} and errs.as_slice().eq_at(0,{literal(want)})
'''

def step(mode,item,nxt):
    op,status,data,name=(*item,'','')[:4]
    code=f'''  if mr_step(s: plan, dir: b"dir", mode: {mode}, completed: {op}, status: {status}, name: b"{name}", data: b"{data}", edit state: st.as_mut_slice(), edit errors: errs.as_mut_slice(), edit tmp: tmp.as_mut_slice())!={nxt}: return false
'''
    if nxt in [5,6]:
        code+='  if st[2]==1 and st[1]!=51: return false\n  if st[2]==2 and st[1]!=5: return false\n'
    if nxt==6:
        code+='  if st[5]!=5: return false\n  if st[2]==1 and not tmp.as_slice().eq_at(0,b"a.tmp"): return false\n  if st[2]==2 and not tmp.as_slice().eq_at(0,b"z.tmp"): return false\n'
    return code
    # Additional cases are in boundaries.lsrk.
