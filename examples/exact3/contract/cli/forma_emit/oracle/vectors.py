from pathlib import Path
import json, re

groups=['generate','export','import','css','plan']

def encode(work,root,capture):
    for group in groups:
        rows=json.loads((work/(group+'.json')).read_bytes())
        lines=[' '.join((key,bytes(packet).hex() or '-',expected.encode().hex() or '-')) for key,packet,expected in rows]
        if group=='generate':
            import stage
            golden=next(answer for key,_,answer in rows if key=='forma_gen_rust')
            assert golden==(stage.rust/stage.cli/'tests/it/forma_gen_golden.rs').read_text()
        path=root/'oracle'/(group+'.txt')
        data='\n'.join(lines)+'\n'
        if capture:
            path.write_text(data)
        assert data==path.read_text(), group+' vectors changed'

def replay(root,lit,report,select=None):
    for group in groups+['arguments','seams']:
        if select and group!=select: continue
        lines=(root/'oracle'/(group+'.txt')).read_text().splitlines()
        counts={}
        for i,line in enumerate(lines):
            key,data,answer=line.split()
            counts[key]=counts.get(key,0)+1
            expected=bytes.fromhex(answer) if answer!='-' else b''
            n=len(expected)
            payload=lit(bytes.fromhex(data) if data!='-' else b'')
            if key.endswith('_run'):
                yield f'pub fn test_cli_fe_args_{i}() -> bool:\n\tfacets fuel\n\tvar ids: FixedArray[u32,4]=fixed_new()'
                yield f'\tif cli_{key}(s: {payload}, edit ids: ids.as_mut_slice())!={expected[0]}: return false'
                for j,index in enumerate(expected[1:]):
                    yield f'\tif ids[{j}]!={index if index!=255 else 0xffffffff}: return false'
                yield '\treturn true'
                continue
            if key=='marks':
                a,b,c,d=bytes.fromhex(data)
                yield f'pub fn test_cli_fe_marks_{i}() -> bool:\n\treturn cli_forma_marks_only(marks: {a}, source: {b}, sources: {c}, baseline: {d})=={expected.decode()}'
                continue
            if key in ('kept','fe_evict'):
                yield f'pub fn test_cli_fe_{key}_{i}() -> bool:\n\tfacets fuel\n\tvar ids: FixedArray[u32,{max(1,n)}]=fixed_new()'
                yield f'\tif cli_{key}(s: {payload}, edit ids: ids.as_mut_slice())!={n}: return false'
                for j,index in enumerate(expected):
                    yield f'\tif ids[{j}]!={index}: return false'
                if n:
                    yield f'\tif cli_{key}(s: {payload}, edit ids: ids.as_mut_slice().take_mut({n-1}))!=-1: return false'
                yield '\treturn true'
                continue
            yield f'pub fn test_cli_fe_{group}_{key}_{i}() -> bool:\n\tfacets fuel\n\tvar buf: FixedArray[u8,{max(n,1)}]=fixed_new()'
            scratch=''
            if key=='fe_cascade':
                words=len(bytes.fromhex(data))+1 if data!='-' else 1
                for name,k in [('lines',1),('marks',1),('decl',1),('deep',4)]:
                    yield f'\tvar {name}: FixedArray[u32,{words*k}]=fixed_new()'
                    scratch+=f'edit {name}: {name}.as_mut_slice(), '
            call=f'cli_{key}(s: {payload}, {scratch}edit dst: buf.as_mut_slice()'
            yield f'\tif {call}.take_mut({n}))!={n}: return false'
            if n:
                yield f'\tif not buf.as_slice().eq_at(0,{lit(expected)}): return false'
                yield f'\tif {call}.take_mut({n-1}))!=-1: return false'
            yield '\treturn true'
        report[group]=counts
