"""Compile stock traces into native and Wasm tests with one consumer per sequence."""
import json
from pathlib import Path

def tests(path):
    vectors=[json.loads(line) for line in path.read_text().splitlines()]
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
        if seq[0][0]=='ax':
            _,order,roles,none,expected,required,_=seq[0]
            assert len(order)==len(roles)
            live=data('live',order)
            role=data('roles',roles)
            buf('selected',len(order))
            line('var cache: FixedArray[AppleHeld,1]=fixed_new()')
            check(f'apple_snapshot_retain(edit cache: cache.as_mut_slice(), live: true, count: {len(order)})')
            check(f'apple_snapshot_cached(cache: cache.as_slice(), live: true)=={len(order)}')
            check(f'apple_snapshot_accessible(cache: cache.as_slice(), order: {live}, roles: {role}, none: {none}, edit dst: selected.as_mut_slice())=={len(expected)}')
            for i,v in enumerate(expected): check(f'selected[{i}]=={v}')
            for size in [0,required-1,required,required+1]:
                check(f'apple_snapshot_copy_bytes(required: {required}, capacity: {size})=={0 if size<required else required}')
            line('return true')
            continue
        if seq[0][0]=='foreign':
            _,words,text=seq[0]
            item=data('row',words)
            buf('dst',9)
            check(f'apple_snapshot_visit(rows: {empty}, geom: {empty}, row: {item}, external: true, edit dst: dst.as_mut_slice())')
            for i,w in enumerate(words): check(f'dst[{i}]=={w}')
            line('return true')
            continue
        held=buf('start',8)
        if seq[0][0]=='turn':
            line('var cache: FixedArray[AppleHeld,1]=fixed_new()')
        authored=set()
        prior=empty
        count=0
        for step,row in enumerate(seq):
            points=row[0]=='points'
            if points:
                _,wire,rects,offsets,pairs,_,clips,digest=row
                roles=removed=[]
                ok=True
                reason=''
                order=[9,0,1]
            else:
                _,_,wire,rects,roles,removed,ok,reason,order,observations,modal,reading,hidden=row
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
                off=data('offsets',sum(offsets,[]))
                buf('xy',82)
                at=0
                for k,node in enumerate(order):
                    values=next((v[1:] for v in clips if v[0]==node),[])
                    clip=data(f'clip{k}',values)
                    n=41 if values else 25
                    check(f'apple_snapshot_observe(rows: {held}, geom: {prior}, offsets: {off}, id: {node}, clip: {clip}, edit dst: xy.as_mut_slice())=={2*n}')
                    for i,v in enumerate(sum(pairs[at:at+n],[])): check(f'xy[{i}]=={v}')
                    at+=n
                assert at==len(pairs)
                continue
            # Use the Rust scene's inert facts, keyed by node ID. Slot
            # order can differ from both traversals after publication.
            if ok:
                word=lambda i:int.from_bytes(bytes(wire[i:i+4]),'little')
                start=56+word(40)*20+word(44)*12
                roots=[word(start+i*4) for i in range(word(36))]
                children=data('children'+str(step),roots)
                buf('roots'+str(step),len(roots))
                check(f'apple_snapshot_publish(edit cache: cache.as_mut_slice(), scene: 1, grid: 2, children: {children}, count: {len(roots)}, entries: 0, edit roots: roots{step}.as_mut_slice())')
                for i,v in enumerate(roots): check(f'roots{step}[{i}]=={v}')
            for live,expected in [(False,order),(True,reading)]:
                query=f'apple_snapshot_cached(cache: cache.as_slice(), live: {flag(live)})'
                if ok or step==0:
                    check(query+'== -1')
                    check(f'apple_snapshot_retain(edit cache: cache.as_mut_slice(), live: {flag(live)}, count: {len(expected)})')
                check(query+f'=={len(expected)}')
            mask=buf('hide'+str(step),len(order))
            for node in hidden:
                line(f'hide{step}[apple_snapshot_index(rows: {held}, id: {node})]=1')
            buf('live'+str(step),len(order))
            check(f'apple_snapshot_walk(rows: {held}, hidden: {mask}, edit dst: live{step}.as_mut_slice())=={len(reading)}')
            for i,v in enumerate(reading): check(f'live{step}[{i}]=={v}')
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
