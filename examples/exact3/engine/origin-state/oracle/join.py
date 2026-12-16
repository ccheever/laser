"""Only committed K inputs are needed to build either component."""
from pathlib import Path
import os
import re

S = Path(os.environ['S'])

def join(names):
    return '\n'.join(Path(n+'.lsrk').read_text() for n in names.split())

def text():
    return join('vendor/base/007/text').split('// Case data')[0]

def evaluation():
    # Keep whole functions from the value comparator, excluding unrelated
    # interpreter entry points, formatting and mutable interpreter records.
    code = join('vendor/core-eval/strings vendor/core-eval/value vendor/core-eval/expressions')
    names = 'ce_width ce_scalar ce_valid ce_rank ce_end ce_value_len ce_valid_value ce_text_cmp ce_compare ce_equal'
    return ('const CE_BAD: u32=4294967295\n' + ''.join(
        re.search(r'(?m)^(?:pub )?fn '+name+r'\(.*\n(?:\t.*\n)+', code)[0]
        for name in names.split()))

def plan():
    # Keep upstream declarations and function bodies verbatim. Pull the
    # transitive closure of the selector and its default declaration.
    items={}
    for path in sorted(Path('vendor/plan').rglob('*.lsrk')):
        for m in re.finditer(r'(?m)^(?:(?:pub )?fn|const|record) (\w+).*\n(?:\t.*\n)*',path.read_text()):
            items[m[1]]=m[0]
    chosen={}
    def include(name):
        if name in chosen: return
        chosen[name]=''
        for ref in re.findall(r'\b(?:plan_\w+|Plan[A-Z]\w+|PLAN_\w+)\b',items[name]):
            include(ref)
        chosen[name]=items[name]
    include('plan_collection_notebook_write_stamps')
    include('plan_collection_empty')
    return '\n'.join(chosen.values())

def state():
    return text()+evaluation()+plan()+join('types heap fold lib window paged answers messages capture turn plan bridge collector owner')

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
