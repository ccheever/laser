def mask(actual,order):
    bits=sum(1 << order.index(v) for v in actual)
    assert actual==[v for i,v in enumerate(order) if bits>>i&1]
    return bits

def boolean(x):
    return 'true' if x else 'false'

def rgb(channels):
    return int.from_bytes(bytes(channels),'little')

def case(row,lit):
    kind,*r=row
    if kind=='launch':
        tag,dev,product,tree,a,b,extra,answer=r
        n=len(answer.encode())
        call=f'at_navigation_launch(kind: {tag},id: {lit(dev)},identifier: {lit(product)},tree: {lit(tree)},a: {lit(a)},b: {lit(b)},extra: {lit(extra)},edit dst: dst.as_mut_slice())'
        return f'var dst: FixedArray[u8,{n}]=fixed_new()\nreturn {call}=={n} and dst.as_slice().eq_at(0,{lit(answer)})'
    if kind=='route':
        routes,url,events,states=r
        import json
        data=dict(routes=routes,steps=[{'open':url}]+events,states=states)
        src=lit(json.dumps(data,separators=(',',':')))
        return f'var h: FixedArray[u32,131072]=fixed_new()\nreturn at_navigation_trace(src: {src},edit h: h.as_mut_slice())'
    if kind=='label':
        channels,pixels,(x,y,w,h),shown,bg,ink=r
        return f'return at_navigation_label(pixels: {lit(bytes(pixels))}, width: 3,height: 3,channels: {channels}, x0: {x},y0: {y},x1: {x+w},y1: {y+h}, shown: {boolean(shown)})=={rgb(bg)+(ink<<32)}'
    if kind=='attr':
        src,anchor,value,answer=r
        n=len((answer or '').encode())
        call=f'at_navigation_attributes(src: {lit(src)}, anchor: {lit(anchor)}, value: {lit(value)}, edit dst: buf.as_mut_slice())'
        check=f'{call}=={n} and buf.as_slice().eq_at(0,{lit(answer)})' if answer else f'{call}==-1'
        return f'var buf: FixedArray[u8,{max(1,n)}]=fixed_new()\nreturn {check}'
    if kind=='work':
        d,(p,t,v,u),errors=r
        expected=mask(errors,['parenting-bound','retirement-bound','visibility-bound','update-bound'])
        return f'return at_navigation_work(depth: {d}, parented: {p}, retired: {t}, visibility: {v}, updates: {u})=={expected}'
    if kind=='delta':
        series,answer=r
        n=len(series)
        code=[f'var seq: FixedArray[u64,{max(1,n)}]=fixed_new()',f'var dst: FixedArray[u64,{max(1,n)}]=fixed_new()','dst[0]=27']
        code+=[f'seq[{i}]={v}' for i,v in enumerate(series)]
        code.append(f'let status=at_navigation_deltas(counts: seq.as_slice().take({n}), edit dst: dst.as_mut_slice())')
        if answer is None: code.append('return status==-1 and dst[0]==27')
        else: code.append(f'return status=={n}'+''.join(f' and dst[{i}]=={v}' for i,v in enumerate(answer)))
        return '\n'.join(code)
    if kind=='near':
        style,x,y,expected=r
        return f'return at_navigation_near(a: {rgb(x)}, b: {rgb(y)}, limit: {[20,16][style]})=={boolean(expected)}'
    if kind=='margin':
        (w,h,y,b),points=r
        return 'var p: FixedArray[f64,14]=fixed_new()\n'+f'return at_navigation_margins(width: {w}, height: {h}, y: {y}, bar: {b}, edit points: p.as_mut_slice())'+''.join(f' and p[{i}]=={value}' for i,value in enumerate(sum(points,[])))
    if kind=='wake':
        obs,errors=r
        a,b=obs['walk']
        data=[a['clockWakes'],b['clockWakes'],a['clockRevision'],a['quietWakeRevision'],b['clockRevision']]
        present=sum(1<<i for i,v in enumerate(data) if v is not None)
        w,z,x,q,t=[v or 0 for v in data]
        labels=[boolean(row['labels'][0]['shown']) for row in [a,b]]
        expected=mask(errors,['the initial label is missing','the second wake did not change the label','the deadlines must fire in separate wakes','the first wake must not publish','the second wake must publish'])
        return f'return at_navigation_wake(initial: {labels[0]}, settled: {labels[1]}, valid: {present}, before: {w}, after: {z}, revision: {x}, quiet: {q}, final_rev: {t})=={expected}'
    raise ValueError(kind)

def policy(row,lit):
    path,ids,nodes,bindings,events,derives,pool,spans,text,flags,expected,table,command_text,dialogs,tabs,tab_count=row
    assert ids==[41,52,259,220,77,317,242,6,8,9,7,65]
    code=[f'var d: FixedArray[u32,{max(1,len(derives))}]=fixed_new()']
    code.extend(f'd[{i}]={x}' for i,x in enumerate(derives))
    args=[f'{key}: {lit(bytes.fromhex(val))}' for key,val in [('nodes',nodes),('bindings',bindings),('events',events),('pool',pool),('spans',spans),('text',text)]]
    args.insert(3,f'derives: d.as_slice().take({len(derives)})')
    args.extend(f'{key}: {boolean(value)}' for key,value in zip(['router','inspector','header','element'],flags))
    count=len(table)//8
    code.extend([f'let raw={lit(bytes.fromhex(table))}',f'var words: FixedArray[u32,{count}]=fixed_new()',
                 f'for i in 0..<{count}: words[i]=raw.read_u32_le(i*4)',
                 'var w: FixedArray[u64,1]=fixed_new()',
                 f'if cp_any_command(p: words.as_slice(),text: {lit(bytes.fromhex(command_text))},pool: {lit(bytes.fromhex(pool))},kind: 2,cursor: 0,edit dst: w.as_mut_slice())!={boolean(dialogs)}: return false',
                 f'let tabs={lit(bytes(tabs))}','var roots: u32=0',
                 'for i in 0..<tabs.len:\n\tif tabs[i]==1: roots+=1',
                 f'if roots!={tab_count}: return false'])
    code.append('let p=at_owner_policy('+','.join(args)+')')
    fields='enabled keep_height owner_keyboard regions inspector search_detail inset_padding dynamic_inset_padding scroll_credit reorder_credit element_scroll scroll_indicators scroll_completion routed'.split()
    assert len(expected)==len(fields)
    code.append('return '+' and '.join(f'p.{field}=={int(value)}' for field,value in zip(fields,expected)))
    return '\n'.join(code)
