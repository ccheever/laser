"""Install the resolver's loan consumers while preserving the original test module."""
from pathlib import Path
def install(text):
    def splice(start,end,new):
        nonlocal text
        a=text.index(start)
        b=text.index(end,a)
        text=text[:a]+new+text[b:]
    def change(old,new):
        nonlocal text
        assert old in text,old
        text=text.replace(old,new)
    base=Path('oracle/adapter')
    change('    let mut result = Packages {','''    let flags=initial_flags(plan)?;
    let mut purposes=vec![];
    let mut callbacks=vec![];
    let mut result = Packages {''')
    change('calls: has_calls(plan),','calls: flags&1!=0,')
    change('views: has_views(plan),','views: flags&2!=0,')
    change('''        result.purposes.extend(access.purposes);
        result.callbacks.extend(access.schemes);''','''        for (k,v) in access.purposes{
            super::bridge::field(&mut purposes,&k);
            super::bridge::field(&mut purposes,&v);
        }
        for scheme in access.schemes{super::bridge::field(&mut callbacks,&scheme);}''')
    splice('            if schema.streams.iter().any(', '            if let Some((view, method))', (base/'member.rs').read_text())
    splice('            if !schema.operations.iter().any(', '        }\n        let mut input=vec![];', '')
    splice('    result\n        .routes', '    Ok(result)', '    emit_maps(&mut result,&purposes,&callbacks,local::release(app,plan,target)?)?;\n')
    change('        let mut registry = String::new();','        let (mac,clipboard,_)=ctx.application_flags(separate,&[])?;\n        let mut registry = String::new();')
    change('self.route_source(ctx.sdk_name == "macosx",','self.route_source(mac,')
    splice('        // On AppKit, scanning','        if self.provider_rows.is_empty()', '        let (_,_,app_flags)=ctx.application_flags(separate,&flags)?;\n')
    change('!ctx.clipboard','!clipboard')
    return (text[:text.index('pub fn has_calls(')]+(base/'loan.rs').read_text()+text[text.index('pub fn has_calls('):])
