"""Install only method bodies in a disposable gpu workspace."""
from pathlib import Path
import re

def overlay(source, controls):
    entries={}
    for part in Path("oracle/adapter/bodies.in").read_text().split("// METHOD ")[1:]:
        signature,body=part.split("\n",1)
        assert source.count(signature)==1, signature
        start=source.index("{",source.index(signature))+1
        indent=signature[:len(signature)-len(signature.lstrip())]
        end=source.index("\n"+indent+"}",start)
        key=re.search(r"fn (\w+)",signature)[1]
        called=sorted(set(re.findall(r"bridge::(gv_\w+)",body)))
        assert called
        for entry in called:
            entries.setdefault(entry,[]).append(key)
        if controls:
            guards=' || '.join('std::env::var("GV_ORIGINAL").as_deref()==Ok("'+entry+'")' for entry in called)
            body="if "+guards+" {"+source[start:end]+"\n} else {\n"+body+"\n}"
        source=source[:start]+"\n"+body+source[end:]
    source+="""
fn policy_status(code:u64)->SurfaceStatus {
    match code {0=>SurfaceStatus::Ready,1=>SurfaceStatus::Rebuild,2=>SurfaceStatus::Lost,_=>unreachable!()}
}
"""
    return source,entries
