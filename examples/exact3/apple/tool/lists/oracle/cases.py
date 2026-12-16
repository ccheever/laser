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
    raise ValueError(kind)
