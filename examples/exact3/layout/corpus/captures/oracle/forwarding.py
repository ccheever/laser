"""Guard the installed forwarding paths independently of ABI call counts."""
import hashlib
import json
from pathlib import Path
import re

PINS=Path('captures/oracle/forwarding.json')

def bodies(source):
    for match in re.finditer(r'^( *)(?:pub(?:\(crate\))? )?fn (\w+)\b',source,re.M):
        begin=source.index('{',match.end())+1
        end=source.index('\n'+match[1]+'}',begin)
        yield match[2],(begin,end)

def digest(s):
    return hashlib.sha256(s.encode()).hexdigest()

def installed(src):
    return {f:(src/f).read_text() for f in ('captures.rs','browser.rs','lc_captures.rs')}

def check(src,original,names):
    # A witness alone cannot see a call whose result gets thrown away.
    # Pin the reviewed forwarding code, including its transitive helpers.
    wanted=json.loads(PINS.read_text())
    actual=installed(src)
    assert {k:digest(v) for k,v in actual.items()}==wanted,'forwarding code changed'
    controls=[]
    for f in ('captures.rs','browser.rs'):
        before=(original/f).read_text()
        after=actual[f]
        old=dict(bodies(before.split('#[cfg(test)]\nmod tests')[0]))
        for name,(a,b) in bodies(after.split('#[cfg(test)]\nmod tests')[0]):
            if name not in names: continue
            start,end=old[name]
            stock=before[start:end]
            if stock==after[a:b]:
                assert name=='start'
                stock='reference::Browser::start()'
            for body in (stock,'\n    let _ = {'+after[a:b]+'};'+stock):
                variant=after[:a]+body+after[b:]
                assert digest(variant)!=wanted[f],name
            controls.append(name)
    assert sorted(controls)==sorted(names),(controls,names)
    return dict(skip=len(controls),discard=len(controls),source_sha256=wanted)
