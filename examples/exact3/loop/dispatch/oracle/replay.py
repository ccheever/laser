import struct

def lit(data):
    if isinstance(data,str): data=data.encode()
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'

def words(xs, fmt='I'):
    return lit(struct.pack('<'+str(len(xs))+fmt,*xs))

def boolean(b):
    return str(b).lower()

def unpack(text,span):
    start=span>>32
    return text.encode()[start:start+(span&0xffffffff)].decode()

def body(tag,*args):
    if tag=='closure':
        after,seeds,keep,visits=args
        rows,edges=[],[]
        for group in after:
            rows.append(len(edges)<<32|len(group))
            edges.extend(group)
        yield f'return lo_dispatch_case(rr:{words(rows,"Q")},ee:{words(edges)},ss:{words(seeds)},answer:{lit(bytes(keep))},visits:{visits})'
    if tag=='commands':
        w,text,titles,platform,tier,groups=args
        labels=[unpack(text,x) for x in titles]
        ids=[unpack(text,w[5+i*28]) for i in range(w[0])]
        want=[]
        for name,members in groups:
            want.extend([labels.index(name),len(members)]+[ids.index(m) for m in members])
        yield f'return lo_dispatch_groups(data:{words(w,"Q")}, names:{words(titles,"Q")}, text:{lit(text)}, platform:{platform}, tier:{tier}, want:{words(want)})'
    if tag=='text':
        tier,subset,n,full,label,directory=args
        yield 'var dst:FixedArray[u8,96]=fixed_new()'
        for is_dir,want in enumerate([label,directory]):
            yield f'if lo_dispatch_text(tier:{tier},directory:{boolean(bool(is_dir))},subset:{boolean(subset)},count:{n},full:{full},edit dst:dst.as_mut_slice())!={len(want)}: return false'
            yield f'if not dst.as_slice().eq_at(0,{lit(want)}): return false'
        yield 'return true'
    if tag=='worker':
        s,reason,browsers=args
        yield 'var dst:FixedArray[u8,256]=fixed_new()'
        yield f'if lo_dispatch_worker_error(reason:{lit(s)},edit dst:dst.as_mut_slice())!={len(reason)}: return false'
        yield f'return dst.as_slice().eq_at(0,{lit(reason)}) and lo_dispatch_one_browser()=={browsers}'
    if tag=='runs':
        tier,daily,yes=args
        yield f'return lo_dispatch_runs(tier:{tier},daily:{boolean(daily)})=={boolean(yes)}'
    if tag in ('processor','parse','setting','wrapper'):
        s,result=args
        yield f'return lo_dispatch_{tag}({lit(s)})=={boolean(result)}'
    if tag=='error':
        s,status,phase=args
        yield f'return lo_dispatch_error(reason:{lit(s)},phase:false)=={status} and lo_dispatch_error(reason:{lit(s)},phase:true)=={phase}'
    if tag=='limits':
        a,b,c,m,p,h,x,y=args
        yield 'var dst:FixedArray[u64,2]=fixed_new()'
        yield f'if not lo_dispatch_limits(declared:{a},wall:{b},build:{c},measured:{boolean(m)},publisher:{boolean(p)},catalogue:{boolean(h)},edit dst:dst.as_mut_slice()): return false'
        yield f'return dst[0]=={x} and dst[1]=={y}'
    if tag=='select':
        w,text,pos,shell,names,platform,tier,answer=args
        ids=[unpack(text,w[5+i*28]) for i in range(w[0])]
        err=answer if isinstance(answer,str) else ''
        chosen,flags,stem=([],[],'') if err else answer
        indices=[ids.index(s) for s in chosen]
        spans=[w[5+i*28] for i in indices]
        ends=[]
        joined=b''
        for flag in flags:
            joined+=flag.encode()
            ends.append(len(joined))
        yield f'return lo_dispatch_request(data:{words(w,"Q")},text:{lit(text)},pp:{words(pos)},shell:{lit(bytes(shell))},names:{words(names,"Q")},platform:{platform},tier:{tier},err:{lit(err)},indices:{words(indices)},flags:{lit(joined)},lengths:{words(ends)},stem:{lit(stem or "")},ids:{words(spans,"Q")})'
