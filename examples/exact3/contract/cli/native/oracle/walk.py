import json
from group_runner import oracle,rust,work

def stage_walk():
    original=(rust/'contract/cli/src/native.rs').read_text()
    start=original.index('pub fn app_text(')
    body=original[start:original.index('\n}',start)+2]
    program=(oracle/'walk.rs').read_text().replace('// REFERENCE',body)
    (work/'walk.rs').write_text(program)

def walk_cases(data,literal):
    src=(oracle/'walk.in').read_text()
    for i,row in enumerate(data.splitlines()):
        trace,answer=json.loads(row)
        src+=f'''
pub fn test_cli_walk_{i}() -> bool:
	var state: FixedArray[u32,3]=fixed_new()
	var dst: FixedArray[u8,64]=fixed_new()
'''
        for reply,payload,op,depth,size in trace:
            wire='b"'+''.join(f'\\x{b:02x}' for b in payload)+'"'
            src+=f'\tif cli_app_text(reply: {reply},data: {wire},edit state: state.as_mut_slice(),edit dst: dst.as_mut_slice())!={op}: return false\n'
            src+=f'\tif state[1]!={depth} or state[2]!={size}: return false\n'
            if size:
                assert size==len(answer.encode())
                src+=f'\tif not dst.as_slice().eq_at(0,{literal(answer)}): return false\n'
        src+='\treturn true\n'
    return src
