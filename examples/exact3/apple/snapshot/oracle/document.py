"""Replay the writer on the exact public scene projections captured in Rust."""
import json

def tests(path):
    row=next(json.loads(x) for x in path.read_text().splitlines() if x.startswith('["document"'))
    _,wire,rects,header,hidden,order,info,text,sides,expected=row
    out=['@export_abi','pub fn test_apple_document() -> bool:', '\tfacets fuel']
    def add(s): out.append('\t'+s)
    def literal(value): return 'b"'+''.join('\\x%02x'%b for b in value)+'"'
    def data(name,values,kind='u32'):
        add(f'var {name}: FixedArray[{kind},{len(values)}]=fixed_new()')
        for i,v in enumerate(values):
            if v: add(f'{name}[{i}]={v}')
    data('header',header,'u64')
    for label,values in [('order',order),('info',info),('rects',rects),('hidden',hidden)]:
        data(label,values)
    add('var initial: FixedArray[u32,8]=fixed_new()')
    add('let none=initial.as_slice().take(0)')
    add(f'var rows: FixedArray[u32,{8+8*len(order)}]=fixed_new()')
    add(f'var geom: FixedArray[u32,{5*len(order)}]=fixed_new()')
    add(f'if apple_snapshot_apply(wire: {literal(wire)}, schema: {header[4]}, rects: rects.as_slice(), roles: none, removed: none, held: initial.as_slice(), prior: none, edit rows: rows.as_mut_slice(), edit geom: geom.as_mut_slice())!=0: return false')
    n=len(order)
    add('var held=AppleHeld(scene: 9, grid: 1, roots: 1, order: 0, all_nodes: 0, ready: 0, modals: 0, entries: 0, name: 0, error: 0)')
    add(f'var view: FixedArray[u32,{n}]=fixed_new()')
    add(f'var inputs: FixedArray[u32,{10*n}]=fixed_new()')
    add(f'var offsets: FixedArray[u32,{3*n}]=fixed_new()')
    add(f'var path: FixedArray[u32,{n}]=fixed_new()')
    def read(scene=9):
        return f'apple_snapshot_view(held:, scene: {scene}, header: header.as_slice(), rows: rows.as_slice(), edit order: view.as_mut_slice())'
    add(f'if {read(10)}: return false')
    for i in (0,1,5,7):
        add(f'header[{i}]+=1')
        add(f'if {read()}: return false')
        add(f'header[{i}]-=1')
    add('held.roots=0')
    add(f'if {read()}: return false')
    add('held.roots=1')
    add(f'if not {read()}: return false')
    for i,id in enumerate(order):
        add(f'if view[{i}]!={id}: return false')
        add(f'offsets[{3*i}]={id}')
        add(f'inputs[{10*i}]={hidden[i]}')
    # Interrupt each of the three private writers within a literal.
    # These are byte budgets, independent of the caller's output length.
    raw=expected.encode()
    def budget(name,begin,end):
        start=raw.index(begin)+len(begin)
        stop=raw.index(end,start)
        add(f'var {name}: Arena[u8]=arena_new({stop-start+1})')
    budget('partial_header',b'"header":',b',"roots":')
    add('if apple_snapshot_header(edit data: partial_header, header: header.as_slice()): return false')
    budget('partial_kind',b'"record":',b',"kind":')
    add('var tiny: Arena[u8]=arena_new(1)')
    record_start=raw.index(b'"record":')+len(b'"record":')
    kind=raw.index(b',"kind":',record_start)+len(b',"kind":')
    add(f'var kind_value: Arena[u8]=arena_new({kind-record_start})')
    for name in ['tiny','partial_kind','kind_value']:
        add(f'if apple_snapshot_record(edit data: {name}, rows: rows.as_slice(), geom: geom.as_slice(), info: info.as_slice(), p: 8, g: 0, j: 0): return false')
    budget('partial_name',b'"nodes":[',b',"name":')
    add(f'if apple_snapshot_nodes(edit data: partial_name, rows: rows.as_slice(), geom: geom.as_slice(), visible: hidden.as_slice(), order: order.as_slice(), info: info.as_slice(), text: {literal(text)}, labels: false): return false')
    start=raw.index(b'"points":[')+len(b'"points":[')
    first=raw[start:raw.index(b']',start)+1]
    sizes={1,2,len(first)-1,len(first)}
    for i,b in enumerate(first):
        if b==44: sizes.update((i,i+1))
    for size in sorted(sizes):
        add(f'var point{size}: Arena[u8]=arena_new({size})')
        add(f'if apple_snapshot_points(edit data: point{size}, rows: rows.as_slice(), geom: geom.as_slice(), order: order.as_slice(), offsets: offsets.as_slice(), paint: view.as_slice(), inputs: inputs.as_slice(), edit path: path.as_mut_slice()): return false')
    add(f'var buf: FixedArray[u8,{len(raw)+1}]=fixed_new()')
    add(f'buf[{len(raw)}]=99')
    add('var short: FixedArray[u32,1]=fixed_new()')
    call=f'apple_snapshot_document(header: header.as_slice(), rows: rows.as_slice(), geom: geom.as_slice(), visible: hidden.as_slice(), order: order.as_slice(), info: info.as_slice(), text: {literal(text)}, offsets: offsets.as_slice(), paint: view.as_slice(), inputs: inputs.as_slice(), sides: {literal(sides.encode())}, edit path: path.as_mut_slice(), edit dst: buf.as_mut_slice())'
    add('buf[0]=97')
    for name,length in [('header',7),('order',n-1),('info',11*n-1),('hidden',n-1),('geom',5*n-1),('view',n-1),('offsets',3*n-1),('inputs',10*n-1)]:
        loan=name+'.as_slice()'
        limited=call.replace(loan,loan+f'.take({length})')
        add(f'if {limited}!=-1 or buf[0]!=97: return false')
    limited=call.replace('path.as_mut_slice()','short.as_mut_slice()')
    add(f'if {limited}!=-1 or buf[0]!=97: return false')
    add(f'let size={call}')
    add(f'return size=={len(raw)} and buf[{len(raw)}]==99 and buf.as_slice().eq_at(0,{literal(raw)})')
    return '\n'.join(out)+'\n'
