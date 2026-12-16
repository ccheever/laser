"""Run one independent mutant per assertion and share unchanged K dependencies."""
from pathlib import Path
import re

def refuse(run,body,tests,modules,seeds,width,group='fix'):
    # The changed controller and all of its internal calls receive a
    # unique suffix per seed. One test enters each copy. No controller
    # shares mutable state and all assertions must independently fail.
    source='\n'.join(Path(group,module+'.lsrk').read_text().rstrip() for module in modules)
    for module in modules:
        assert body.count(Path(group,module+'.lsrk').read_text().rstrip())==1
    parts=re.split(r'(?=pub fn test_xcli_)',tests)
    names=re.findall(r'\bfn (\w+)\(',source+'\n'+parts[0])
    functions=re.compile(r'\b('+'|'.join(map(re.escape,names))+r')(?=\()')
    assert len(set(names))==len(names)
    labels=[]
    for first in range(0,len(seeds),width):
        defs=[]
        for i,(label,before,after,case) in enumerate(seeds[first:first+width],first):
            assert source.count(before)==1,(label,before,source.count(before))
            test=next(t for t in parts if t.startswith('pub fn test_xcli_'+case+'('))
            controller=source.replace(before,after).replace('@export_abi\n','')
            text=controller+'\n'+parts[0]+test
            text=functions.sub(lambda m: m[1]+'_fault'+str(i),text)
            defs.append(text.replace('pub fn test_xcli_','pub fn test_xcli_fault'+str(i)+'_'))
            labels.append(label)
        result=run.replay(body,'\n'.join(defs),True)
        assert result['failed']==len(defs) and not result['passed'],(result,labels[first:])
        print('Refused',labels[first:],flush=True)
    return labels
