"""Install the same extra entry test in the reference and replacement crates."""
from pathlib import Path
import re

SUBJECTS = ['panels','sites','visibility','tags']
SIGNATURE = re.compile(r'^ *(?:pub(?:\(\w+\))? fn (\w+)|fn (default)\b)[^{]*\{',re.M)


def entries():
    names=[]
    for name in SUBJECTS:
        for a,b in SIGNATURE.findall(Path('oracle/adapter',name+'.rs').read_text()):
            names.append(a or b)
    assert names and len(names)==len(set(names))
    return sorted(names)


def early_return(match):
    name=match[1] or match[2]
    answer={
        'mount':'Ok(())',
        'default':'Self::decode(&[0,0,NONE,0,0,NONE,0,0],NodesId(0),None)',
    }.get(name,'Default::default()')
    return match[0]+'\n    #[cfg(test)] if crate::sites_audit::SKIP.get() { return '+answer+'; }'


def track(match):
    name=match[1]
    op='op' if name=='cp_sites_query' else '0'
    return match[0]+f'''
    #[cfg(test)] if crate::sites_audit::ACTIVE.get() {{
        crate::sites_audit::HITS.with_borrow_mut(|hits| hits.push(("{name}",{op})));
    }}'''


def instrument(src, work, mode):
    audit=Path('oracle/audit.rs').read_text()
    assert sorted(re.findall(r'observe!\(\s*(\w+),',audit))==entries()
    adapter=mode=='adapter'
    (src/'sites_audit.rs').write_text(audit+'\nconst ADAPTER: bool = '+str(adapter).lower()+';\n')
    with (src/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod sites_audit;\n')
    if not adapter: return
    for name in SUBJECTS:
        path=src/(name+'.rs')
        path.write_text(SIGNATURE.sub(early_return,path.read_text()))
    abi=(work/'abi/query.rs').read_text()
    watched=re.sub(r'let st = unsafe \{ laser_(cp_\w+)\(.*\n    LaserError::from_status\(st\)\?;',track,abi)
    assert watched.count('sites_audit::ACTIVE')==abi.count('pub fn cp_')>0
    (work/'abi/audited.rs').write_text(watched)

READERS=['cp_clock_minutes','cp_sites_word','cp_visibility_selected',
         'cp_sites_may_emit_none','cp_sites_diagnostic','cp_sites_query','table_part','form_control']


def function(text,name):
    start=text.index('fn '+name+'(')
    return text[start:text.index('\n}',start)+2]+'\n'


def generated(src, original):
    sites=(original/'sites.rs').read_text()
    visibility=(original/'visibility.rs').read_text()
    observer=Path('oracle/probe.rs').read_text()
    words=next(line for line in observer.splitlines() if line.startswith('const WORDS:'))
    code=Path('oracle/generated.rs').read_text()+'\n'+words+'\n'
    code+=function(observer,'word')+function(visibility,'selected')
    code+=function(sites,'clock_minutes')+function(sites,'may_emit_none')
    code+=function(sites,'literal_prop')+function(sites,'progress')
    code+=function(sites,'table_part')+function(sites,'form_control')
    (src/'sites_generated.rs').write_text(code)
    with (src/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod sites_generated;\n')
