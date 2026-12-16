from pathlib import Path
import struct,sys
def literal(data):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in data)+'"'

def cases(data):
    while data:
        op=data[0]
        n,=struct.unpack_from('<I',data,1)
        size,=struct.unpack_from('<I',data,5+n)
        yield op,data[5:5+n],data[n+9:n+9+size]
        data=data[n+9+size:]

def replay(path):
    result=[]
    for i,(op,d,answer) in enumerate(cases(path.read_bytes())):
        lines=[f'pub fn test_web_routespec_{path.stem}_{i}() -> bool:', '\tfacets no_gc, fuel',
               f'\tlet d={literal(d)}']
        if op==3:
            lines.append(f'\treturn web_routespec_features(d:, plan: 0)=={answer[0]}')
        elif op==15:
            lines.append(f'\tlet bits=web_routespec_features(d:, plan: 1)')
            lines.append(f'\treturn bits>=0 and (bits&1)=={answer[0]}')
        elif op==16:
            lines.append(f'\tlet code=web_url_inputs_read(d:, snapshot: 0)')
            lines.append(f'\treturn code>=0 and (code!=0)=={str(bool(answer[0])).lower()}')
        elif op==17:
            lines.append('\tvar site: FixedArray[u8,4]=fixed_new()')
            lines.append(f'\treturn web_routespec_hrefs(d:, edit dst: site.as_mut_slice())=={[0,4,-4][answer[0]]}')
        elif op==11:
            lines.append(f'\treturn web_url_inputs_read(d:, snapshot: {answer[0]})=={answer[1]}')
        else:
            if op==0:
                lines.append(f'\tvar space: FixedArray[u32,{max(len(d)*2,1024)}]=fixed_new()')
            if op in [0,4,6]:
                lines.append(f'\tvar tmp: FixedArray[u8,{len(answer)+1024}]=fixed_new()')
            lines.append(f'\tvar dst: FixedArray[u8,{max(len(answer),1)}]=fixed_new()')
            call={0:'web_route_codec_emit(d:, edit space: space.as_mut_slice(), edit buf: tmp.as_mut_slice()',
                1:'web_routespec_names(d:, mode: 0',2:'web_routespec_names(d:, mode: 1',
                4:'web_routespec_guard_expr(d:, edit buf: tmp.as_mut_slice()',
                5:'web_route_codec_read(d:',6:'web_routespec_guards(d:, edit buf: tmp.as_mut_slice()',
                12:'web_routespec_hrefs(d:',13:'web_routespec_names(d:, mode: 2',14:'web_routespec_names(d:, mode: 3'}.get(op,f'web_routespec_locations(d:, mode: {op-7}, limit: 4294967295')
            lines.append(f'\tlet n={call}, edit dst: dst.as_mut_slice())')
            lines.append(f'\treturn n=={len(answer)} and dst.as_slice().eq_at(0,{literal(answer)})')
        result.extend(lines)
    return ('\n'.join(result)+'\n').expandtabs(2)


def unique(raw):
    ordered=sorted(set(cases(raw)))
    return b''.join(struct.pack('<BI',op,len(d))+d+struct.pack('<I',len(a))+a for op,d,a in ordered)
