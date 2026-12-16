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
