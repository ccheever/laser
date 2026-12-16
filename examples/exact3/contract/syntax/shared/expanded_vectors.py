"""Generate a document with a nested host command and a scoped match."""
from pathlib import Path
from file_data import *

host=word(4,9)
other=word(9,14)
command=row(51,2,host,empty,s)
cond=row(51,7,boolean,sequence(command),sequence(then),s)
caller=row(49,0,other,empty,empty,sequence(cond),t)
state=row(41,0,name,number,s)
call=row(54,1,message,empty,empty,t)
def component_row(view):
    return row(39,0,name,empty,empty,empty,0,sequence(state),empty,empty,empty,empty,sequence(caller),
               empty,empty,empty,empty,empty,sequence(view),params,anatomy,members,t)
original=component_row(call)
expanded=component_row(node)
pattern=row(80,0,none,name,sequence(name,message))
arm=row(81,0,pattern,boolean,s)
outcome=row(79,0,name,0,number)
match=row(58,18,boolean,outcome,sequence(arm),s)
let=row(58,22,name,number,match,t)
arrow=row(58,21,sequence(message,name),let,s)
module=row(139,0,name,message,name,name,1,empty,empty,none,empty,name,1,2,message,0,name,none,1,0,1,name,t)
fields[22]=sequence(module)
fields[26]=sequence(original,component)
root=row(20,0,*fields)
with Path('expanded_tests.lsrk').open('w') as out:
    def emit(s): print(s,file=out)
    emit('''from "document.lsrk" import CsAstLease, CsAstEntry, CsAstEdge, CsVisitStep, CsFileVisit, cs_ast_open, cs_file_publish, cs_ast_stage, cs_ast_commit
from "expanded.lsrk" import CsExpandedView, CsOwnerView, CsOwnedView, CsInstanceView, CsThunkView, CsModuleView, CsScopedOperand, CsRetainedCall, cs_owner, cs_owner_equal, cs_expanded_begin, cs_expanded_live, cs_expanded_publish, cs_expanded_instance, cs_instance_add, cs_expanded_owner, cs_thunk_put, cs_expanded_thunk, cs_expanded_visit, cs_expanded_next, cs_expanded_module, cs_scoped_operand, cs_operand_binding, cs_expanded_refuse, cs_expanded_error, cs_expanded_retain, cs_expanded_call
from "calls.lsrk" import CsAmbiguous, cs_ambiguous

@export_abi
pub fn cs_probe_expanded(mode: u32) -> u32:''')
    for key,items,ty in [('rows',rows,32),('cells',cells,64),('ranges',ranges,32),('edges',edges,32),('kinds',kinds,8)]:
        emit(f'  var {key}: FixedArray[u{ty}, {len(items)}]=fixed_new()')
        data=b''.join(i.to_bytes(ty//8,'little') for i in items)
        emit(f'  let raw_{key}={literal(data)}')
        read=f'raw_{key}.read_u{ty}_le(i*{ty//8})' if ty>8 else f'raw_{key}[i]'
        emit(f'  for i in 0..<{len(items)}: {key}[i]={read}')
    emit(f'''  var entries: Arena[CsAstEntry]=arena_new(0)
  var links: Arena[CsAstEdge]=arena_new(0)
  var instances: Arena[CsInstanceView]=arena_new(0)
  var owners: Arena[CsOwnedView]=arena_new(0)
  var thunks: Arena[CsThunkView]=arena_new(0)
  var errors: Arena[u32]=arena_new(0)
  var calls: Arena[CsRetainedCall]=arena_new(0)
  var found: Arena[CsAmbiguous]=arena_new(0)
  let text=b"Atagfocusfocus"
  if mode==3: cells[{rows[command*4+2]}]={name}
  var lease=cs_ast_open(generation: 8, edit entries:, edit links:, rows: rows.as_slice(), cells: cells.as_slice(), ranges: ranges.as_slice(), kinds: kinds.as_slice(), edges: edges.as_slice(), text:)
  if not cs_file_publish(edit lease:, edit entries:, edit links:, cells: cells.as_slice(), root: {root}, diagnostics: edges.as_slice().take(0)): return 1
  let count=cs_ambiguous(lease:, edit entries:, edit links:, cells: cells.as_slice(), ranges: ranges.as_slice(), text:, edit found:)
  if mode==3:
    if count!=0: return 2
  else:
    if count!=1: return 3
    let a=found.at(0)
    if a.node!={command} or a.name!={host} or a.span!={s} or a.what!=0 or a.declared!={t} or a.owner!={name}: return 4
  if not cs_ast_stage(lease:, edit entries:, generation: 8, revision: 0, node: {boolean}, replacement: {arrow}): return 5
  if cs_ast_commit(edit lease:, edit entries:, edit links:): return 6
  if not cs_ast_stage(lease:, edit entries:, generation: 8, revision: 0, node: {boolean}, replacement: {number}): return 7
  if not cs_ast_commit(edit lease:, edit entries:, edit links:): return 8
  var view=cs_expanded_begin(lease:, edit entries:, edit links:, cells: cells.as_slice(), edit instances:, edit owners:, mode:, capture_callers: false)
  if mode==4:
    if view.generation==0: return 42
    return 9
  if view.original!={original} or view.file!={root} or view.owners!=2 or view.instances!=1: return 10
  let own=cs_expanded_owner(view:, lease:, edit owners:, field: 5, index: 0)
  if own.node!={state} or own.owner.kind!=0 or own.instance!=0: return 11
  let action=cs_expanded_owner(view:, lease:, edit owners:, field: 10, index: 0)
  if action.node!={caller}: return 12
  if cs_instance_add(edit view:, lease:, edit entries:, cells: cells.as_slice(), edit instances:, component: {component}, parent: 1, span: {t})!=4294967295: return 13
  if cs_instance_add(edit view:, lease:, edit entries:, cells: cells.as_slice(), edit instances:, component: {component}, parent: 0, span: {t})!=1: return 14
  let instance=cs_expanded_instance(view:, lease:, edit instances:, index: 1)
  if instance.component!={component} or instance.parent!=0 or instance.name!={name}: return 15
  if (instance.span=={t})!=(mode==0 or mode==3): return 16
  let owner=cs_owner(kind: 2, tag: 19, arm: 1)
  var item=CsThunkView(name: {message}, expr: {let}, owner:, instance: 1, span: {t})
  if not cs_thunk_put(edit view:, lease:, edit entries:, kinds: kinds.as_slice(), edit thunks:, index: 0, item:): return 17
  item.expr={match}
  if not cs_thunk_put(edit view:, lease:, edit entries:, kinds: kinds.as_slice(), edit thunks:, index: 0, item:): return 18
  let thunk=cs_expanded_thunk(view:, lease:, edit thunks:, index: 0)
  if thunk.expr!={match} or thunk.instance!=1 or thunk.owner.tag!=19 or not cs_owner_equal(a: thunk.owner, b: owner): return 19
  if cs_owner_equal(a: thunk.owner, b: cs_owner(kind: 2, tag: 19, arm: 0)): return 20
  for i in 0..<4:
    let operand=cs_scoped_operand(lease:, edit entries:, edit links:, cells: cells.as_slice(), node: {match}, index: i)
    if i==0 and operand.expr!={boolean}: return 21
    if i==1 and operand.expr!={number}: return 22
    if i==2:
      if operand.pattern!={pattern} or operand.expr!={boolean}: return 23
      if cs_operand_binding(lease:, item: operand, ranges: ranges.as_slice(), edges: edges.as_slice(), index: 1)!={message}: return 24
    if i==3 and operand.expr!=4294967295: return 25
  let bound=cs_scoped_operand(lease:, edit entries:, edit links:, cells: cells.as_slice(), node: {let}, index: 1)
  if bound.single!={name} or bound.expr!={match}: return 26
  let lambda=cs_scoped_operand(lease:, edit entries:, edit links:, cells: cells.as_slice(), node: {arrow}, index: 0)
  if cs_operand_binding(lease:, item: lambda, ranges: ranges.as_slice(), edges: edges.as_slice(), index: 0)!={message}: return 27
  if not cs_expanded_refuse(edit view:, lease:, edit entries:, edit errors:, error: {late}): return 28
  if not cs_expanded_refuse(edit view:, lease:, edit entries:, edit errors:, error: {early}): return 29
  if cs_expanded_error(view:, lease:, edit errors:, index: 0)!={late}: return 30
  if cs_expanded_retain(edit view:, lease:, edit entries:, cells: cells.as_slice(), edit calls:, node: {call}, instance: 0)!=(mode==2): return 31
  let kept=cs_expanded_call(view:, lease:, edit calls:, index: 0)
  if mode==2 and (kept.node!={call} or kept.name!={message} or kept.span!={t}): return 32
  if cs_expanded_publish(edit view:, lease:, edit entries:, edit links:, edit owners:, root: {component}): return 33
  if not cs_expanded_publish(edit view:, lease:, edit entries:, edit links:, edit owners:, root: {expanded}): return 34
  if cs_thunk_put(edit view:, lease:, edit entries:, kinds: kinds.as_slice(), edit thunks:, index: 0, item:): return 35
  let module=cs_expanded_module(view:, lease:, edit entries:, edit links:, cells: cells.as_slice(), index: 0)
  if module.node!={module} or module.kind!=1 or module.handler!={message}: return 36
  var frames: Arena[CsVisitStep]=arena_new(0)
  for i in 0..<2:
    let original=i==0
    var walk=cs_expanded_visit(view:, lease:, edit frames:, original:)
    var saw=false
    while walk.depth>0:
      let id=cs_expanded_next(view:, lease:, edit entries:, edit links:, edit frames:, edit visit: walk, original:)
      if walk.failed!=0: return 37
      if id=={call} or id=={node}:
        if original!=(id=={call}): return 38
        saw=true
    if not saw: return 39
  if not cs_ast_commit(edit lease:, edit entries:, edit links:): return 40
  if cs_expanded_live(view:, lease:): return 41
  return 42

fn test_cs_expansion() -> bool:
  for i in 0..<5:
    if cs_probe_expanded(mode: i)!=42: return false
  return true''')
