"""Observe only successful generated calls, in disposable test builds."""
from pathlib import Path
import re

def instrument(d, module, prefix=''):
    src=(d/(module+'.rs')).read_text()
    if prefix:
        pattern=r'pub fn r#(\w+)\([^\n]+\{\n.*?\n    }'
    else:
        pattern=r'pub fn (web_(?:active_\w+|live_replies_emit))\([^\n]+\{\n.*?\n}'
    def replace(m):
        name=prefix+m[1]
        body=m[0]
        # Supply a Rust result before the FFI for two otherwise-equivalent
        # runs. No call below this branch may be credited in those runs.
        value={'reply.contains':'false','web_active_replies_enabled':'sites!=0 || streams!=0','page.project':'0', 'web_active_event_shape':'if form==0 && count>1 {-14} else {0}'}.get(name)
        if value is not None:
            body=body.replace('{\n','{\n        if crate::substituted("'+name+'") {return Ok('+value+');}\n',1)
        at=body.rindex(')?;')+3
        return body[:at]+'\n        crate::observed("'+name+'");'+body[at:]
    src=re.sub(pattern,replace,src,flags=re.S)
    if not prefix:
        src+='\n'+Path('oracle/calls.rs').read_text()
    path=d/(module+'_observed.rs')
    path.write_text(src)
    return str(path)
