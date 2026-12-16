def raw(hexdata):
    return 'b"'+''.join(f'\\x{b:02x}' for b in bytes.fromhex(hexdata))+'"'


def array(code,name,values,ty='u64'):
    n=len(values)
    code.append(f'var {name}: FixedArray[{ty},{max(n,1)}]=fixed_new()')
    for i,value in enumerate(values):
        code.append(f'{name}[{i}]={value}')
    return f'{name}.as_slice().take({n})'


def case(kind,args,lit):
    code=[]
    if kind=='save':
        a,b,deep,status,tag,path,x,y=args
        return [f'return gc_tools_save_case(a: {raw(a)}, b: {raw(b)}, deep: {deep}, status: {status}, section: {tag}, x: {lit(x)}, y: {lit(y)})']
    if kind=='watch':
        shape,tick,how,a,b,x,y=args
        had,has=str(x!='-').lower(),str(y!='-').lower()
        x,y=('' if v=='-' else v for v in (x,y))
        return [f'return gc_tools_watch_case(shape: {raw(shape)}, tick: {tick}, how: {how}, had: {had}, has: {has}, a: {raw(a)}, b: {raw(b)}, x: {lit(x)}, y: {lit(y)})']
    if kind=='clip': 
        params = ', '.join(f'{name}: {lit(value)}' for name,value in zip('abxy',args))
        return [f'return gc_tools_compare_clip({params})']
    if kind=='order':
        names=['seed','beginning','ticks','events','skip','section','answer']
        return ['return gc_tools_order_case('+', '.join(f'{n}: {a}' for n,a in zip(names,args))+')']
    if kind=='streak':
        return [f'return gc_tools_streak_case(size: {args[0]}, alternate: {args[1]}, expected: {args[2]})']
    if kind in ('tie','warning'):
        if kind=='tie':
            at,winner,other,detail,count,text=args
            def entity(s):
                i,g=map(int,s.split('v'))
                return i+(g<<32)
            a,b,k,name=entity(winner),entity(other),0,''
        else:
            k,at,name,count,text=args
            a,b,detail=(1,70004,'') if k=='1' else (5,0,'\x04\0\0\0fire')
        return [f'return gc_tools_warn_case(kind: {k}, at: {lit(at)}, name: {lit(name)}, detail: {lit(detail)}, a: {a}, b: {b}, count: {count}, expected: {lit(text)})']
    assert kind=='awake' 
    ticks,kinds,mail,confirmed,m,t,a,empty,groups,x,y,u,v=args
    ticks=array(code,'tickets',ticks.split(',') if ticks else [])
    kinds=lit(''.join(chr(int(i)) for i in kinds))
    mail=array(code,'mail',mail.split(',') if mail else [])
    groups=groups.split(',') if groups else []
    count=len(groups)
    code+=['var at: FixedArray[u64,8]=fixed_new()','var counts: FixedArray[u32,8]=fixed_new()',
           f'let r=gc_sim_why_awake(marked: {m}, running: {t}, args: {a}, ticks: {ticks}, arguments: {kinds}, messages: {mail}, cues: {mail}, confirmed: {confirmed}, edit at: at.as_mut_slice(), edit counts: counts.as_mut_slice())',
           f'if r.status!=0 or r.marked!={m} or r.tracks!={t} or r.arguments!={a} or r.input!={count}: return false',
           f'if r.messages_new!={x} or r.messages_ready!={y} or r.cues_new!={u} or r.cues_ready!={v}: return false']
    for i,pair in enumerate(groups):
        tick,n=pair.split('=')
        code.append(f'if at[{i}]!={tick} or counts[{i}]!={n}: return false')
    code.append(f'return gc_awake_is_empty(marked: {m}, input: {count}, messages_new: {x}, messages_ready: {y}, cues_new: {u}, cues_ready: {v}, tracks: {t}, arguments: {a})=={empty}')
    return code
