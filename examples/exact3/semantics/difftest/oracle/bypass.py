"""Inject early returns into separate copies in the oracle build only."""
from pathlib import Path
import re

def copies():
    folder=Path('oracle/adapter')
    cases={
        'rng':dict(new='Self(0)',next_u64='0',below='1',chance='false',pick='&xs[0]',
                   range='0',weighted='0'),
        'census':dict(observe='vec![]',passed='true'),
        'mirror':dict(apply='Ok(())',test_id='None',preorder='vec![]'),
        'state_path':dict(value='None',item='None'),
        'lean_string':dict(string='String::new()'),
        'refusal':dict(refusal_class='"unclassified"'),
    }
    pieces=['use crate::dt_ffi;', (folder/'entry_test.rs').read_text()]
    n=0
    for module,targets in cases.items():
        s=(folder/(module+'.rs')).read_text()
        if module=='state_path':
            s=s.replace('fn item(', 'pub(super) fn item(')
        for name,early in targets.items():
            n+=1
            owner='' if module=='refusal' else 'super::'
            branch=f' if {owner}SKIP.get()=={n} {{return {early};}}'
            s,m=re.subn(r'\bfn '+name+r'\b[^{]*\{',lambda m:m.group()+branch,s)
            assert m==1,(module,name)
        if module!='refusal':
            s='mod '+module+' {\n'+s+'\n}'
        pieces.append(s)
    return '#![allow(dead_code, unused_imports)]\n'+'\n'.join(pieces)+f'\nconst ENTRIES:usize={n};\n'
