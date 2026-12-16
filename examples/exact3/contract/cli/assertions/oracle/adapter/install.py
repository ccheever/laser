"""Bypass the selected Rust bodies only inside the scratch suite."""
from pathlib import Path
import hashlib, os, subprocess

here=Path(__file__).parent

def splice(source,first,end,part):
    start=source.index(first)
    return source[:start]+(here/part).read_text()+'\n'+source[source.index(end,start):]

def install(work,rust):
    tree=work/'tree'
    assert (tree/'.cli-scratch-copy').exists()
    src=Path('contract/cli/src')
    digest=hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()
    def read(name):
        return (rust/src/(name+'.rs')).read_text()
    def write(name,body):
        (tree/src/(name+'.rs')).write_text(body+f'\n// Native library {digest}\n')
    write('route_pages',(here/'pages.rs').read_text())
    vn=splice(read('vnext'),'pub(crate) fn format_value','fn eval_code','format.rs')
    vn+='\n'+(here/'value.rs').read_text()+'\n'+(here/'payload.rs').read_text()
    vn=vn.replace('name == "#locale" || name == "#format"','cli_k::cli_assert_slot(name.as_bytes()).unwrap()')
    vn=vn.replace('pub(crate) derive_cache: BTreeMap<u32, Value>,','index: Vec<u32>, derive_cache: Payloads,')
    vn=vn.replace('derive_cache: BTreeMap::new(),','index: vec![0;plan.derives.len()+1], derive_cache: Payloads::new(plan.derives.len()),')
    vn=splice(vn,'    fn derive(&mut self','    fn executable','derive.rs')
    vn=vn[:vn.index('fn eval_code')]+vn[vn.index('pub(crate) fn assert_err'):]
    vn=splice(vn,'/// Evaluate all top-level','/// Export all source-resident','asserts.rs')
    vn=splice(vn,'pub fn previews_json','/// Answer','preview.rs')
    vn+='\n'+(here/'preview_input.rs').read_text()
    vn=splice(vn,'pub fn why_path_json','struct ProvenanceCtx','query.rs')
    vn=splice(vn,'fn component_blast_radius','fn collect_ident_refs','why.rs')
    edges=(here/'edges.rs').read_text()
    edges=edges[:edges.index('    for (name,components)')]+"""    for p in &c.provides {
        for component in injectors.get(&p.name) {edge(4,&p.name,component);}
    }
"""+edges[edges.index('    let names ='):]
    vn+='\n'+edges+'\n'+(here/'links.rs').read_text()
    vn=vn.replace('&BTreeMap<String,Vec<String>>',"&WhyLinks<'_>")
    vn=vn.replace('use std::collections::{BTreeMap, BTreeSet};','use std::collections::BTreeSet;')
    vn=vn[:vn.index('    // Precompute cross-file')]+"""    let providers_of=WhyLinks::new(file.components.iter().flat_map(|c|
        c.provides.iter().map(move |p|(p.name.as_str(),c.name.as_str()))));
    let injectors_of=WhyLinks::new(file.components.iter().flat_map(|c|
        c.injects.iter().map(move |p|(p.name.as_str(),c.name.as_str()))));
""" +vn[vn.index('    // Top-level `fn`.'):]
    for recv in ['providers_of.get(&inj.name)','injectors_of.get(&b.name)']:
        vn=vn.replace(recv+'.cloned().unwrap_or_default()',recv)

    vn=splice(vn,'fn collect_ident_refs','fn stmts_assign','matches.rs')
    vn+='\n'+(here/'refs_input.rs').read_text()
    i=vn.index('fn collect_why_matches')
    j=vn.index('fn find_symbol_callers',i)
    names=vn[i:j]
    for owner,member in [('router.slot','r.name')]+[('c.name',x+'.name') for x in ('p','inj','b','st','d','r','m','a')]:
        old=member+' == query || format!("{}.{}", '+owner+', '+member+') == query'
        assert names.count(old)==1,old
        names=names.replace(old,f'why_selected(1,&{owner},&{member},query)')
    names=names.replace('api == query || format!("{api}.{ep}") == query','why_selected(2,api,ep,query)')
    for bare in ('f.name','s.name','e.name','ename','st.name','d.name','src.name','router.slot','c.name'):
        old='if '+bare+' == query'
        assert names.count(old)==1,old
        names=names.replace(old,f'if why_selected(0,"",&{bare},query)')
    assert '== query' not in names
    vn=vn[:i]+names+vn[j:]
    vn=vn.replace('use exact_plan::{Code, Plan, SlotsId, Value};','use exact_plan::{Plan, SlotsId, Value};')
    write('vnext',vn)
    sc=read('assert_scenarios')
    sc=splice(sc,"fn format_snapshot","fn value_is_finite","diff.rs")
    sc+="\n"+(here/"slot_bytes.rs").read_text()
    sc=splice(sc,"struct PureScenario","    fn executable(","scope.rs")
    sc=sc[:sc.index('        if let Some(allowed)')]+'''        let Some(state)=&mut self.transaction else { return Err(Trap::Malformed {pc}) };
        let handle=cli_k::cli_scenario_store(slot.0,state).unwrap();
        if handle==u32::MAX-1 { return Err(Trap::WriteNotDeclared {pc,slot:slot.0}); }
        if handle==u32::MAX { return Err(Trap::Malformed {pc}); }
        self.slots.put(handle,&val);
        Ok(())
''' +sc[sc.index('    }\n}\n\nimpl PureScenario'):]
    sc=sc.replace('let mut slots = vec![Value::Unit; plan.slots.len()];','let mut slots=Payloads::slots(plan.slots.len());')
    sc=sc.replace('let mut cached_derives = vec![None; plan.derives.len()];','let cached_derives=Payloads::new(plan.derives.len());')
    sc=sc.replace('read_slots: &','slots: &mut ').replace('write_slots: None,','transaction: None,')
    sc=sc.replace('allowed_writes: None,','').replace('cached_derives: &mut ','cached_derives: &')
    sc=sc.replace('slots[i] = val;\n            }','slots.put(i as u32,&val);\n            }')
    sc=sc.replace('let mut scenario = Self {','let mut scenario = Self { projection:None,')
    sc=sc[:sc.index('        self.cached_derives.fill')]+'''        self.cached_derives=Payloads::new(self.plan.derives.len());
        let tags:Vec<u8>=self.plan.derives.iter().zip(&self.derives).map(|(d,step)|
            u8::from(d.owner.is_some())+2*u8::from(step.is_some())).collect();
        let mut ids=vec![0;tags.len()];
        let count=cli_k::cli_derive_order(&tags,&mut ids).unwrap();
        for &id in &ids[..count as usize] {
            let i=id as usize;
            let d=&self.plan.derives[i];
            let steps=self.derives[i].clone().unwrap();
''' +sc[sc.index('            let mut scope = PureScope',sc.index('        self.cached_derives.fill')):]
    sc=sc.replace('self.cached_derives[i] = Some(val);','self.cached_derives.put(id,&val);')
    sc=sc.replace('fn slot(&self, name:', 'fn slot(&mut self, name:').replace('self.slots.get(idx)','self.projection=self.slots.get(idx as u32); self.projection.as_ref()')
    sc=sc.replace('fn derive(&self, name: &str) -> Option<&Value>', 'fn derive(&self, name: &str) -> Option<Value>')
    sc=sc.replace('self.cached_derives.get(idx).and_then(|v| v.as_ref())','self.cached_derives.get(idx as u32)')
    sc=sc.replace('snapshot_slots(runner: &PureScenario','snapshot_slots(runner: &mut PureScenario').replace('snapshot_slots(&runner,','snapshot_slots(&mut runner,')
    sc=splice(sc,'        let saved = self.slots.clone();','    }\n}\n\n/// Evaluate every','action.rs')
    sc=splice(sc,"    let mut turns = 0usize;","fn check_component_purity","turns.rs")
    for role,pattern,j in [(2,'req_{step_idx}_{req_idx}','req_idx'),(3,'arg_{step_idx}_{arg_idx}','arg_idx'),
                           (5,'expect_{step_idx}_lhs','0'),(6,'expect_{step_idx}_rhs','0')]:
        old='format!("__assert_'+pattern+'")'
        assert sc.count(old)==1,old
        sc=sc.replace(old,f'turn_name({role},step_idx,{j})')
    sc=sc[:sc.index('/// Hard turn cap')]+sc[sc.index('const NAV_VERBS'):]
    sc=sc[:sc.index('fn value_is_finite')]+'''fn value_is_finite(v:&Value)->bool {
        cli_k::cli_value_is_finite(&crate::vnext::prefix(v)).unwrap()
    }

''' +sc[sc.index('fn check_state_invariants'):]
    sc=sc[:sc.index('                        let ok = match (&r.kind')]+'''                        let (kind,lo,hi) = match &r.kind {
                            RefinementKind::Range {min,max} => (1,min.to_bits(),max.to_bits()),
                            RefinementKind::NonEmpty => (2,0,0),
                        };
                        let ok=cli_k::cli_assert_refinement(&crate::vnext::prefix(val),kind,lo,hi).unwrap()==0;
''' +sc[sc.index('                        if !ok {',sc.index('fn check_state_invariants')):]
    sc=sc.replace('Expr::Ident(n, _) if n == "now"', 'Expr::Ident(n, _) if cli_k::cli_assert_effect(n.as_bytes(),b"",false,false).unwrap()==2')
    i=sc.index('                if matches!(',sc.index('fn check_expr_purity'))
    sc=sc[:i]+'''                if cli_k::cli_assert_effect(n.as_bytes(),b"",true,false).unwrap()==3 '''+sc[sc.index('=>',i):]
    sc=sc.replace('Expr::Ident(n, _) => n == rslot','Expr::Ident(n, _) => cli_k::cli_assert_effect(n.as_bytes(),rslot.as_bytes(),false,true).unwrap()==1')
    sc=sc.replace('Expr::Call(n, _, _) => NAV_VERBS.contains(&n.as_str())','Expr::Call(n, _, _) => cli_k::cli_assert_effect(n.as_bytes(),rslot.as_bytes(),true,true).unwrap()==1')
    sc=sc[:sc.index('const NAV_VERBS')]+sc[sc.index('/// Pure hostless'):]
    sc=sc.replace('    let prefix = format!("{orig}#");','')
    for row,owned in [('d','d.owner.is_some()'),('a','false')]:
        for op,rank in [(' == orig',2),('.starts_with(&prefix)',1)]:
            old=('d.owner.is_none() && ' if row=='d' else '')+f'plan.str({row}.name)'+op
            assert old in sc
            sc=sc.replace(old,f'cli_k::cli_assert_lifted(plan.str({row}.name).as_bytes(),orig.as_bytes(),{owned}).unwrap()=={rank}')
    write('assert_scenarios',sc)
