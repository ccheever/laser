"""Select unchanged definitions from the lead's ordered dependency sources."""
import re
from pathlib import Path

def assemble(join,root,parts):
    lower=root.parent
    deps=['vendor/plan/types','vendor/plan/semantics/sources']
    deps+=['vendor/num/'+name for name in ('records','decimal','lib','writer','utf8','digits','text','js')]
    deps+=['vendor/kernel/style/vendor/kernel/schema/'+name for name in ('types','rom','common','build/rows')]
    for folder in ['tags','transforms','assets','styles']:
        deps.extend(folder+'/'+Path(f).stem for f in (lower/folder/'sources.txt').read_text().split() if '/' not in f)
    deps+=['assets/vendor/svg/text']
    body='\n'.join(join.joined(root/f) for f in parts)
    definitions={}
    for name in deps:
        raw=join.joined(lower/(name+'.lsrk')).expandtabs(2)
        heads=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:const|fn|record|sum) (\w+)',raw,re.M))
        for i,h in enumerate(heads):
            definitions[h[1]]=raw[h.start():heads[i+1].start() if i+1<len(heads) else None]
    def names(text):
        return set(re.findall(r'\b\w+',re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*','',text)))
    wanted=names(body)
    pending=list(wanted.intersection(definitions))
    while pending:
        used=names(definitions[pending.pop()]).intersection(definitions)-wanted
        pending.extend(used)
        wanted.update(used)
    prefix=join.library(extra=['number'])
    return prefix+'\n'+'\n'.join(definitions[k] for k in definitions if k in wanted)+'\n'+body
