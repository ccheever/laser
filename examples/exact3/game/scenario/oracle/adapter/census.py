"""Track which unmodified tests actually call a generated K binding."""
import re

def traced(s):
    src=(s/'abi/sc.rs').read_text()
    out=s/'observed.rs'
    code='''#[path="abi/sc.rs"] mod k;
use k::LaserError;
thread_local! { static ENTERED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
'''
    for head,name,params in re.findall(r'^(pub fn (sc_\w+)\((.*?)\) -> Result<.*?>) \{',src,re.M):
        args=','.join(p.split(':')[0].strip() for p in params.split(','))
        code+=head+' {\n    let result=k::'+name+'('+args+');\n'
        code+='    ENTERED.with(|v| if std::thread::current().name()!=Some("main") && !v.replace(true) { eprintln!("SC_RETURN '+name+'"); });\n    result\n}\n'
    out.write_text(code)
    return out

def tally(log):
    hits={}
    for chunk in re.split(r' +Running ',log)[1:]:
        which=chunk.split(' (')[0]
        names=re.findall(r'^test (\S+) \.\.\. ok$',chunk,re.M)
        if not names: continue
        seen=dict(re.findall(r'^---- (\S+) stdout ----\n(?:(?!^---- ).)*?SC_RETURN (sc_\w+)',chunk,re.M|re.S))
        hits[which]={n:seen.get(n) for n in sorted(names)}
    return hits
