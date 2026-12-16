from pathlib import Path

def lit(h):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(h))+'"'

def control(kind,extra,want):
    present='true' if kind=='1' else 'false'
    count=[0,0,3,1][int(kind)]
    diag='retry' if kind=='2' else ''
    yield f'var buf:FixedArray[u8,{len(want)//2}]=fixed_new()'
    yield f'var p=as_u32(and_control(has:{present},lo:0x3736353433323130,hi:0x6665646362613938,notices:{count},diagnostic:b"{diag}",edit dst:buf.as_mut_slice()))'
    yield 'var ids:FixedArray[u64,2]=fixed_new()'
    yield 'ids[0]=6'
    yield 'ids[1]=7'
    calls=[]
    if kind=='2':
        calls=[(1,0,4,'b"/"','b""',0),(0,3,5,lit(extra),'b""',0),(3,1,0,'b""','b""',2)]
    if kind=='3':calls=[(2,extra,18446744073709551615,lit("c3a9"),'b"try again"',0)]
    for k,c,s,t,f,l in calls:
        yield f'p+=as_u32(and_notice(kind:{k},code:{c},sequence:{s},text:{t},fix:{f},unrun:ids.as_slice().take({l}),edit dst:buf.as_mut_slice().tail_mut(p)))'
    yield f'return p=={len(want)//2} and buf.as_slice().eq_at(0,{lit(want)})'

def case(kind,v):
    if kind=='measure':
        txt,size,width,a,b,c=v
        yield 'var m:FixedArray[u32,3]=fixed_new()'
        yield f'if not and_measure(text:{lit(txt)},size:f32_from_bits({size}),width:f32_from_bits({width}),zeros:3,edit metrics:m.as_mut_slice()): return false'
        yield f'return m[0]=={a} and m[1]=={b} and m[2]=={c}'
    elif kind=='signed':
        n,nonneg,pos=v
        if n=='-9223372036854775808':
            yield 'let bits:u64=0x8000000000000000'
            n='as_i64(bits)'
        yield f'return and_signed(value:{n},positive:false)=={nonneg} and and_signed(value:{n},positive:true)=={pos}'
    elif kind=='kind':
        present,tag,want,ok=v
        yield f'return and_handle(present:{present},kind:{tag},want:{want},shared:false,same:true)=={ok}'
    elif kind=='borrow':
        free,live,close,ok=v
        yield f'return (and_borrow(available:{free},live:{live},close:{close})=={3 if close=="true" else 0})=={ok}'
    elif kind=='release':
        staged,seq,digest,want=v
        yield 'var dst:FixedArray[u8,192]=fixed_new()'
        yield f'let n=and_release(staged:{staged},seq:{seq},digest:{lit(digest)},edit dst:dst.as_mut_slice())'
        yield f'return n=={len(want)//2} and dst.as_slice().eq_at(0,{lit(want)})'
    elif kind=='viewport':
        w,h,d,f,ok=v
        yield 'var dst:FixedArray[u32,3]=fixed_new()'
        yield f'return and_viewport(width:f32_from_bits({w}),height:f32_from_bits({h}),density:f32_from_bits({d}),scale:f32_from_bits({f}),edit dst:dst.as_mut_slice())=={ok}'
    elif kind=='settle':
        rev,g,lo,hi,want,epoch,ok,live=v
        yield 'var state=AndroidState(low:0,high:0,recovery:0)'
        yield f'let valid=and_revision(state:state,live:true,revision:{rev},low:{lo},high:{hi})'
        yield f'let action=and_settle(revision:{rev},generation:{g},want:{want},epoch:{epoch},ok:false)'
        yield 'var released=false'
        yield 'if valid and action!=0: released=and_posted(edit state:state,success:true,ok:action==1,whole:true)'
        yield f'return released=={ok} and (not released)=={live}'
    elif kind=='input':
        recover,h,want=v
        yield 'var state=AndroidState(low:0,high:0,recovery:0)'
        yield f'state.recovery={recover}'
        yield f'var code=as_u32(and_input(s:{lit(h)},state:state)>>32)'
        yield 'if code==0: code=5'
        yield 'var dst:FixedArray[u8,128]=fixed_new()'
        yield f'return and_message(code:,edit dst:dst.as_mut_slice())=={len(want)//2} and dst.as_slice().eq_at(0,{lit(want)})'
    elif kind=='control':
        yield from control(*v)
    elif kind=='range':
        yield f'return and_range(array:{v[0]},count:{v[1]})=={v[2]}'
    elif kind=='slop':
        yield f'return f64_to_bits(and_slop(f64_from_bits({v[0]})))=={v[1]}'
    elif kind=='haptic':
        yield f'return and_haptic({v[0]})=={v[1]}'
    elif kind=='hex':
        yield 'var id:FixedArray[u8,32]=fixed_new()'
        yield 'var other:FixedArray[u8,32]=fixed_new()'
        yield f'let r=and_digest(manifest:b"{v[0]}",blob:b"",both:false,edit id:id.as_mut_slice(),edit digest:other.as_mut_slice())'
        yield f'return r==0 and id.as_slice().eq_at(0,{lit(v[1])})' if v[1] else 'return r==1'
    elif kind=='wire':
        if v[0]=='huge':
            yield 'var huge:FixedArray[u8,70000]=fixed_new()'
            yield f'return vector_validate_runtime_wire(huge.as_slice())=={v[1]}'
        else:
            yield f'return vector_validate_runtime_wire({lit(v[0])})=={v[1]}'
    elif kind=='targets':
        rows=v[1].split(';') if v[1] else []
        yield f'let s={lit(v[0])}'
        yield 'var r:FixedArray[AndroidTarget,8]=fixed_new()'
        yield f'if and_target_slots(s)<{len(rows)}: return false'
        yield f'if and_targets(s:,edit rows:r.as_mut_slice())!={len(rows)}: return false'
        for k,row in enumerate(rows):
            *nums,label=row.split(',')
            for field,w in zip(['x','y','series','point'],nums):yield f'if r[{k}].{field}!={w}: return false'
            yield f'if r[{k}].length!={len(label)//2} or not s.eq_at(r[{k}].start,{lit(label)}): return false'
        yield 'return true'
    elif kind=='scrub':
        xs,p,want=v
        values=xs.split(',') if xs else []
        yield f'var a:FixedArray[u32,{max(len(values),1)}]=fixed_new()'
        for j,x in enumerate(values):yield f'a[{j}]={x}'
        yield f'return and_scrub(xs:a.as_slice().take({len(values)}),pointer:f32_from_bits({p}))=={want}'
    else:raise ValueError(kind)

def tests(only=None):
    for i,row in enumerate(Path('oracle/vectors.tsv').read_text().splitlines()):
        kind,*v=row.split('\t')
        if only and kind not in only:continue
        yield f'@export_abi\nfn test_{kind}_{i}() -> bool:\n\tfacets no_gc, fuel'
        for line in case(kind,v): yield '\t'+line
        yield ''

if __name__=='__main__':
    from join import join
    print(join())
    print('\n'.join(tests()).expandtabs(2))
