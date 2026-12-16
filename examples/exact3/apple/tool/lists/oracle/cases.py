def array(name, ty, xs):
    body=[f'var {name}: FixedArray[{ty},{max(1,len(xs))}]=fixed_new()']
    body.extend(f'{name}[{i}]={x}' for i,x in enumerate(xs))
    return body, f'{name}.as_slice().take({len(xs)})'

def render(kind,args):
    if kind == 'walk':
        scenario,cold,url,dev,mode,paths,frames,pos,flags,rails,integer,expected,err=args
        a,p=array('p','u32',paths)
        b,f=array('f','u32',frames)
        c,x=array('x','f64',pos)
        d,r=array('r','f64',rails)
        offset=str(mode=='offset').lower()
        resize=str(scenario=='resize').lower()
        return a+b+c+d+[f'return at_lists_qualify(paths: {p}, frames: {f}, positions: {x}, flags: {flags}, offset: {offset}, resize: {resize}, rails: {r}, integer_offsets: {str(integer).lower()})=={expected}']
    if kind in ('counts','sessions','corpus'):
        body,t=array('x','u64',args[0])
        values=f'calls: {t}, present: {args[1]}' if kind=='counts' else t
        return body+[f'return at_lists_{kind}({values})=={args[-2]}']
    if kind=='parent':
        count,scene,writes,result,err=args
        a,s=array('s','u64',scene)
        b,w=array('w','u64',writes)
        return a+b+[f'return at_lists_parenting(parented: {count}, scene: {s}, writes: {w})=={result}']
    if kind=='requests':
        lhs,rhs,left,right,diff,errors=args
        body=[]
        params=[]
        for name,rows in [('a',lhs),('b',rhs)]:
            items,values=[],[]
            for key,ids in rows.items():
                items.extend([int(key),len(values),len(ids)])
                values.extend(ids)
            for var,xs in [(name,items),(name+'v',values)]:
                lines,t=array(var,'u32',xs)
                body.extend(lines)
                params.append(var+': '+t)
        body+=['var totals: FixedArray[u64,2]=fixed_new()',f'var d: FixedArray[u32,{max(1,len(lhs))}]=fixed_new()',
               'let n=at_lists_requests('+', '.join(params)+', edit totals: totals.as_mut_slice(), edit differences: d.as_mut_slice())',
               f'if n!={len(diff)} or totals[0]!={left} or totals[1]!={right}: return false']
        return body+[f'if d[{i}]!={x}: return false' for i,x in enumerate(diff)]+['return true']
    raise ValueError(kind)
