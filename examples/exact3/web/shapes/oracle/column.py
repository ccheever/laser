"""Read the pinned conditions directly for isolated plan-edge probes."""
from pathlib import Path

def column(s,capture):
    def cut(start,end):
        i=s.index(start,s.index('fn column('))
        return s[i:s.index(end,i)]
    test=cut('if node.node_type != kind','        for index in node.bindings')
    program=cut('let stringify = match ops.as_slice()', '    let slot = ops')
    effect=cut('if crate::active::walk(plan, vec![body])', '    let mut record =')
    prop=cut('            if crate::projection::props::hatch', '\n        }')
    if capture:
        # Supply immutable plan records in lieu of unrelated plan constructors.
        test=test.replace('node.node_type','actual').replace('node.surface.is_some()', 'surface').replace('node.handlers.len','count')
        test=test[:test.index('|| census')]+'|| selected {return None;}'
        program=program.replace('Stdlib::ToString as u64','1')
        effect=effect.replace('crate::active::walk(plan, vec![body])','ops')
        effect=effect.replace('plan.derives[i.args[0] as usize].owner.is_some()', 'i.args[0]!=0').replace('plan.slots[i.args[0] as usize].owner.is_some()', 'i.args[0]!=0')
        prop=prop.replace('crate::projection::props::hatch(&b)','hatch').replace('continue;', 'return Some("-");',1)
        prop=prop.replace('text_binding = Some(index);\n                continue;', 'return Some("T");')
        prop=prop.replace('let value = literal(plan, b.expr)?;', 'let Some(value)=literal else{return Some("?")};')
        prop=prop[:prop.index('test_id = value;')]+'return Some("I");\n            }\n            '+prop[prop.index('if b.written'):]
        prop=prop.replace('is_column = value == "column";','return Some(if value=="column"{"C"}else{"c"});')
        prop=prop.replace('is_button = value == "button";','return Some(if value=="button"{"B"}else{"b"});')
        prop=prop[:prop.index('properties.push(')]
        probes=Path('oracle/plan-cases.rs').read_text()+Path('oracle/column-cases.rs').read_text()
        return s+'\n'+probes.replace('// NODE',test).replace('// LEAF',program).replace('// EFFECT',effect).replace('// PROPERTY',prop)
    s=s.replace(test,"""let selected=census.sites.get(site).is_some_and(|s|s.get("selections").is_some());
        let a=[level as u32,node.node_type as u32,kind as u32,node.surface.is_some() as u32,node.handlers.len,selected as u32];
        if crate::shapes_bridge::emit(7,&a,&[])=="0"{return None;}
""")
    s=s.replace(prop,Path('oracle/adapter/properties.rs').read_text())
    s=s.replace(program,"""let tags=ops.iter().map(|i|match i.op {
        Opcode::LoadSlot=>1,Opcode::Return=>2,Opcode::Call if i.args[0]==Stdlib::ToString as u64=>3,_=>0
    }).collect::<Vec<_>>();
    let stringify=match crate::shapes_bridge::emit(6,&tags,&[]).as_str(){"T"=>true,"S"=>false,_=>return None};
""")
    return s.replace(effect,"""let mut effects=Vec::new();
    for i in crate::active::walk(plan,vec![body]){
        effects.extend(match i.op {
            Opcode::LoadItem|Opcode::LoadBound|Opcode::LoadIndex=>[1,0],
            Opcode::LoadDerive=>[2,plan.derives[i.args[0] as usize].owner.is_some() as u32],
            Opcode::LoadSlot|Opcode::StoreSlot=>[3,plan.slots[i.args[0] as usize].owner.is_some() as u32],
            _=>[0,0],
        });
    }
    if crate::shapes_bridge::emit(8,&effects,&[])=="X"{return None;}
""")


def link_records(s):
    def replace(start,end,file):
        i=s.index(start)
        return s[:i]+Path('oracle/adapter/'+file+'.rs').read_text()+s[s.index(end,i):]
    s=s.replace('use serde_json::{json, Value};','#[cfg(test)] use serde_json::{json, Value};')
    s=s.replace('groups: Vec<Vec<Value>>','groups: Vec<Vec<ShapeRecord>>')
    s=s.replace('record: Value,','record: ShapeRecord,')
    s=s.replace('properties: Vec<(usize, BindingKind, u16, Option<Value>)>','properties: String')
    s=replace('fn literal(', '    let mut text_binding', 'records')
    i=s.index('    let handler_id = plan.node')
    s=s[:i]+'    let body=plan.action(action).body;\n    '+s[s.index('let mut effects=',i):]
    s=replace('    let mut record = vec![', '    let fast =', 'assemble')
    s=s.replace('record: Value::Array(record),','record,').replace('action: handler.action,','action,')
    return s.replace('serde_json::to_string(&self.groups).unwrap()', '''let sizes=self.groups.iter().map(|g|g.len().try_into().unwrap()).collect::<Vec<_>>();
        let records=self.groups.iter().flatten().map(|r|r.raw.as_str()).collect::<Vec<_>>();
        crate::shapes_bridge::emit(69,&sizes,&records)''')
