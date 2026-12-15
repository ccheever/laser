from work import *
import struct

def state_files(log,capture):
    for phase in range(3):
        path=Path(f'oracle/state{phase}.bin')
        wire=Path(f'{log}-{phase}').read_bytes()
        if capture and not path.exists(): path.write_bytes(wire)
        assert path.read_bytes()==wire,phase

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def state_replay():
    parts=[]
    for phase in range(3):
        raw=Path(f'oracle/state{phase}.bin').read_bytes()
        offset=0
        args=[]
        parts.extend([f'pub fn test_la_observe_dump_{phase}() -> bool:', '\tfacets fuel'])
        for i,name in enumerate(['m','rows','questions','counts','checks','pending','held','data','want']):
            n=struct.unpack_from('<I',raw,offset)[0]
            offset+=4
            if i<7:
                width=64 if i<5 else 32
                words=struct.unpack_from('<'+str(n)+('Q' if i<5 else 'I'),raw,offset)
                parts.append(f'\tvar {name}: FixedArray[u{width}, {max(n,1)}]=fixed_new()')
                for j,x in enumerate(words):
                    if x: parts.append(f'\t{name}[{j}]={x}')
                args.append(f'{name}: {name}.as_slice().take({n})')
                offset+=width//8*n
            else:
                parts.append(f'\tlet {name}={literal(raw[offset:offset+n])}')
                offset+=n
        assert offset==len(raw)
        parts.extend(['\tvar order: FixedArray[u32, 8]=fixed_new()','\tvar owners: FixedArray[u32, 24]=fixed_new()',
                      f'\tvar dst: FixedArray[u8, {n}]=fixed_new()'])
        args.extend(['data:', 'edit order: order.as_mut_slice()', 'edit owners: owners.as_mut_slice()'])
        call='la_layout_job_state_text('+', '.join(args)+', edit dst: dst.as_mut_slice()'
        parts.extend([f'\tif {call}.take_mut(8))!={n}: return false',
                      '\tfor i in 0..<8:', '\t\tif dst[i]!=want[i]: return false',
                      f'\tif {call})!={n}: return false',f'\tfor i in 0..<{n}:','\t\tif dst[i]!=want[i]: return false',
                      '\treturn true',''])
    return '\n'.join(parts)
