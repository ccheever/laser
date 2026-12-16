"""Copy exported Wasm function bodies verbatim. No evaluation at build time."""
from io import BytesIO

def uint(stream):
    n=0
    for shift in range(0,35,7):
        byte=stream.read(1)[0]
        n|=(byte&127)<<shift
        if byte<128: return n
    raise ValueError('bad Wasm unsigned LEB128')

def block(stream):
    size=uint(stream)
    data=stream.read(size)
    assert len(data)==size
    return data

def exports(path):
    src=BytesIO(path.read_bytes())
    assert src.read(8)==b'\0asm\1\0\0\0'
    names={}
    bodies=[]
    while section:=src.read(1):
        segment=BytesIO(block(src))
        if section==b'\x02':
            assert uint(segment)==0, 'expected a standalone Wasm module'
        if section==b'\x07':
            for _ in range(uint(segment)):
                name=block(segment).decode()
                kind=segment.read(1)
                index=uint(segment)
                if kind==b'\0': names[name]=index
        if section==b'\x0a':
            bodies=[block(segment) for _ in range(uint(segment))]
    return {name:bodies[i] for name,i in names.items()}

def prepare(oracle,work,evidence):
    import shutil
    fault=work/'trap'
    fault.mkdir()
    for source in [oracle/'const_wasm.rs',oracle/'adapter/authority.rs']:
        shutil.copy(source,work/source.name)
        shutil.copy(source,fault/source.name)
    shutil.copy(oracle/'const_probe.rs',fault/'main.rs')
    poison=fault/'poison'
    poison.mkdir()
    for name in ['authority.rs','const_wasm.rs']:
        shutil.copy(work/name,poison/name)
    code=(work/'authority.rs').read_text()
    skipped=code
    for entry,answer in [('development_linked()', 'Self(AuthorityKind::Development)'),
                         ('is_development(self)', 'self.0 as u32 != 0')]:
        start=skipped.index('{',skipped.index('pub const fn '+entry))
        end=skipped.index('\n    }',start)
        skipped=skipped[:start+1]+answer+skipped[end:]
    (fault/'skipped.rs').write_text(skipped)
    evidence['const_wasm']={}
    for stem,module in [('production','production'),('linked','integrated')]:
        functions=exports(work/(module+'.wasm'))
        assert ('laser_pa_development_linked' in functions)==(stem=='linked')
        for entry in ['authority','development_linked']:
            name='laser_pa_'+entry
            if name not in functions:
                assert stem=='production' and entry=='development_linked'
                continue
            body=functions[name]
            evidence['const_wasm'][module+'/'+name]=body.hex()
            filename=stem+'_'+entry+'.code'
            (work/filename).write_bytes(body)
            (fault/filename).write_bytes(b'\x00\x00\x0b') # zero locals, unreachable, end

            # Store a wrong, valid tag at the last parameter (output pointer).
            i=int(entry=='authority')
            (poison/filename).write_bytes(bytes([0,0x20,i,0x41,i,0x36,2,0,0x41,0,0x0b]))
