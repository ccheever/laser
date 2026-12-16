from pathlib import Path
from file_data import *

with Path("document_tests.lsrk").open("a") as out:
    def emit(line):print(line,file=out)
    emit('''
@export_abi
pub fn cs_probe_file(mode: u32) -> u32:''')
    for key,items,ty,pad in [('rows',rows,32,4),('cells',cells,64,29),('ranges',ranges,32,48),
                            ('edges',edges,32,4),('fields',fields,64,0),('errors',errors,32,0)]:
        emit(f'  var {key}: FixedArray[u{ty}, {len(items)+pad}]=fixed_new()')
        data=b''.join(i.to_bytes(ty//8,'little') for i in items)
        emit(f'  let raw_{key}={literal(data)}')
        emit(f'  for i in 0..<{len(items)}: {key}[i]=raw_{key}.read_u{ty}_le(i*{ty//8})')
    emit(f'''  var entries: Arena[CsAstEntry]=arena_new(0)
  var links: Arena[CsAstEdge]=arena_new(0)
  var frames: Arena[CsVisitStep]=arena_new(0)
  var ids: FixedArray[u32, 12]=fixed_new()
  var kinds: FixedArray[u8, {len(kinds)+24}]=fixed_new()
  let raw={literal(kinds)}
  for i in 0..<raw.len: kinds[i]=raw[i]
  let text=b"Atag"
  if mode==1: rows[0]=999
  if mode==2: cells[18]=99
  var lease=cs_ast_open(generation: 51, edit entries:, edit links:, rows: rows.as_slice().take({len(rows)}), cells: cells.as_slice().take({len(cells)}), ranges: ranges.as_slice().take({len(ranges)}), kinds: kinds.as_slice().take({len(kinds)}), edges: edges.as_slice().take({len(edges)}), text:)
  if mode==1 or mode==2:
    if lease.generation==0: return 42
    return 1
  if lease.generation!=51: return 2
  if mode==3:
    if not cs_file_publish(edit lease:, edit entries:, edit links:, cells: cells.as_slice(), root: 4294967295, diagnostics: errors.as_slice()): return 3
    if cs_file_error(lease:, edit links:, index: 0)!={early} or lease.root!=4294967295: return 4
    return 42
  if mode==4: fields[26]={fields[20]}
  if mode==5: errors[1]={function}
  var built=false
  if mode<6:
    built=cs_file_finish(edit lease:, edit entries:, edit links:, edit rows: rows.as_mut_slice(), edit cells: cells.as_mut_slice(), ranges: ranges.as_slice().take({len(ranges)}), kinds: kinds.as_slice().take({len(kinds)}), edges: edges.as_slice().take({len(edges)}), text:, fields: fields.as_slice(), diagnostics: errors.as_slice())
  else:
    var decls: Arena[CsDeclaration]=arena_new(0)
    if cs_file_add(edit declarations: decls, field: 29, id: 0): return 27
    if not cs_file_add(edit declarations: decls, field: 26, id: {component}): return 28
    if not cs_file_add(edit declarations: decls, field: 0, id: {names}): return 29
    if not cs_file_add(edit declarations: decls, field: 20, id: {function}): return 30
    if mode==7 and not cs_file_add(edit declarations: decls, field: 0, id: {names}): return 31
    if mode==8 and not cs_file_add(edit declarations: decls, field: 26, id: {function}): return 32
    if mode==9:
      if cs_file_collect(edit lease:, edit entries:, edit links:, edit rows: rows.as_mut_slice().take_mut({len(rows)}), edit cells: cells.as_mut_slice(), edit ranges: ranges.as_mut_slice(), edit kinds: kinds.as_mut_slice(), edit edges: edges.as_mut_slice(), text:, edit declarations: decls, diagnostics: errors.as_slice()): return 35
      if kinds[{len(kinds)}]!=0 or lease.root!=4294967295: return 36
      return 42
    built=cs_file_collect(edit lease:, edit entries:, edit links:, edit rows: rows.as_mut_slice(), edit cells: cells.as_mut_slice(), edit ranges: ranges.as_mut_slice(), edit kinds: kinds.as_mut_slice(), edit edges: edges.as_mut_slice(), text:, edit declarations: decls, diagnostics: errors.as_slice())
  if mode==4 or mode==5 or mode==7 or mode==8:
    if not built and lease.root==4294967295 and lease.errors==0: return 42
    return 5
  if not built: return 6
  let err=cs_file_diagnostic(lease:, edit entries:, edit links:, cells: cells.as_slice(), index: 0)
  if err.node!={early} or err.code!={message} or err.message!={name} or err.span!={s}: return 33
  if cs_statement_children(lease:, edit entries:, edit links:, node: {branch}, edit dst: ids.as_mut_slice())!=1 or ids[0]!={then}: return 34
  let summary=cs_file_read(lease:, edit entries:, edit links:)
  if summary.root!={len(rows)//4} or summary.functions!=1 or summary.components!=1 or summary.errors!=3: return 7
  if cs_file_error(lease:, edit links:, index: 0)!={early}: return 8
  if cs_file_error(lease:, edit links:, index: 1)!={tie}: return 9
  if cs_file_error(lease:, edit links:, index: 2)!={late}: return 10
  if cs_file_error(lease:, edit links:, index: 3)!=4294967295: return 11
  var stale=lease
  stale.errors=4
  if cs_file_error(lease: stale, edit links:, index: 3)!=4294967295: return 37
  // Edges for appended rows can follow the diagnostic list.
  if not links.push(CsAstEdge(field: 1, index: 0, child: {number})): return 38
  if cs_file_error(lease:, edit links:, index: 3)!=4294967295: return 39
  let func=cs_file_declaration(lease:, edit entries:, edit links:, field: 20, index: 0)
  if func!={function} or cs_function_body(lease:, edit entries:, edit links:, node: func)!={number}: return 12
  let app=cs_file_declaration(lease:, edit entries:, edit links:, field: 26, index: 0)
  if app!={component} or cs_component_view(lease:, edit entries:, edit links:, node: app, index: 0)!={node}: return 13
  if cs_file_expressions(lease:, edit entries:, edit links:, edit ids: ids.as_mut_slice())!=4: return 14
  if ids[0]!={number} or ids[1]!={boolean} or ids[2]!={number} or ids[3]!={boolean}: return 15
  if cs_file_statements(lease:, edit entries:, edit links:, edit ids: ids.as_mut_slice())!=2 or ids[0]!={branch} or ids[1]!={then}: return 16
  if cs_file_attributes(lease:, edit entries:, edit links:, edit ids: ids.as_mut_slice())!=1 or ids[0]!={attr}: return 17
  if cs_file_expressions(lease:, edit entries:, edit links:, edit ids: ids.as_mut_slice().take_mut(3))!=4294967295: return 18
  var walk=cs_visit_begin(lease:, edit frames:, node: app)
  if cs_visit_next(lease:, edit entries:, edit links:, edit frames:, edit visit: walk)!=app: return 19
  if not cs_ast_stage(lease:, edit entries:, generation: 51, revision: 0, node: {number}, replacement: {boolean}): return 20
  if not cs_ast_commit(edit lease:, edit entries:, edit links:): return 21
  if cs_visit_next(lease:, edit entries:, edit links:, edit frames:, edit visit: walk)!=4294967295 or walk.failed==0: return 22
  let site=cs_ast_span(lease:, edit entries:, cells: cells.as_slice(), node: {number})
  if site.source_id!=7 or site.occurrence!=9: return 23
  if cs_ast_child(lease:, edit entries:, edit links:, node: {number}, field: 1, index: 0)!={s}: return 24
  if cs_ast_child(lease:, edit entries:, edit links:, node: {branch}, field: 1, index: 0)!={then}: return 25
  if cs_ast_child(lease:, edit entries:, edit links:, node: {branch}, field: 2, index: 0)!=4294967295: return 26
  return 42

pub fn test_cs_live_file() -> bool:
  for i in 0..<10:
    if cs_probe_file(i)!=42: return false
  return true''')
