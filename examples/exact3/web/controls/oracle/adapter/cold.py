"""Connect immutable plan and source-map views to control requests."""
from pathlib import Path

def install(path,edit):
    edit(path,'outside','    k::web_control_reference(for_plan(plan).decision.awaited.is_some() as u32).unwrap()')
    s=path.read_text()
    def replace(before,after):
        nonlocal s
        assert s.count(before)==1, before
        s=s.replace(before,after)
    replace('(text.op == Opcode::Str && end.op == Opcode::Return && code.next().is_none())',
            'k::web_control_literal(text.op as u8, end.op as u8, code.next().is_some() as u8).unwrap()')
    a=s.index("struct ColdS0<'a>")
    b=s.index("const AWAITED:",a)
    s=s[:a]+Path('oracle/adapter/scope.rs').read_text()+'\n'+s[b:]
    # Only the original inline tests read the rule file. Production
    # decisions come directly from K's classifier and description table.
    replace('#[derive(Deserialize)]','#[cfg(test)]\n#[derive(Deserialize)]')
    replace('#[derive(Clone, Copy, serde::Serialize)]','#[derive(Clone, Copy)]')
    s=s.replace('    #[serde(skip_serializing_if = "Option::is_none")]\n','')
    replace('fn decide(rule:', '#[cfg(test)]\nfn decide(rule:')
    replace('use serde::Deserialize;', '#[cfg(test)]\nuse serde::Deserialize;')
    replace('use std::collections::{BTreeMap, BTreeSet};','use std::collections::BTreeMap;')
    replace('use exact_core_eval::{lower as lower_eval, run as eval_run, Scope, Step, Trap};','')
    replace('SlotsId, Stdlib, Value,','SlotsId, Stdlib,')
    replace('EventKind, HandlersRow, NodesId','EventKind, NodesId')
    a=s.index('        let (file, span) = match self')
    b=s.index('        crate::provenance::location(',a)
    s=s[:a]+'''        let (tag,site)=match self {
            Self::Node(i)=>(1,i), Self::Binding(i,..)=>(2,i), Self::Handler(i,..)=>(3,i),
            Self::Region(i)=>(4,i), Self::Slot(i)=>(5,i as usize), Self::Action(i)=>(6,i as usize)
        };
        let mut request=k::web_control_origin(tag,0).unwrap();
        let (file,span)=loop {
            let result=match (request,self) {
                (1,_)=>node(site),
                (2,Self::Binding(_,kind,id))=>map.binding_source(site,kind,id),
                (3,Self::Handler(_,event))=>map.handler_source(site,event),
                (4,_)=>map.region(site).map(|(path,(span,_))|(path,span)),
                (5,_)=>map.declared(plan.str(plan.slots[site].name)),
                (6,_)=>map.declared(plan.str(plan.actions[site].name)),
                _=>return None
            };
            if let Some(value)=result { break value }
            request=k::web_control_origin(request,1).unwrap();
        };
''' +s[b:]
    path.write_text(s)
    edit(path,'decide','''    let i=CONTROL_STRINGS.iter().position(|(name,_)| *name==rule.class).unwrap();
    decode_decision(i as u32 + 17*u32::from(absent.is_some()))''')
    edit(path,'codes','''    let bindings: Vec<_>=node.bindings.iter().map(|id| plan.binding(id)).collect();
    let surface=node.surface.map(|s|&plan.surfaces[s.0 as usize]);
    let args:Vec<_>=surface.into_iter().flat_map(|s|s.args.iter()).collect();
    let mut result=Vec::new();
    loop {
        let pair=k::web_control_code(bindings.len() as u32,args.len() as u32,result.len() as u64).unwrap();
        if pair==0 {return result}
        let binding=bindings[pair as u32 as usize-1];
        let arg=(pair>>32) as usize;
        let code=if arg==0 {binding.expr} else {plan.surface_args[args[arg-1].0 as usize].expr};
        result.push((binding,code));
    }''')
    edit(path,"verdict<'a>",'''    let cell=&plan.facts.early_input;
    let h=k::web_control_verdict(cell.get().is_some() as u32,0).unwrap();
    if h==0 {
        let value=Rc::new(classify(plan));
        assert_eq!(k::web_control_verdict(cell.get().is_some() as u32,1).unwrap(),1);
        assert!(cell.set(value).is_ok());
    }
    cell.get().unwrap()''')
