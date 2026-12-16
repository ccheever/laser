"""Generate two independent File leases, with different IDs and allocation order."""
from pathlib import Path
src=['''from "document.lsrk" import CsAstLease, CsAstEntry, CsAstEdge, cs_ast_open, cs_file_publish, cs_ast_stage, cs_ast_commit, cs_ast_release
from "equality.lsrk" import cs_expr_equal, cs_file_cleared_equal

@export_abi
pub fn cs_probe_equal(mode: u32) -> u32:''']
emit=src.append
N=0xffffffff
for side in ('a','b'):
    rows,cells,ranges,edges,kinds=[],[],[],[],[]
    def row(kind,*args,tag=0):
        rows.extend([kind,tag,len(cells),len(cells)+len(args)])
        cells.extend(args)
        return len(rows)//4-1
    def seq(*args):
        ranges.extend([len(edges),len(edges)+len(args)])
        kinds.append(1)
        edges.extend(args)
        return len(kinds)-1
    def word(start,n):
        ranges.extend([start,start+n])
        kinds.append(0)
        return len(kinds)-1
    if side=='b':
        row(2,0,0,0,0,0)
        seq()
    empty=seq()
    name=word(0,3)
    copy=word(3,3)
    s=row(2,2,1,7,10,1)
    t=row(2,2,1,7,10,12)
    l=row(58,name,s,tag=7)
    r=row(58,copy,t,tag=7)
    n=row(58,0,s)
    z=row(58,1<<63,t)
    x=row(58,seq(l,n),s,tag=5)
    y=row(58,seq(r,z),t,tag=5)
    ty=row(38,s,tag=7)
    fn=row(24,name,empty,ty,x,s)
    first=row(175,0,seq(row(173,s,t)))
    last=row(175,N,empty)
    pairs=seq(first,last) if side=='a' else seq(last,first)
    names=row(16,empty,empty,empty,empty,row(17,pairs),N,N)
    design=row(109,copy,copy,copy,18,1,N,N)
    fields=[empty]*29
    fields[0]=names
    for i in [1,15,16,27]:fields[i]=N
    if side=='a':
        fields[16]=design
        fields[17]=seq(design)
    fields[20]=seq(fn)
    root=row(20,*fields)
    def offset(node):return rows[node*4+2]
    for key,items,width in [('rows',rows,32),('c',cells,64),('r',ranges,32),('e',edges,32),('k',kinds,8),('t',list(b'foofoo'),8)]:
        var=side+key
        raw=''.join('\\x%02x'%i for j in items for i in j.to_bytes(width//8,'little'))
        emit(f'  let raw_{var}=b"{raw}"')
        emit(f'  var {var}: FixedArray[u{width}, {len(items)}]=fixed_new()')
        read=f'raw_{var}.read_u{width}_le(i*{width//8})' if width>8 else f'raw_{var}[i]'
        emit(f'  for i in 0..<{len(items)}: {var}[i]={read}')
    if side=='b':
        emit(f'''  bc[{offset(s)+4}]=33
  bc[{offset(n)}]=9223372036854775808
  if mode==1: bc[{offset(s)+3}]=11
  if mode==2: bt[2]=65
  if mode==3: bc[{offset(n)}]=1
  if mode==4: bc[{offset(root)+20}]={empty}
  if mode==5: bc[{offset(first)}]=8
  if mode==6: bc[{offset(n)}]=9221120237041090560
  if mode==7: bc[{offset(fn)+3}]={y}
  if mode==8: bc[{offset(t)+1}]=99
  if mode==9: bc[{offset(fn)+3}]={l}
  if mode==10: bc[{offset(root)+16}]={design}
  if mode==11: bc[{offset(root)+17}]={pairs}
  if mode==12: brows[{l*4+1}]=1
  if mode==13: bc[{offset(fn)}]={copy}
  if mode==14: bc[{offset(s)}]=4
  if mode==15: bc[{offset(s)+2}]=9''')
    emit(f'''  var {side}entries: Arena[CsAstEntry]=arena_new(0)
  var {side}links: Arena[CsAstEdge]=arena_new(0)
  var {side}=cs_ast_open(generation: {root}, edit entries: {side}entries, edit links: {side}links, rows: {side}rows.as_slice(), cells: {side}c.as_slice(), ranges: {side}r.as_slice(), kinds: {side}k.as_slice(), edges: {side}e.as_slice(), text: {side}t.as_slice())''')
    if side=='b':
        emit('''  if mode==11:
    if b.generation==0: return 42
    return 4''')
    emit(f'''  if not cs_file_publish(edit lease: {side}, edit entries: {side}entries, edit links: {side}links, cells: {side}c.as_slice(), root: {root}, diagnostics: {side}e.as_slice().take(0)): return {root}''')
emit(f'''  if mode==16 or mode==17:
    var replacement: u32={r}
    if mode==17: replacement={n}
    if not cs_ast_stage(lease: b, edit entries: bentries, generation: b.generation, revision: b.revision, node: {l}, replacement:): return 6
    if not cs_ast_commit(edit lease: b, edit entries: bentries, edit links: blinks): return 7
  if mode==18:
    if not cs_ast_release(edit lease: b): return 8
  let expr=cs_expr_equal(lease: b, edit entries: bentries, cells: bc.as_slice(), ranges: br.as_slice(), edges: be.as_slice(), text: bt.as_slice(), left: {x}, right: {y})
  if expr!=(mode==0 or mode==4 or mode==5 or mode==7 or mode==9 or mode==10 or mode==13 or mode==16): return 9
  if cs_expr_equal(lease: b, edit entries: bentries, cells: bc.as_slice(), ranges: br.as_slice(), edges: be.as_slice(), text: bt.as_slice(), left: {fn}, right: {fn}): return 10
  if mode==6 and cs_expr_equal(lease: b, edit entries: bentries, cells: bc.as_slice(), ranges: br.as_slice(), edges: be.as_slice(), text: bt.as_slice(), left: {n}, right: {n}): return 11
  let same=cs_file_cleared_equal(a:, edit left: aentries, ac: ac.as_slice(), ar: ar.as_slice(), ae: ae.as_slice(), at: at.as_slice(), b:, edit right: bentries, bc: bc.as_slice(), br: br.as_slice(), be: be.as_slice(), bt: bt.as_slice())
  if same!=(mode==0 or mode==7 or mode==10 or mode==13 or mode==16): return 12
  return 42

fn test_cs_equality() -> bool:
  for i in 0..<19:
    if cs_probe_equal(mode: i)!=42: return false
  return true''')
Path("equality_tests.lsrk").write_text('\n'.join(src)+'\n')
