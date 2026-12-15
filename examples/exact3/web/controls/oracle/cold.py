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
    # Compare diagnostic tags against the original enum declaration order.
    diag=(rust/'diag/src/lib.rs').read_text()
    def ordinal(ty):
        variants=re.search('pub enum '+ty+r' \{([^}]+)\}',diag)[1]
        names=re.findall(r'(?m)^    (\w+),',variants)
        field=re.search('exact_diag::'+ty+'::(\w+)',(rust/'web/src/control/needs.rs').read_text())[1]
        return names.index(field)
    assert ordinal('Class')+(ordinal('Severity')<<8)==int(Path('oracle/level.tsv').read_text())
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
    level=int(Path("oracle/level.tsv").read_text())
    cases=[f"pub fn test_web_controls_severity() -> bool:\n\treturn web_control_level()=={level}\n"]
    for i,line in enumerate(Path('oracle/cold.tsv').read_text().splitlines()):
        op,*parts,answer=line.split()
        if op=='unmatched':
            region,value,arm=map(int,parts)
            tag,bit=[(4,0),(1,0),(1,1),(3,0),(5,4)][value]
            cases.append(f"""pub fn test_web_controls_path_{i}() -> bool:
	var nodes: FixedArray[u32,2]=fixed_new()
	var arms: FixedArray[u32,6]=fixed_new()
	var cursor: FixedArray[u32,5]=fixed_new()
	nodes[1]=1
	arms[2]={region}
	arms[4]={arm}
	arms[5]=17
	cursor[0]=1
	let request=web_control_guard(nodes: nodes.as_slice(), arms: arms.as_slice(), reply: 5, edit state: cursor.as_mut_slice())
	if request==0: return {region}==0 and not {answer}
	if request!=17: return false
	let value=web_control_value(tag: {tag}, bit: {bit})
	if value!={value}: return false
	return web_control_guard(nodes: nodes.as_slice(), arms: arms.as_slice(), reply: value, edit state: cursor.as_mut_slice())=={(-1 if answer=="true" else 0)}
""")
        names={'initial':'routed resources router owned persist','unmatched':'region value arm',
               'pure':'op arg flags init','literal':'first second extra'}[op].split()
        assert len(names)==len(parts)
        fields=', '.join(k+': '+v for k,v in zip(names,parts))
        cases.append(f'pub fn test_web_controls_cold_{i}() -> bool:\n\treturn web_control_{op}({fields})=={answer}\n')
    return '\n'.join(cases)
