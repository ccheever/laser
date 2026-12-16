"""Select unchanged definitions from the lead's ordered dependency sources."""
import re
from pathlib import Path

def assemble(join,root,parts):
    lower=root.parent
    deps=['vendor/base/libm/remainder','vendor/plan/types','vendor/plan/semantics/sources']
    deps+=['vendor/num/'+name for name in ('records','decimal','lib','writer','utf8','digits','text','js')]
    deps+=['vendor/kernel/style/vendor/kernel/schema/'+name for name in ('types','rom','common','build/rows','metrics')]
    for folder in ['tags','transforms','assets','styles','params','values']:
        deps.extend(folder+'/'+Path(f).stem for f in (lower/folder/'sources.txt').read_text().split() if '/' not in f)
    deps+=['assets/vendor/svg/text']
    # Shared modules that those groups import, such as styles' occurrence
    # rows. Only definitions reachable from graphics enter the library.
    imported=set()
    for name in deps:
        imported.update(re.findall(r'^from "(\w+)\.lsrk" import',(lower/(name+'.lsrk')).read_text(),re.M))
    deps=['shared/'+m for m in sorted(imported) if (lower/'shared'/(m+'.lsrk')).is_file()]+deps
    deps.extend('graphics/'+f[:-5] for f in parts if f.startswith('vendor/'))
    body='\n'.join(join.joined(root/f) for f in parts if not f.startswith('vendor/'))
    definitions={}
    for name in deps:
        raw=join.joined(lower/(name+'.lsrk')).expandtabs(2)
        heads=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:const|fn|record|sum) (\w+)',raw,re.M))
        for i,h in enumerate(heads):
            definitions[h[1]]=raw[h.start():heads[i+1].start() if i+1<len(heads) else None]
    def names(text):
        return set(re.findall(r'\b\w+',re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*','',text)))
    # The integration installs styles' fold adapter. Export every K entry
    # it calls, so a change in that adapter needs no edit here.
    service=lower/'styles/oracle/adapter'
    calls=set(re.findall(r'cl_ffi::(\w+)',''.join((service/f).read_text() for f in ('fold.rs','fold_graph.rs','fold_link.rs'))))
    assert calls<=set(definitions),sorted(calls-set(definitions))
    wanted=names(body)|calls
    pending=list(wanted.intersection(definitions))
    while pending:
        used=names(definitions[pending.pop()]).intersection(definitions)-wanted
        pending.extend(used)
        wanted.update(used)
    prefix=join.library(extra=['number','table'])
    return prefix+'\n'+'\n'.join(definitions[k] for k in definitions if k in wanted)+'\n'+body
