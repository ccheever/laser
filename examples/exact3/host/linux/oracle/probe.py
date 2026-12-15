"""Replay all vectors and private checks for one file in a kmutate copy."""
from check import Path, d, laser, replay, run, sources
from tempfile import TemporaryDirectory
import json
import re
import sys

groups={
    'host':('session','host_boundaries host_choices pass_limit session_requests publication session turn pictures paint_limits'),
    'paint':('progress','paint_boundaries geometry paint_order walk faces paint_limits session_requests'),
    'answer':('reply','mail once reply_bounds'),
    'bdf':('atlas','compile bdf_refusal bdf_edges build_edges bad_fonts'),
    'typing':('edit','edits device stroke tab'),
    'pointer':('hit','contact release pointer_edges'),
    'frame':('review guard draw inner ppm colour snap contains','frame_bounds collapsed decimal frame_extra short_rows intersection_words'),
    'font':('review glyph scale width wrap','font_bounds widest measure_limits'),
    'keymap':('key','keymap_bounds'),
    'keys':('bit held chord name','key_bounds dynamic_words'),
    'remote':('review remote','remote_bounds'),
}
def packed(rows):
    # Same comparisons as replay. Group by tuple shape so the compiler
    # need only emit one loop for hundreds of identical call sites.
    from check import literal
    from collections import defaultdict
    def word(n): return (int(n)&0xffffffff).to_bytes(4,'big')
    def blob(arg):
        v=bytes.fromhex(arg[1:])
        return word(len(v))+v
    groups=defaultdict(list)
    for row in rows:
        kind,*a=row.split()
        if kind=='glyph':
            groups[kind].append(word(a[0])+word(a[1])+b''.join(int(v).to_bytes(2,'little') for v in a[2:]))
        elif kind=='wrap': groups[kind].append(word(a[1])+word(a[2])+blob(a[0])+blob(a[3]))
        elif kind=='width': groups[kind].append(word(a[1])+blob(a[0]))
        elif kind=='contains':
            groups[kind].append(b''.join(map(word,a[:4]))+bytes([x=='true' for x in a[4:]]))
        elif kind in ('draw','inner'):
            groups['draw'].append(word(a[0] if kind=='draw' else 6)+blob('x'+a[-2])+blob('x'+a[-1]))
        elif kind=='remote':
            groups[kind].append(word(a[0])+word(int(a[1])>>32)+word(a[1])+word(len(a)-6)+b''.join(map(word,a[2:])))
        else: raise ValueError(kind)
    bodies={
        "contains": """    let w=as_i32(lx_test_word(data: t,i: 0))
    let h=as_i32(lx_test_word(data: t,i: 1))
    let x=as_i32(lx_test_word(data: t,i: 2))
    let y=as_i32(lx_test_word(data: t,i: 3))
    if lx_empty(w:,h:)!=(t[16]==1): return false
    if lx_contains(l: 1,t: 2,w:,h:,x:,y:)!=(t[17]==1): return false
    p+=18""",
        "draw": """    let n=lx_test_word(data: t,i: 1)
    let args=t.tail(8)
    let rest=args.tail(n)
    let m=lx_test_word(data: rest,i: 0)
    let expect=rest.tail(4)
    if not lx_test_draw(op: lx_test_word(data: t,i: 0),args: args.take(n),expected: expect.take(m)): return false
    p+=12+n+m""",
        "glyph": """    let next=t.tail(8)
    if not lx_test_glyph(c: lx_test_word(data: t,i: 0),advance: lx_test_word(data: t,i: 1),expected: next.take(36)): return false
    p+=44""",
        "width": """    let n=lx_test_word(data: t,i: 1)
    let next=t.tail(8)
    if lx_width(next.take(n))!=lx_test_word(data: t,i: 0): return false
    p+=8+n""",
        "wrap": """    let n=lx_test_word(data: t,i: 2)
    let next=t.tail(12)
    let other=next.tail(n)
    let m=lx_test_word(data: other,i: 0)
    let expected=other.tail(4)
    if not lx_test_wrap(s: next.take(n),limit: lx_test_word(data: t,i: 0),mode: lx_test_word(data: t,i: 1),expected: expected.take(m)): return false
    p+=16+n+m""",
        "remote": """    let n=lx_test_word(data: t,i: 3)
    var v: FixedArray[i32,24]=fixed_new()
    let size=n+4
    for j in 0..<size:
      v[j]=as_i32(lx_test_word(data: t,i: j+4))
    let data=v.as_slice()
    let stops=data.tail(4)
    let expect=(as_u64(lx_test_word(data: t,i: 1))<<32)|as_u64(lx_test_word(data: t,i: 2))
    if lx_nearest(d: lx_test_word(data: t,i: 0),x: v[0],y: v[1],w: v[2],h: v[3],stops: stops.take(n))!=expect: return false
    p+=32+4*n""",
    }
    tests=[]
    for kind,values in groups.items():
        count=5 if kind=="draw" else 48
        for index in range(0,len(values),count):
            data=literal('x'+b''.join(values[index:index+count]).hex())
            tests.append(f'''
pub fn test_lx_pack_{kind}_{index}() -> bool:
  facets fuel
  let bytes={data}
  var p: u32=0
  while p<bytes.len:
    let t=bytes.tail(p)
{bodies[kind]}
  return p==bytes.len
''')
    return ''.join(tests)

def probe(name):
    kinds, extra=groups[name]
    rows=[line for line in Path("oracle/vectors.txt").read_text().splitlines()
          if line.split()[0] in kinds.split()]
    assert rows
    batch=[r for r in rows if r.split()[0] in {"width","wrap","glyph","remote","contains","draw","inner"}]
    plain=[r for r in rows if r.split()[0] not in {"width","wrap","glyph","remote","contains","draw","inner"}]
    full=sources()+"\n"+replay("\n".join(plain))+packed(batch)
    # Resolve the dependency closure from the actual joined source. Mutations
    # change a callee or body in the copy, never a precompiled test object.
    decls={m[1]:m[0] for m in re.finditer(
        r"^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+).*\n(?:  .*\n)*",full,re.M)}
    roots=["test_lx_"+str(i) for i in range(len(plain))]+["test_lx_"+n for n in extra.split()]
    roots.extend(k for k in decls if k.startswith("test_lx_pack_"))
    count=len(roots)
    need=set()
    while roots:
        key=roots.pop()
        if key in need: continue
        need.add(key)
        roots.extend(set(re.findall(r"\b\w+\b",decls[key])).intersection(decls)-need)
    assert any(x in need for x in re.findall(r"^(?:pub )?fn (\w+)",Path(name+".lsrk").read_text(),re.M))
    with TemporaryDirectory(dir=d) as td:
        src=Path(td)/"probe.lsrk"
        src.write_text("\n".join(body for k,body in decls.items() if k in need))
        result=json.loads(run(laser,"test",src,"--json"))
        assert result["ok"] and result["passed"]==count,result
        print(result)
if __name__=="__main__":
    probe(sys.argv[1])
