def array(code,name,values,ty='u64'):
    n=len(values)
    code.append(f'var {name}: FixedArray[{ty},{max(n,1)}]=fixed_new()')
    for i,value in enumerate(values):
        code.append(f'{name}[{i}]={value}')
    return f'{name}.as_slice().take({n})'


def case(kind,args,lit):
    code=[]
    if kind=='clip':
        params = ', '.join(f'{name}: {lit(value)}' for name,value in zip('abxy',args))
        return [f'return gc_tools_compare_clip({params})']
    if kind=='order':
        names=['seed','beginning','ticks','events','skip','section','answer']
        return ['return gc_tools_order_case('+', '.join(f'{n}: {a}' for n,a in zip(names,args))+')']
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
