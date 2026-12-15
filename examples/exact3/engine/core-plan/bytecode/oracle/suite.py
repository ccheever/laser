from pathlib import Path
from struct import pack

def literal(b):
    return 'b"'+''.join('\\x%02x'%x for x in b)+'"'

def suite():
    tests=Path('oracle/replay.lsrk').read_text()+Path('oracle/private.lsrk').read_text()
    tests+="".join(path.read_text()+"\n" for path in sorted(Path("oracle/audit").glob("*.lsrk")))
    checks=[]
    plans=[]
    n=0
    for row in Path('oracle/vectors.tsv').read_text().splitlines():
        tag,body,*values=row.split(' ')
        if tag=='plan':
            if values[-1]=='-': values[-1]=''
            plans.append([body,*values,bytearray()])
            continue
        n+=1
        v=list(map(int,values))
        if tag=='expect':
            plans[-1][-1].extend(pack('<5I',int(body),*v[:3],len(v)-3))
            for x in v[3:]: plans[-1][-1].extend(pack('<Q',x))
        elif tag=='guard':
            checks.append(f'cp_guard_call(kind: {v[0]}, id: {v[1]}, op: {v[2]}, function: {v[3]})=={str(bool(v[4])).lower()}')
        elif tag=='flow':
            checks.append(f'cp_bytecode_flow_case(code: {literal(bytes.fromhex(body))}, ok: {str(bool(v[0])).lower()})')
        else:
            assert tag=='scan'
            expected=literal(b''.join(pack('<Q',x) for x in v))
            checks.append(f'cp_bytecode_replay(code: {literal(bytes.fromhex(body))}, expected: {expected})')
    for i,(p,text,pool,expected) in enumerate(plans):
        args=', '.join(name+': '+literal(bytes.fromhex(x)) for name,x in zip(['rows','text','pool'],[p,text,pool]))
        tests+=f'\n@export_abi\npub fn test_cp_bytecode_plan_{i}() -> u32:\n\tfacets fuel\n\treturn cp_bytecode_replay_plan({args}, expected: {literal(expected)})\n'
    for start in range(0,len(checks),12):
        tests+=f'\n@export_abi\npub fn test_cp_bytecode_{start}() -> bool:\n\tfacets fuel\n'
        for expr in checks[start:start+12]: tests+=f'\tif not ({expr}): return false\n'
        tests+='\treturn true\n'
    return tests,n
