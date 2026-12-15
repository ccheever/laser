"""Join immutable providers by declaration, without forking shared types."""
import re
from pathlib import Path

def take(path, names):
    s=Path('vendor',path+'.lsrk').read_text()
    result=[]
    for name in names.split():
        item=re.search(r'^(?:pub )?(?:record|const|fn) '+name+r'\b.*(?:\n[ \t]+.*)*',s,re.M)
        if not item: raise ValueError(name)
        result.append(item.group())
    return '\n'.join(result)

def presentation():
    files=['location/store','location/url','base/fields','base/number']
    parts=[]
    for f in files:
        for line in Path('vendor',f+'.lsrk').read_text().splitlines():
            if line.startswith('from '): continue
            n=len(line)-len(line.lstrip(' '))
            parts.append('\t'*(n//2)+line[n:])
    parts+=[
        take('engine/api/types','EaTarget EaObservation EaScrollReport'),
        take('engine/api/model','EA_ACCEPTED EA_IDLE EA_DROPPED EA_QUEUED EA_APP_REFUSED EA_QUEUE_FULL'),
        take('engine/api/scene','EA_SCROLL EA_CHANGED EA_COMPLETED ea_scroll_observation'),
        '@export_abi',take('engine/api/bindings','ea_scroll'),
        '@export_abi',take('engine/api/dependencies','ea_location_of')]
    return '\n'.join(parts)
