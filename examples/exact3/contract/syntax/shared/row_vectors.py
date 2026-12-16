"""Exercise the joint publication layout through the public K lease API."""
from pathlib import Path
from file_data import *

root_owner=row(118,0)
ordinary=row(118,1)
region=row(118,2,0xffffffff,255)
parent=row(199,0,0)
outer=row(119,0,message,none,none)
inner=row(119,0,name,parent,s)
captured=row(205,0,number,ordinary)
args=row(204,0,name,captured)
owner_index=row(207,0,region,1)
request=row(206,0,name,owner_index)
body=row(203,0,name,sequence(outer,inner))
tagged=row(176,0,0xffffffff,1)
first=row(180,0,0x100000000)
owned=row(116,0,name,message,s,none)
shown=row(116,0,message,name,t,boolean)
thunk=row(117,0,name,number,region,1,t)
expanded=row(115,0,component,sequence(thunk),sequence(root_owner,ordinary,region),
             sequence(outer,inner),sequence(body),sequence(0,1),sequence(1),
             sequence(args),sequence(tagged),sequence(owned,shown),sequence(request),
             sequence(first),sequence(name))
same=row(2,0,1,1,2,7,103)
write=row(70,0,s,name,t,0,t,none)
result=row(172,0,message,s)
replace=row(70,0,s,name,s,3,s,result)
pair=row(186,0,t,write)

def offset(node, field=0):
    return rows[node*4+2]+field

path=Path("document_tests.lsrk")
imports='''from "locations.lsrk" import CsSpanEntry
from "writes.lsrk" import CsWriteMap, cs_writes_begin, cs_writes_set, cs_writes_get, cs_writes_read
'''
path.write_text(imports+path.read_text())
with path.open("a") as out:
    def emit(line):print(line,file=out)
    emit('''
@export_abi
pub fn cs_probe_rows(mode: u32) -> u32:''')
    for key,items,ty in [('rows',rows,32),('cells',cells,64),('ranges',ranges,32),
                         ('edges',edges,32),('kinds',kinds,8)]:
        emit(f'  var {key}: FixedArray[u{ty}, {len(items)}]=fixed_new()')
        data=b''.join(i.to_bytes(ty//8,'little') for i in items)
        emit(f'  let raw_{key}={literal(data)}')
        read=f'raw_{key}.read_u{ty}_le(i*{ty//8})' if ty>8 else f'raw_{key}[i]'
        emit(f'  for i in 0..<{len(items)}: {key}[i]={read}')
    access="lease:, edit entries:, cells: cells.as_slice(), edit writes:"
    child="lease:, edit entries:, edit links:"
    emit(f'''  var entries: Arena[CsAstEntry]=arena_new(0)
  var links: Arena[CsAstEdge]=arena_new(0)
  var writes: Arena[CsSpanEntry]=arena_new(0)
  if mode==1: cells[{offset(region,1)}]=256
  if mode==2: cells[{offset(inner,1)}]={ordinary}
  if mode==3: cells[{offset(expanded,4)}]={fields[26]}
  if mode==4: cells[{offset(owner_index)}]={thunk}
  if mode==5: cells[{offset(write,3)}]=4
  if mode==6: rows[{ordinary*4+1}]=3
  if mode==7: rows[{outer*4}]=202
  if mode==8: ranges[{2*name}]=2
  var lease=cs_ast_open(generation: 5, edit entries:, edit links:, rows: rows.as_slice(), cells: cells.as_slice(), ranges: ranges.as_slice(), kinds: kinds.as_slice(), edges: edges.as_slice(), text: b"Atag")
  if mode>0:
    if lease.generation==0: return 42
    return 1
  if lease.generation==0: return 2
  if cs_ast_child({child}, node: {expanded}, field: 7, index: 0)!={args}: return 3
  if cs_ast_child({child}, node: {body}, field: 1, index: 1)!={inner}: return 4
  if cs_ast_field(lease:, edit entries:, cells: cells.as_slice(), node: {first}, field: 0)!=4294967296: return 5
  let map=cs_writes_begin(lease:)
  if not cs_writes_read(map:, {child}, cells: cells.as_slice(), edit writes:, pair: {pair}): return 6
  if cs_writes_read(map:, {child}, cells: cells.as_slice(), edit writes:, pair: {write}): return 7
  if not cs_writes_set(map:, {access}, key: {s}, value: {write}): return 8
  if cs_writes_get(map:, {access}, key: {same})!={write}: return 9
  if not cs_writes_set(map:, {access}, key: {same}, value: {replace}): return 10
  if writes.len!=2: return 11
  let head=writes.at(0)
  if head.key!={s} or head.value!={replace}: return 12
  if cs_writes_get(map:, {access}, key: {t})!={write}: return 13
  if cs_writes_set(map:, {access}, key: {s}, value: {s}): return 14
  if cs_writes_set(map:, {access}, key: {number}, value: {write}): return 15
  if cs_writes_set(map:, {access}, key: {s}, value: lease.rows): return 16
  if cs_writes_get(map:, {access}, key: lease.rows)!=4294967295: return 17
  lease.revision=1
  if cs_writes_get(map:, {access}, key: {t})!=4294967295: return 18
  lease.revision=0
  lease.generation=0
  if cs_ast_field(lease:, edit entries:, cells: cells.as_slice(), node: {first}, field: 0)!=4294967295: return 20
  lease.generation=6
  if cs_writes_set(map:, {access}, key: {s}, value: {write}): return 19
  return 42

fn test_cs_rows() -> bool:
  for i in 0..<9:
    if cs_probe_rows(mode: i)!=42: return false
  return true''')
