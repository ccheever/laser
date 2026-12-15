"""Missing and competing hooks. The earliest failed rewrite wins."""
from vectors import literal

def tests():
    lines=[]
    def case(code,op,args):
        lines.append((op,args,code))
    transition='/*gates.transition*/'
    request='/*gates.request*/'
    for raw,code in [('',31),(request,31),(transition,32),(transition*2+request,31),(transition+request*2,32)]:
        case(code,'scalar_gate_rows',[raw,0,0,0,0])
    wanted='const wanted=[...resources.map(r=>r.active).filter(Boolean),...mutations.flatMap(m=>m.active).sort((a,b)=>a.number-b.number)];'
    start='function gates(){'
    end='/*resource.gates.end*/'
    for raw,reads,routed,code in [('',1,1,35),(wanted,1,1,36),('',0,1,37),(start,0,1,38),(end+start,0,1,39),(transition+request,0,0,40)]:
        case(code,'emit',[raw,reads,routed,0,0,0,0,0,0,0,0])
    turn='function turn(body){'
    release="release();scan(true);verdict='Accepted';"
    clear='forced.clear();scan(false);verdict='
    verdict='}schedule();return verdict;'
    for raw,rec,reuse,clock,code in [
        ('',1,0,0,41),('',1,1,1,42),('forced=new Set();'+release,1,1,1,43),
        (turn,1,0,0,44),(release,0,0,0,45),(release+clear,0,0,0,46),
        (release+clear+verdict,0,0,0,47)]:
        case(code,'spent',[raw,rec,reuse,clock,0,0,0,0,0,0,0,0,[1]])
    case(48,'graphql',['','x',[0,1]])
    start='function scalar('
    end='function snapshot('
    for raw,code in [('',49),(start,50),(end+start,51),(start+end,52)]:
        case(code,'finish',[raw,'x',[0,1]])
    case(53,'log',['',[4],0])
    src=[]
    for i,(op,args,code) in enumerate(lines):
        src.extend([f'pub fn test_web_sources_hook_{code}_{i}() -> bool:',
                    '\tvar dst: FixedArray[u8,4096]=fixed_new()'])
        params={
            'spent':'runtime recovery reuse clock reads keyed fetches viewport ordinary keeps late bindings mutations',
            'emit':'runtime reads routed keyed pages families depends platform world app repeats',
            'scalar_gate_rows':'runtime platform world app repeats',
            'log':'runtime flags keyed',
            'graphql':'runtime data offsets',
            'finish':'runtime data offsets',
        }[op].split()
        assert len(args)==len(params)
        call=[]
        for key,value in zip(params,args):
            if key=='offsets':
                src+=['\tvar cuts: FixedArray[u32,2]=fixed_new()', '\tcuts[1]=1']
                arg='cuts.as_slice()'
            else:
                arg=str(value) if isinstance(value,int) else literal(value)
            call.append(key+': '+arg)
        call.append('edit dst: dst.as_mut_slice()')
        if op in ('emit','log'):
            src.append('\tvar tmp: FixedArray[u8,4096]=fixed_new()')
            call.append('edit tmp: tmp.as_mut_slice()')
        src.append(f'\treturn web_sources_{op}('+', '.join(call)+f')== -{code}')
    return '\n'.join(src)+'\n'
