"""Stage exact declarations from vendored K, preserving their bodies."""
from pathlib import Path
import re

pages=['segment.lsrk','vendor/location/store.lsrk','vendor/location/url.lsrk','route_pages.lsrk']
numbers=['vendor/num/'+name+'.lsrk' for name in ('records','decimal','writer','digits','text')]
evaluator={
    'types': [('record CeWriter:', 'record CeCursor:')],
    'strings': [('// Decode strictly', 'pub fn ce_order('),('const CE_LONG:', 'fn ce_emit(')],
    'debug_ranges': [],
    'record': [('fn ce_hex(', 'fn ce_quote(')],
    'traps': [('fn ce_debug_escape(', 'fn ce_debug_leaf(')],
    'value': [('fn ce_end(', 'fn ce_word('),('fn ce_text_cmp(', 'fn ce_bool(')],
    'expressions': [('fn ce_compare(', 'pub fn ce_same(')],
}
core=['vendor/core_eval/'+name+'.lsrk' for name in evaluator]
lower=['vendor/lower/bytes.lsrk','vendor/lower/asserts.lsrk']
modules=pages+lower+numbers+core+['vnext.lsrk','assert_scenarios.lsrk','previews.lsrk','why.lsrk','snapshots.lsrk','page_errors.lsrk','page_pass.lsrk','assert_flow.lsrk','turns.lsrk','matches.lsrk','payloads.lsrk','links.lsrk','leases.lsrk','seams.lsrk','provenance_pass.lsrk']

def join(directory,selected=None):
    def tabs(m):
        return '\t'*(len(m[0])//2)
    src=[]
    for name in selected or modules:
        text=(directory/name).read_text()
        if name==lower[0]:
            text=text[text.index('const CL_NONE:'):text.index('// A failed append')]
        if name==lower[1]:
            text=text[text.index('// Fields are'):text.index('// Each row has')]
        if name in core:
            ranges=evaluator[Path(name).stem]
            if ranges:
                text='\n'.join(text[text.index(first):text.index(end,text.index(first))] for first,end in ranges)
        src.append(re.sub('^ +',tabs,text,flags=re.M))
    whole='\n'.join(src)
    # Multiple consumers use the same schema and source-table imports.
    # Keep one occurrence per public name from each defining sibling.
    imports=[]
    seen=set()
    for line in whole.splitlines():
        if not line.startswith('from '): continue
        owner,names=line.split(' import ')
        fields=[]
        for name in names.split(', '):
            if (owner,name) not in seen:
                seen.add((owner,name))
                fields.append(name)
        if fields: imports.append(owner+' import '+', '.join(fields))
    return '\n'.join(imports+[x for x in whole.splitlines() if not x.startswith('from ')])+'\n'

def stage_shared(root,work):
    import shutil
    shared=root.parent/'shared'
    shutil.copyfile(root.parent/'shared.lsrk',work/'shared.lsrk')
    for name in ('diagnostics','scenario','scenario_scope','pure_scope','pure_cache','source_table','context','provenance','injectors','providers'):
        shutil.copyfile(shared/(name+'.lsrk'),work/(name+'.lsrk'))
    shutil.copyfile(root.parent/'paths/workspace_policy.lsrk',work/'workspace_policy.lsrk')
