"""Resolve a standalone subset of the lead's joined production modules."""
import re

def source(root,join,parts):
    lower=root.parent
    files=['foundation/bytes','graphics/tags','shared/views','attributes/match_view',
           'tags/lookup','tags/tables','shared/anatomy_store','shared/checked_job',
           'shared/locals','shared/occurrences','shared/typed',
           'vendor/kernel/style/vendor/kernel/schema/node',
           'vendor/kernel/style/vendor/kernel/schema/types',
           'vendor/kernel/style/vendor/kernel/schema/common']
    files+=['vendor/contract/syntax/'+s for s in join.syntax_parts]
    files+=['vendor/base/'+p for p in ['fields','text','checksum','radix','cursor']]
    for group in ['anatomy','components','sites','groups','design_rows']:
        files.extend(str(p.relative_to(lower).with_suffix('')) for p in sorted((lower/group).glob('*.lsrk')))
    items={}
    for f in files:
        p=lower/(f+'.lsrk')
        body=join.joined(p).expandtabs(2)
        for key in re.split(r'(?=^(?:pub )?(?:record|const|fn) )',body,flags=re.M):
            m=re.match(r'(?:pub )?(?:record|const|fn) (\w+)',key)
            if m:
                items[m[1]]=re.sub(r'(?m)^@export_abi\s*','',key).replace('pub fn ','fn ')
    # Keep one separator before imported record declarations. Otherwise a
    # new leading blank becomes part of the preceding fixed replay.
    code='\n'.join(re.sub(r'^\n(?=pub record )','',join.joined(root/f)) for f in parts)
    used=set()
    todo=[code,'cl_checked_open cl_locals_push cl_checked_finish']
    while todo:
        for name in re.findall(r'\b\w+',re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*','',todo.pop())):
            if name in items and name not in used:
                used.add(name)
                todo.append(items[name])
    deps='\n'.join(v for k,v in items.items() if k in used)
    return join.import_records(join.joined(lower/'types.lsrk')+'\n'+deps+'\n'+code)
