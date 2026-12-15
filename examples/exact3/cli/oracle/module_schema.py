"""Select whole, unchanged declarations from provider modules."""
import re

def select(folder):
    files=['codegen','wire','codec','rows','unicode','debug','local','pretty','inspect']
    todo={'ms_slug','ms_pascal_slug','ms_kotlin_package','ms_release_json','ms_text'}
    if folder.name=='storage':
        files=['marker']
        todo={'xtc_cache_digest'}
    if folder.name=='toolchain':
        files=['types','writer','core','unicode','json','names','release','android_sdk']
        todo={'tc_remedy','tc_host','tc_tag','tc_ReleasePlatform'}
    if folder.name=='keys':
        files=['common','rom','rows']
        todo={'sc_spelling','sc_row_id','sc_group','sc_ci'}
    paths=[folder/(s+'.lsrk') for s in files]
    if folder.name=='providers':
        paths=sorted(folder.rglob('*.lsrk'))+[folder.parents[2]/'vendor/base/json.lsrk']
        todo={'sa_build','web_records_build_refusal'}
    names=re.compile(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) (\w+)',re.M)
    defs={}
    for path in paths:
        text=path.read_text()
        matches=list(names.finditer(text))
        for i,m in enumerate(matches):
            stop=matches[i+1].start() if i+1<len(matches) else len(text)
            if path.name=='json.lsrk' and path.parent.name=='base' and 'pub fn ' in text[m.start():m.start()+30]:
                continue
            assert m[1] not in defs
            defs[m[1]]=text[m.start():stop]
    used=set()
    while todo:
        key=todo.pop()
        used.add(key)
        if key=='SC_ROM': continue
        todo|=(set(re.findall(r'\w+',defs[key]))&defs.keys())-used
    return paths,'\n'.join(text for k,text in defs.items() if k in used)
