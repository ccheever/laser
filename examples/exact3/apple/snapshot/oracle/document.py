"""Replay the writer on the exact public scene projections captured in Rust."""
import json
import struct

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
    def bits(v): return struct.unpack('<I',struct.pack('<f',v))[0]
    points=[v for x,y,id in json.loads(expected)['points'] for v in [bits(x),bits(y),-1 if id is None else id]]
    data('points',points,'i64')
    data('header',header,'u64')
    for label,values in [('order',order),('info',info),('rects',rects),('hidden',hidden)]:
        data(label,values)
    add('var initial: FixedArray[u32,8]=fixed_new()')
    add('let none=initial.as_slice().take(0)')
    add(f'var rows: FixedArray[u32,{8+8*len(order)}]=fixed_new()')
    add(f'var geom: FixedArray[u32,{5*len(order)}]=fixed_new()')
    add(f'if apple_snapshot_apply(wire: {literal(wire)}, schema: {header[4]}, rects: rects.as_slice(), roles: none, removed: none, held: initial.as_slice(), prior: none, edit rows: rows.as_mut_slice(), edit geom: geom.as_mut_slice())!=0: return false')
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
    for name in ['tiny','partial_kind']:
        add(f'if apple_snapshot_record(edit data: {name}, rows: rows.as_slice(), geom: geom.as_slice(), info: info.as_slice(), p: 8, g: 0, j: 0): return false')
    budget('partial_name',b'"nodes":[',b',"name":')
    add(f'if apple_snapshot_nodes(edit data: partial_name, rows: rows.as_slice(), geom: geom.as_slice(), visible: hidden.as_slice(), order: order.as_slice(), info: info.as_slice(), text: {literal(text)}, labels: false): return false')
    add(f'var buf: FixedArray[u8,{len(raw)+1}]=fixed_new()')
    add(f'buf[{len(raw)}]=99')
    add(f'let size=apple_snapshot_document(header: header.as_slice(), rows: rows.as_slice(), geom: geom.as_slice(), visible: hidden.as_slice(), order: order.as_slice(), info: info.as_slice(), text: {literal(text)}, points: points.as_slice(), sides: {literal(sides.encode())}, edit dst: buf.as_mut_slice())')
    add(f'return size=={len(raw)} and buf[{len(raw)}]==99 and buf.as_slice().eq_at(0,{literal(raw)})')
    return '\n'.join(out)+'\n'
