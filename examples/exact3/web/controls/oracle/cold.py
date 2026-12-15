"""Isolate the pinned predicates. Bind plan tables with one instruction per query."""
import json,re
from pathlib import Path
from probes import routine

def reference(work,rust,run):
    schema=json.loads((rust/'plan/tables/format.json').read_text())
    admission=(rust/'web/src/control/admission.rs').read_text()
    pure=routine(admission,'pure_s0')
    new=routine(admission,'new')
    initial=new[new.index('if plan.facts'):new.index('let mut s0')]
    eligible=new[new.index('if plan.router'):new.index('let ops')]
    body=new[new.index('ops.iter().any'):new.index(' {\n                continue;',new.index('ops.iter().any'))]
    absent=routine(admission[admission.index('fn pure_s0'):],'absent')
    unmatched=absent[absent.index('match (region.kind, val)'):absent.index(';\n                            if unmatched')]
    source='#![allow(dead_code)]\n'
    for name,table in [('Opcode','opcodes'),('Stdlib','stdlib')]:
        names=[v['name'] for v in schema[table]]
        values=[s[0].upper()+s[1:] for s in names]
        source+='#[derive(Clone,Copy,PartialEq)] #[repr(u8)] enum '+name+'{'+','.join(values)+'}\n'
        source+='impl '+name+' {const ALL:[Self;'+str(len(values))+']=['+','.join('Self::'+v for v in values)+'];fn from_wire(v:u8)->Option<Self>{Self::ALL.get(v as usize).copied()}}\n'
    source+=Path('oracle/cold.rs').read_text()
    for key,value in [('PURE',pure),('INIT',body),('UNMATCHED',unmatched),('START',initial),('ELIGIBLE',eligible)]:
        source=source.replace('/*'+key+'*/',value)
    path=work/'cold.rs'
    path.write_text(source)
    run('rustc','--edition=2021','-O',path,'-o',work/'cold')
    return run(work/'cold')

def tests():
    cases=[]
    for i,line in enumerate(Path('oracle/cold.tsv').read_text().splitlines()):
        op,*parts,answer=line.split()
        names={'initial':'routed resources router owned persist','unmatched':'region value arm',
               'pure':'op arg flags init','literal':'first second extra'}[op].split()
        assert len(names)==len(parts)
        fields=', '.join(k+': '+v for k,v in zip(names,parts))
        cases.append(f'pub fn test_web_controls_cold_{i}() -> bool:\n\treturn web_control_{op}({fields})=={answer}\n')
    return '\n'.join(cases)
