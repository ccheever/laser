"""Compile stock traces into native and Wasm tests with one consumer per sequence."""
import json
from pathlib import Path

def tests(path):
    vectors=[json.loads(line) for line in path.read_text().splitlines()]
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
        held=buf('start',8)
        prior=empty
        count=0
        for step,row in enumerate(seq):
            points=row[0]=='points'
            if points:
                _,wire,rects,offsets,pairs,_=row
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
            check(f'apple_snapshot_presentation(rects: {r}, roles: {a}, desktop: false, canvas: false)=={denial}')
            if not denial:
                cap=count+len(rects)//5
                rows=buf(f'rows{step}',8+8*cap)
                geom=buf(f'geom{step}',5*cap)
                check(f'apple_snapshot_apply(wire: {raw}, rects: {r}, roles: {a}, removed: {d}, held: {held}, prior: {prior}, edit rows: rows{step}.as_mut_slice(), edit geom: geom{step}.as_mut_slice())=={0 if ok else 16}')
                if ok:
                    held,prior,count=rows,geom,len(order)
            order_view=buf(f'order{step}',len(order))
            check(f'apple_snapshot_walk(rows: {held}, hidden: {empty}, edit dst: order{step}.as_mut_slice())=={len(order)}')
            for i,v in enumerate(order): check(f'order{step}[{i}]=={v}')
            if points:
                off=data('offsets',sum(offsets,[]))
                buf('xy',82)
                for k,node in enumerate(order):
                    check(f'apple_snapshot_observe(rows: {held}, geom: {prior}, offsets: {off}, id: {node}, clip: {empty}, edit dst: xy.as_mut_slice())==50')
                    for i,v in enumerate(sum(pairs[25*k:25*(k+1)],[])): check(f'xy[{i}]=={v}')
                continue
            check(f'apple_snapshot_modal(geom: {prior})=={flag(modal)}')
            buf(f'aux{step}',len(order))
            for j,(node,parent,place,x,y,children,mask) in enumerate(observations):
                check(f'apple_snapshot_parent(rows: {held}, id: {node})=={parent}')
                check(f'apple_snapshot_place(order: {order_view}.take({len(order)}), id: {node})=={place}')
                check(f'apple_snapshot_extent(rows: {held}, geom: {prior}, id: {node}, width: 0, height: 0, edit stack: aux{step}.as_mut_slice())=={(y<<32)|x}')
                check(f'apple_snapshot_children(rows: {held}, id: {node}, edit dst: aux{step}.as_mut_slice())=={len(children)}')
                for i,v in enumerate(children): check(f'aux{step}[{i}]=={v}')
                tables=data(f'tables{step}_{j}',[3 for n in roles[::2] if ok and n==node])
                check(f'apple_snapshot_mask(tables: {tables}, template: 16)=={mask}')
        line('return true')
    return '\n'.join(out)+'\n'
