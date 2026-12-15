import re
def subset(source):
    chunks=re.split(r'(?=^(?:@export_abi\n)?(?:pub )?(?:fn|record|const) )',source,flags=re.M)
    defs={}
    for chunk in chunks:
        match=re.search(r'^(?:pub )?(?:fn|record|const) (\w+)',chunk,re.M)
        if match: defs[match[1]]=chunk.replace('@export_abi\n','')
    wanted={name for name in defs if name.startswith('test_cl_')}
    pending=list(wanted)
    while pending:
        for dep in set(re.findall(r'\b\w+\b',defs[pending.pop()])) & defs.keys() - wanted:
            pending.append(dep)
            wanted.add(dep)
    return '\n'.join(('@export_abi\n' if k.startswith('test_cl_') else '')+v for k,v in defs.items() if k in wanted)

