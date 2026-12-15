"""Replay part and value tables emitted by the original private case generators."""
import json,os,pathlib,sys
s=pathlib.Path(os.environ['S'])
with (s/'partv.lsrk').open('w') as out:
 out.write((s/'full.lsrk').read_text())
 for i,line in enumerate((s/sys.argv[1]/'parts.txt').read_text().splitlines()):
  v=json.loads(line)
  values,ok=v[:2]
  assert len(v)==(14 if values else 29)
  out.write(f"""
pub fn test_sr_parts_{i}() -> bool:
	facets no_gc, fuel
	var list: Arena[srResource]=arena_new(0)
	var ranges: Arena[srRange]=arena_new(0)
	var parts: Arena[srPart]=arena_new(0)
	var b: Arena[u8]=arena_new(0)
""")
  def push(arena,expr):
   out.write(f'\tif not {arena}.push({expr}): return false\n')
  for j in (2,5):
   push('list',f'srResource(id: {v[j]},identity: 0,end: {v[j+1]},referenced: {v[j+2]},base: 0,size: 0)')
  for j in (8,11):
   push('ranges',f'srRange(id: {v[j]},offset: {v[j+1]},size: {v[j+2]},kind: {1-values})')
  for j,p in enumerate(range(14,len(v),5)):
   file,at,n,first,last=v[p:p+5]
   push('b',first)
   push('b',last)
   push('parts',f'srPart(run: {j//2},first: {2*j},n: 1,last: {2*j+1},m: 1,file: {file},offset: {at},size: {n},sum: 0,rows: 0,deletes: 0,values: 0,named: 0)')
   push('ranges',f'srRange(id: {file},offset: {at},size: {n},kind: 0)')
  out.write(f'\treturn (sr_apart(list: list,ranges: ranges,values: {str(bool(values)).lower()}) and sr_intervals(b: b,parts: parts))=={str(bool(ok)).lower()}\n')
