from pathlib import Path

local=Path('themes/oracle')

def prepare(c,stock):
    pass

def instrument(c,dst,example):
    for name in ('astryx','tailwind','shadcn'):
        path=dst/'import'/(name+'.rs')
        s=path.read_text()
        if name=='shadcn':
            s=s.replace('fn segments(', 'pub(crate) fn segments(')
        else:
            s=s.replace('enum Kind {','pub(crate) enum Kind {').replace('fn kind(', 'pub(crate) fn kind(')
        if name=='astryx':
            s+=package(s)
            s=s.replace("mapped -= super::landing::settle(", "crate::samples::after(mapped,&tokens,&sources,&unmapped);mapped -= super::landing::settle(")
            s=s.replace("kinds::unfolded(tokens, &[], design, vocab);","kinds::unfolded(tokens, &[], design, vocab);crate::samples::reasons(&why);")
            s=s.replace("let why = kinds::unfolded(tokens,", "crate::samples::before(tokens,unmapped);let why = kinds::unfolded(tokens,")
        if name=='tailwind':
            side=s[s.index("let side = if !rules.is_empty()"):s.index("let variant = ats.iter()")]
            s+='\npub(crate) fn probe(selectors:&[String])->Result<bool,String>{let rules:[u8;0]=[];'+side+'side}\n'
        if name=='astryx':
            s+='\npub(crate) fn local_name(var:&str,prefix:&str)->String{\n'+s[s.index('let rest = var\n            .strip_prefix("--astryx-theme-")'):s.index('let report = |why:',s.index('for (var, value) in &local'))]+'name\n}\n'
        for fun in ("targets","looks_like_length","block_of","custom_variant","resets"):
            s=s.replace("fn "+fun+"(", "pub(crate) fn "+fun+"(")
        c.write(path,s)
    f=dst/'import/mod.rs'
    c.write(f,f.read_text().replace('mod kinds;','pub(crate) mod kinds;'))
    f=dst/'import/kinds.rs'
    c.write(f,f.read_text().replace('pub(super) fn bare(', 'pub(crate) fn bare('))
    c.write(dst/'twire.rs',packet())
    return example.replace("mod samples {","mod twire;mod samples {")

def packet():
    return Path("check/oracle/design.rs").read_text()+(local/"packet.rs").read_text()

def package(s):
    start=s[s.index('let refuse = |m: String|'):s.index('let mut unmapped = Vec::new();')]
    names=s[s.index('let mut names: Vec'):s.index('        let report = |why:')]
    local=s[s.index('    let local = doc'):s.index('        let rest = var\n            .strip_prefix("--astryx-theme-")')]
    return '''
pub(crate) fn package(json:&str,prefix:&str,out:&mut Vec<u8>)->Result<(),Vec<Diagnostic>>{
    out.extend(0u32.to_le_bytes());
'''+start+names+'''
        crate::samples::side_row(out,0,var,&shown,l.as_deref(),d.as_deref(),None,prefix);
    }
'''+local+'''
        let side=|m:&serde_json::Map<String,Value>|m.get(var).and_then(Value::as_str).map(str::to_string);
        let prev=match (side(light),side(dark)){
            (Some(l),Some(d)) if l!=d=>Some(format!("{l} | {d}")),
            (Some(v),_)|(_,Some(v))=>Some(v),_=>None,
        };
        crate::samples::side_row(out,1,var,&shown,value.as_str(),None,prev.as_deref(),prefix);
    }
    Ok(())
}
'''
