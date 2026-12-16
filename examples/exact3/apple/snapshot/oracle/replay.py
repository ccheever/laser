"""Compile stock traces into native and Wasm tests with one consumer per sequence."""
import json
from pathlib import Path

def tests(path):
    vectors=[json.loads(line) for line in path.read_text().splitlines() if not line.startswith('["document"')]
    # Keep the original sequence identities for the seeded fault set.
    vectors.sort(key=lambda row: row[0]=='foreign')
    groups=[]
    for row in vectors:
        if row[0]=='turn' and row[1]: groups[-1].append(row)
        else: groups.append([row])
    out=[]
    for index,seq in enumerate(groups):
        out.extend(['@export_abi',f'pub fn test_apple_shot_{index}() -> bool:','\tfacets fuel'])
        def line(s): out.append('\t'+s)
        def check(s): line('if not ('+s+'): return false')
        def flag(v): return str(v).lower()
        def buf(name,n):
            line(f'var {name}: FixedArray[u32, {max(n,1)}]=fixed_new()')
            return name+'.as_slice()'+('' if n else '.take(0)')
        def data(name,values):
            if not values: return 'empty.as_slice().take(0)'
            s=buf(name,len(values))
            for i,v in enumerate(values):
                if v: line(f'{name}[{i}]={v}')
            return s
        if seq[0][0]=='admission':
            _,role,value,info=seq[0]
            for desktop in (False,True):
                presented=info[1+desktop] if info else False
                check(f'apple_snapshot_presented(role: {flag(role)}, value: {value}, desktop: {flag(desktop)}, canvas: false)=={flag(presented)}')
            line('return true')
            continue
        empty=buf('empty',0)
        if seq[0][0]=='paint':
            _,wire,rects,ranks,order,points=seq[0]
            n=len(order)
            raw='b"'+''.join('\\x%02x'%x for x in wire)+'"'
            r=data('rects',rects)
            initial=buf('initial',8)
            rows=buf('rows',8+8*n)
            buf('geom',5*n)
            check(f'apple_snapshot_apply(wire: {raw}, schema: 61, rects: {r}, roles: {empty}, removed: {empty}, held: {initial}, prior: {empty}, edit rows: rows.as_mut_slice(), edit geom: geom.as_mut_slice())==0')
            line(f'var ranks: FixedArray[i64,{n}]=fixed_new()')
            for j,value in enumerate(ranks): line(f'ranks[{j}]={value}')
            for short in (0,1):
                buf('tmp'+str(short),8+8*n-short)
                buf('out'+str(short),n-short)
            line(f'var few: FixedArray[i64,{n-1}]=fixed_new()')
            for rank,storage,dst in [('few',0,0),('ranks',1,0),('ranks',0,1),('ranks',0,0)]:
                success=rank=='ranks' and not storage and not dst
                check(f'apple_snapshot_paint(rows: {rows}, ranks: {rank}.as_slice(), edit scratch: tmp{storage}.as_mut_slice(), edit dst: out{dst}.as_mut_slice())=={flag(success)}')
            for j,value in enumerate(order): check(f'out0[{j}]=={value}')
            buf('sides',10*n)
            buf('path',n)
            import struct
            def bits(v): return struct.unpack('<I',struct.pack('<f',v))[0]
            for x,y,id in sorted(set(map(tuple,points))):
                check(f'apple_snapshot_hit(rows: {rows}, geom: geom.as_slice(), offsets: {empty}, sides: sides.as_slice(), paint: out0.as_slice(), x: {bits(x)}, y: {bits(y)}, edit path: path.as_mut_slice())=={-1 if id is None else id}')
            line('return true')
            continue
        if seq[0][0]=='foreign':
            _,words,text=seq[0]
            item=data('row',words)
            buf('dst',9)
            check(f'apple_snapshot_visit(rows: {empty}, geom: {empty}, row: {item}, external: true, edit dst: dst.as_mut_slice())')
            for i,w in enumerate(words): check(f'dst[{i}]=={w}')
            payload='b"'+''.join('\\x%02x'%b for b in text)+'"'
            line('var pending=AppleRequest(operation: 0, session: 0, generation: 0, ticket: 0, handle: 0, start: 0, len: 0, flags: 0)')
            line('var emitted=AppleReorderRow(node: 0, role: 0, parent_list: 0, row_node: 0, flags: 0, index: 0, id_len: 0, row_y: 0, row_height: 0)')
            line(f'var loan: FixedArray[u8,{max(len(text),1)}]=fixed_new()')
            check(f'apple_snapshot_visit_reorders(edit pending:, session: 1, generation: 1, ticket: {index}, words: dst.as_slice(), text: {payload}, edit emitted:, edit payload: loan.as_mut_slice())')
            check(f'loan.as_slice().eq_at(0,{payload})')
            for i,field in enumerate('node role parent_list row_node flags index id_len row_y row_height'.split()):
                check(f'emitted.{field}=={words[i]}')
            check(f'pending.handle=={words[0]} and pending.start==0 and pending.len=={len(text)} and pending.flags=={words[6]}')
            line(f'let reply=AppleCompletion(operation: 310, session: 1, generation: 1, ticket: {index}, status: 0, handle: 0, count: 0)')
            check('apple_snapshot_finish(edit pending:, reply:)')
            line('return true')
            continue
        held=buf('start',8)
        authored=set()
        prior=empty
        count=0
        for step,row in enumerate(seq):
            points=row[0]=='points'
            if points:
                _,wire,rects,offsets,pairs,_,clips,digest,hits,sides,paint,src=row
                roles=removed=[]
                ok=True
                reason=''
                order=[9,0,1]
            else:
                _,_,wire,rects,roles,removed,ok,reason,order,observations,modal=row
            raw='b"'+''.join('\\x%02x'%x for x in wire)+'"'
            r=data('rects'+str(step),rects)
            a=data('roles'+str(step),roles)
            d=data('deleted'+str(step),removed)
            denial=0
            if 'does not present Canvas' in reason: denial=1
            elif 'does not present feed' in reason: denial=(1<<32)+1
            elif reason: assert 'has no parent' in reason,reason
            check(f'apple_snapshot_presentation(rects: {r}, roles: {a}, desktop: false, canvas: false, canvas_kind: 19, native: false, admission: false)=={denial}')
            if not denial:
                cap=count+len(rects)//5
                rows=buf(f'rows{step}',8+8*cap)
                geom=buf(f'geom{step}',5*cap)
                check(f'apple_snapshot_apply(wire: {raw}, schema: 61, rects: {r}, roles: {a}, removed: {d}, held: {held}, prior: {prior}, edit rows: rows{step}.as_mut_slice(), edit geom: geom{step}.as_mut_slice())=={0 if ok else 16}')
                if ok:
                    held,prior,count=rows,geom,len(order)
                    if wire[32]: authored.clear()
                    authored.update(roles[::2])
                    for t,id in zip(removed[::2],removed[1::2]):
                        if t in (0,3): authored.discard(id)
            order_view=buf(f'order{step}',len(order))
            check(f'apple_snapshot_walk(rows: {held}, hidden: {empty}, edit dst: order{step}.as_mut_slice())=={len(order)}')
            for i,v in enumerate(order): check(f'order{step}[{i}]=={v}')
            if points:
                off=buf('offsets',9)
                hit_sides=data('sides',sides)
                paint_order=data('paint',paint)
                buf('path',3)
                source='b"'+''.join('\\x%02x'%x for x in src)+'"'
                check(f'apple_snapshot_offsets(src: {source}, ids: {order_view}, edit dst: offsets.as_mut_slice())==0')
                expected={v[0]:v[1:] for v in offsets}
                for j,id in enumerate(order):
                    for k,val in enumerate([id]+expected.get(id,[0,0])):
                        check(f'offsets[{3*j+k}]=={val}')
                buf('xy',82)
                at=0
                for k,node in enumerate(order):
                    values=next((v[1:] for v in clips if v[0]==node),[])
                    clip=data(f'clip{k}',values)
                    n=41 if values else 25
                    check(f'apple_snapshot_observe(rows: {held}, geom: {prior}, offsets: {off}, id: {node}, clip: {clip}, edit dst: xy.as_mut_slice())=={2*n}')
                    for i,v in enumerate(sum(pairs[at:at+n],[])): check(f'xy[{i}]=={v}')
                    for i,h in enumerate(hits[at:at+n]):
                        check(f'apple_snapshot_hit(rows: {held}, geom: {prior}, offsets: {off}, sides: {hit_sides}, paint: {paint_order}, x: xy[{2*i}], y: xy[{2*i+1}], edit path: path.as_mut_slice())=={h}')
                    at+=n
                assert at==len(pairs)
                continue
            check(f'apple_snapshot_modal(geom: {prior})=={flag(modal)}')
            buf(f'aux{step}',len(order))
            for j,(node,parent,place,x,y,children,mask) in enumerate(observations):
                check(f'apple_snapshot_parent(rows: {held}, id: {node})=={parent}')
                check(f'apple_snapshot_place(order: {order_view}.take({len(order)}), id: {node})=={place}')
                check(f'apple_snapshot_extent(rows: {held}, geom: {prior}, id: {node}, width: 0, height: 0, edit stack: aux{step}.as_mut_slice())=={(y<<32)|x}')
                check(f'apple_snapshot_children(rows: {held}, id: {node}, edit dst: aux{step}.as_mut_slice())=={len(children)}')
                if len(children)>1:
                    buf(f'short{step}_{j}',1)
                    check(f'apple_snapshot_children(rows: {held}, id: {node}, edit dst: short{step}_{j}.as_mut_slice())=={len(children)}')
                    check(f'short{step}_{j}[0]=={children[0]}')
                for i,v in enumerate(children): check(f'aux{step}[{i}]=={v}')
                tables=data(f'tables{step}_{j}',[3] if node in authored else [])
                check(f'apple_snapshot_mask(tables: {tables}, template: 16)=={mask}')
        line('return true')
    return '\n'.join(out)+'\n'
