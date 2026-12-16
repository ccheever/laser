"""Select complete provider declarations in the lead's dependency order."""
import sys, re
from pathlib import Path
tool=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(tool/'oracle'))
from projections import selected, declarations

def join(folder=Path('.')):
    region='ks_env_prefix ks_env_region_start ks_style_env_reads_local_region'
    assert (folder/'region.lsrk').read_text().split('\n',1)[1]==selected((folder/'vendor/style/env.lsrk').read_text(),region)
    k='\n'.join((folder/p).read_text() for p in (folder/'order').read_text().splitlines())
    providers={}
    for name in (tool/'selection/order').read_text().splitlines():
        path=(tool/'selection'/name).resolve()
        if '/vendor/base/' in str(path) and (folder/'vendor/base'/path.name).exists(): continue
        data=declarations(path,path.read_text())
        for match in re.finditer(r'^(?:pub )?(?:record|const|fn) (\w+)\b[^\n]*(?:\n+\t[^\n]*)*',data,re.M):
            providers.setdefault(match[1],match[0])
    def names(s):
        return set(re.findall(r'\b[A-Za-z_]\w*\b',re.sub(r'b"[^"\n]*"|//[^\n]*','',s)))
    wanted=names(k)&providers.keys()
    seen=set()
    while wanted-seen:
        key=(wanted-seen).pop()
        seen.add(key)
        wanted.update(names(providers[key])&providers.keys())
    deps='\n\n'.join(v for key,v in providers.items() if key in seen)
    return deps+'\n'+re.sub(r'^from .*','',k,flags=re.M)
