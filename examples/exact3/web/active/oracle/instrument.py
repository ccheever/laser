"""Observe only successful generated calls, in disposable test builds."""
from pathlib import Path
import ast, json, re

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
        probe='\n        crate::observed("'+name+'");'
        # A real FFI call followed by an ignored result also has a trace.
        # Change valid return data after the call in the challenge build.
        damage={'web_active_auth_lower':'if out_ret>0 { outrows[3]=outrows[5]; }',
                'web_active_auth_declared':'out_ret=!out_ret;',
                'web_active_auth_refusal':'out_ret=0;'}
        for item in ['auth_factory','auth_seen','auth_reply_fields','account_script','auth_runtime']:
            damage['web_active_'+item]='if out_ret>0 && dst[0].is_ascii() { dst[0]^=1; }'
        if name in damage:
            probe+='\n        if crate::substituted("'+name+'") { '+damage[name]+' }'
        return body[:at]+probe+body[at:]
    src=re.sub(pattern,replace,src,flags=re.S)
    if not prefix:
        src+='\n'+Path('oracle/calls.rs').read_text()
        # Rust's public API returns Option<&'static str>. Embed the same
        # four literal constants. Only the runtime K call selects a message.
        refusal=Path('auth.lsrk').read_text().split('pub fn web_active_auth_refusal(',1)[1].split('\n\n',1)[0]
        strings=re.findall(r'web_events_copy\(s: (b"[^"]*")',refusal)
        assert len(strings)==4
        src+="\npub fn static_diagnostic(text:&str)->&'static str {match text {\n"
        for item in strings:
            word=json.dumps(ast.literal_eval(item).decode(),ensure_ascii=False)
            src+=f"{word} => {word},\n"
        src+=' _=>panic!("unknown K diagnostic"), }}\n'
    path=d/(module+'_observed.rs')
    path.write_text(src)
    return str(path)
