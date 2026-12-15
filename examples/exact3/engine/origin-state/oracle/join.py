from pathlib import Path
import os
S=Path(os.environ['S'])
def join(names):
    return '\n'.join(Path(n+'.lsrk').read_text() for n in names.split())
def state():
    text=join('vendor/base/002/text').split('// Case data')[0]
    return text+join('types heap fold lib window paged answers messages capture turn bridge owner')
if __name__=='__main__': (S/'state.lsrk').write_text(state())
def time_src():
    return (join('vendor/base/002/text').split('// Case data')[0]+join('vendor/num/records vendor/num/decimal types')+
            '\nfn os_bit(b:bool) -> u32:\n\tif b: return 1\n\treturn 0\n'+join('time'))
def wasm_state():
    alloc,exports=join('wasm').split('@export_abi',1)
    native=state().split('owner OsState:')[0]
    return (native[:native.index('fn os_alloc')]+alloc+native[native.index('fn os_pack'):].replace('Arena[u32]','Slice[u32]')+'\n@export_abi'+exports)
