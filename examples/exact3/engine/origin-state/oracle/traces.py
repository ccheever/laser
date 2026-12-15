import re,struct
from folds import *
def traces():
    data=(O/'state.txt').read_text()
    s='fn os_message_len(id:u32) -> u32:\n'
    for i,msg in re.findall(r'const OS_MSG_(\d+): Slice\[u8\]=b"(.*)"',Path('messages.lsrk').read_text()):
        s+=f'\tif id=={i}: return {len(msg)}\n'
    s+='\treturn 0\n'+(O/'state.lsrk').read_text()
    for i,chunk in enumerate(data.split('start ')[1:]):
        mode,*words=map(int,chunk.split())
        raw=struct.pack('<%dI'%len(words),*words)
        s+=f'\npub fn test_os_state_{i}() -> u32:\n\treturn os_trace(mode:{mode},s:{literal(raw)})\n'
    return s
if __name__=='__main__': (S/'traces.lsrk').write_text(state().split('owner OsState:')[0]+traces())

def portable_tests(data):
    from join import wasm_state
    driver=re.sub(r'var h: *Arena\[u32\]=arena_new\(0\)', '', traces()+tests(data))
    for fn,args,params in [('os_trace','mode:u32,s:Slice[u8]','mode:,s:'),('os_replay','s: Slice[u8]','s:')]:
        header=f'fn {fn}({args}) -> u32:'
        assert header in driver
        driver=driver.replace(header,header+f"""
	var buf:FixedArray[u32,65536]=fixed_new()
	return {fn}_in(edit h:buf.as_mut_slice(),{params})

fn {fn}_in(edit h:Slice[u32],{args}) -> u32:""")
    return wasm_state()+driver.replace('Arena[u32]','Slice[u32]')
