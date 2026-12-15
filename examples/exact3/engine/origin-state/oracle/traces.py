import re,struct
from folds import *
def traces():
    data=(O/'state.txt').read_text()
    s='fn os_message_len(id:u32) -> u32:\n'
    for i,msg in re.findall(r'const OS_MSG_(\d+): Slice\[u8\]=b"(.*)"',Path('messages.lsrk').read_text()):
        s+=f'\tif id=={i}: return OS_MSG_{i}.len\n'
    s+='\treturn 0\n'+(O/'state.lsrk').read_text()
    for i,chunk in enumerate(data.split('start ')[1:]):
        mode,*words=map(int,chunk.split())
        raw=struct.pack('<%dI'%len(words),*words)
        s+=f'\npub fn test_os_state_{i}() -> u32:\n\treturn os_trace(mode:{mode},s:{literal(raw)})\n'
    return s+private_tests()

def portable_tests(data):
    from join import wasm_state
    driver=re.sub(r'var h: *Arena\[u32\]=arena_new\(0\)', '', traces()+tests(data))
    for fn,args,params in [('os_private','mode:u32,s:Slice[u8]','mode:,s:'),('os_trace','mode:u32,s:Slice[u8]','mode:,s:'),('os_replay','s: Slice[u8]','s:')]:
        header=f'fn {fn}({args}) -> u32:'
        assert header in driver
        driver=driver.replace(header,header+f"""
	var buf:FixedArray[u32,65536]=fixed_new()
	return {fn}_in(edit h:buf.as_mut_slice(),{params})

fn {fn}_in(edit h:Slice[u32],{args}) -> u32:""")
    return wasm_state()+driver.replace('Arena[u32]','Slice[u32]')

def private_tests():
    s=(O/'private.lsrk').read_text()
    for i,name in enumerate(('cache','nested','requests')):
        s+=f'\npub fn test_os_{name}() -> u32:\n\treturn os_private(mode:{i},s:b"")\n'
    rows=(O/'stamps.txt').read_text().splitlines()+['0 9218868437227405311 0 0 0']
    for i,row in enumerate(rows):
        words=list(map(int,row.split()))
        raw=struct.pack('<%dQ'%len(words),*words)
        s+=f'\npub fn test_os_stamp_{i}() -> u32:\n\treturn os_private(mode:3,s:{literal(raw)})\n'
    return s

def boundaries(portable):
    from join import wasm_state
    src = wasm_state() if portable else state().split('owner OsState:')[0]
    row = (O/'state.lsrk').read_text().split('fn os_sample_answer')[0]
    functions = row + (O/'refusals.lsrk').read_text()
    if portable:
        functions=functions.replace('Arena[u32]','Slice[u32]')
    init,heap = ('var buf:FixedArray[u32,8192]=fixed_new()','buf.as_mut_slice()') if portable else ('var h:Arena[u32]=arena_new(0)','h')
    for i,name in enumerate(('answers','capture','limits')):
        functions+=f'\npub fn test_os_{name}() -> u32:\n\t{init}\n\treturn os_boundary(edit h:{heap},which:{i})\n'
    contracts=(O/'contracts.lsrk').read_text()
    functions+='\n'+(contracts.replace('h:Arena[u32]','h:Slice[u32]') if portable else contracts)
    for name in re.findall(r'fn (os_contract_\w+)\(',contracts):
        setup=init.replace('8192','65536') if name=='os_contract_threshold' else init
        functions+=f'\npub fn test_{name}() -> u32:\n\t{setup}\n\tlet _=os_new(edit h:{heap})\n\treturn {name}(edit h:{heap})\n'
    return src+functions
