"""Only committed K inputs are needed to build either component."""
from pathlib import Path
import os
import re

S = Path(os.environ['S'])

def join(names):
    return '\n'.join(Path(n+'.lsrk').read_text() for n in names.split())

def text():
    return join('vendor/base/006/text').split('// Case data')[0]

def evaluation():
    # Keep whole functions from the value comparator, excluding unrelated
    # interpreter entry points, formatting and mutable interpreter records.
    code = join('vendor/core-eval/strings vendor/core-eval/value vendor/core-eval/expressions')
    names = 'ce_width ce_scalar ce_valid ce_rank ce_end ce_valid_value ce_text_cmp ce_compare ce_equal'
    return ('const CE_BAD: u32=4294967295\n' + ''.join(
        re.search(r'(?m)^(?:pub )?fn '+name+r'\(.*\n(?:\t.*\n)+', code)[0]
        for name in names.split()))

def state():
    return text()+evaluation()+join('types heap fold lib window paged answers messages capture turn bridge collector owner')

def time_src():
    prefix = next(line for line in join('messages').splitlines() if line.startswith('const OS_MSG_52:'))
    return text()+prefix+'\n'+join('vendor/num/records vendor/num/decimal types debug_data debug time')

def wasm_state():
    alloc,exports=join('wasm').split('@export_abi',1)
    native=state().split('owner OsState:')[0]
    return (native[:native.index('fn os_alloc')]+alloc+
            re.sub(r'\bh:( *)Arena\[u32\]',r'h:\1Slice[u32]',native[native.index('fn os_pack'):])+
            '\n@export_abi'+exports)

if __name__=='__main__':
    for name,src in [('state',state()),('time',time_src()),('portable',wasm_state())]:
        (S/(name+'.lsrk')).write_text(src)
