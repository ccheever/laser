"""Replace only implemented private bodies in the disposable crate."""
from pathlib import Path

def install(tree,rust):
    src=tree/'web/src'
    def patch(file,rows):
        body=(rust/'web/src'/file).read_text()
        for name,impl in rows.items():
            pos=body.index('fn '+name+'(') if name not in ('data_resource_patch','changing_slots') else body.index("fn "+name+"<'a>(")
            start=body.index('{',pos)+1
            end=body.index('\n}',start)
            body=body[:start]+'\n    '+impl+'\n'+body[end:]
        (src/file).write_text(body)
    patch('bindings.rs',{
        'graph_controls':'''let (flags,owners)=selection_controls(plan);
    crate::web_k::web_bindings_selection(flags,&[],&[],&[],&owners,&[]).unwrap()&4!=0''',
        'selection_by':'''let (flags,ops,derives,reads)=selection_ops(plan,controls(plan));
    let regions=selection_regions(plan);
    let bits=crate::web_k::web_bindings_selection(flags,&ops,&derives,&reads,&[],&regions).unwrap();
    (bits&1!=0,bits&2!=0)''',
        'scoped':'''let owners=plan.slots.iter().map(|s|s.owner.is_some() as u32).collect::<Vec<_>>();
    crate::web_k::web_bindings_selection(selection_scope(plan),&[],&[],&[],&owners,&selection_regions(plan)).unwrap()&8!=0''',
        'dom':'crate::web_k::extended(12,sheet as u32 | ((scans as u32)<<1),source,pins,placement,0,0)',
        'scope_runtime':'''let f=&plan.facts;
    let flags=[f.flat_view.get(),covered,f.member_version.get(),crate::viewport_list::enabled(plan),
        f.member_collection.get(),f.development,f.tx_split,crate::routes::visit_state(plan),
        f.shapes.get().is_some_and(crate::shapes::Shapes::selected)]
        .into_iter().enumerate().fold(0,|bits,(i,v)|bits | ((v as u32)<<i));
    crate::web_k::extended(13,flags,runtime,"","",plan.nodes.len().try_into().unwrap(),slots.try_into().unwrap())''',
        'rollback':'crate::web_k::emit(0, cold.into(), source)',
        'viewport_members':'crate::web_k::emit(1,0,source)',
        'membership_reader':'crate::web_k::emit(2,flat as u32 | ((narrow as u32)<<1),source)',
        'hooks':'''let op=if rows==SCOPE_INSTANCE_HOOKS {3} else {assert_eq!(rows,SCOPE_COMMIT_HOOKS);4};
    crate::web_k::emit(op,0,source)''',
        'scoped_runtime':'crate::web_k::emit(5,0,source)',
        'cache_turn':'''let f=&plan.facts;
    let flags=f.covered_regions.get() as u32 | ((instances as u32)<<1)
        | ((f.cold_region.is_some() as u32)<<2) | ((f.binding_graph.get() as u32)<<3);
    crate::web_k::emit(6,flags,source)''',
        'cache_runtime':'crate::web_k::emit(7,plan.facts.covered_regions.get().into(),&runtime)',
        'data_resource_patch':'crate::web_k::emit(8,crate::expr::Helper::Data.needed(plan).into(),template).map(Into::into)',
        'region_store':'crate::web_k::emit(9,flat.into(),"").unwrap()',
        'runtime':'crate::web_k::emit(10,scoped.into(),"")',
        'length':'''binding.kind==exact_plan::BindingKind::Style &&
        crate::web_k::web_bindings_style(binding.id.into(),false,false).unwrap()&1!=0''',
        'changing_slots':'''plan.facts.changing_slots.get_or_init(|| {
        let handlers=crate::active::writable(plan).iter().copied().collect::<Vec<_>>();
        let scheduled=plan.timers.iter().map(|t| t.action)
            .chain(plan.mutations.iter().filter_map(|m|m.then))
            .flat_map(|a|plan.action(a).writes.iter()).map(|w|plan.write(w).slot.0).collect::<Vec<_>>();
        let delivered=plan.mutations.iter().map(|m|m.slot.0).collect::<Vec<_>>();
        let special=[plan.router,plan.locale,plan.format].into_iter().flatten().map(|s|s.0).collect::<Vec<_>>();
        let mut ids=vec![0;plan.slots.len()];
        let n=crate::web_k::web_bindings_changing_slots(ids.len().try_into().unwrap(),&handlers,&scheduled,&delivered,&special,&mut ids).unwrap();
        ids.truncate(usize::try_from(n).unwrap());
        ids.into_iter().collect()
    })''',
        'fixed_slot':'''let s=&plan.slots[id as usize];
    let flags=s.owner.is_some() as u32 | ((s.persist as u32)<<1);
    let ids=changing_slots(plan).iter().copied().collect::<Vec<_>>();
    crate::web_k::web_bindings_fixed_slot(id,flags,&ids,&[],&[],&[]).unwrap()''',
        'reachable_length':'''let nodes=plan.nodes.iter().flat_map(|n| [
        n.parent.map_or(0,|id|id.0+1),n.arm.map_or(0,|id|id.0+1),
        (n.node_type==exact_kernel_style::NodeType::Head as u8) as u32,
        n.bindings.iter().any(|id|live_length(plan,&plan.binding(id))) as u32
    ]).collect::<Vec<_>>();
    let arms=plan.arms.iter().enumerate().flat_map(|(i,a)|{
        let r=plan.region(a.region);
        [r.parent.map_or(0,|id|id.0+1),r.arm.map_or(0,|id|id.0+1),
        dead_length_arms(plan).contains(&exact_plan::ArmsId(i as u32)) as u32]
    }).collect::<Vec<_>>();
    crate::web_k::web_bindings_reachable_length(&nodes,&arms).unwrap()''',
    })
    from adapter.select import apply
    apply(src/'bindings.rs')
    caller=src/'bindings.rs'
    caller.write_text(caller.read_text().replace('RowPlan::new(', 'RowPlan::new(id,'))
    (src/'binding-constants.rs').write_text(Path('oracle/adapter/constants.rs').read_text()+'\n'+Path('oracle/adapter/plan.rs').read_text())
    patch('binding-styles.rs',{
        'numeric':'''if crate::web_k::web_bindings_style(b.id.into(),false,false).unwrap()&2==0 { return None }
    StyleId::from_bit(b.id.into())''',
        'live_choice':'''b.kind==exact_plan::BindingKind::Style && crate::web_k::web_bindings_style(b.id.into(),
        crate::active::depends(plan,b.expr),crate::active::reads_state(plan,b.expr)).unwrap()&4!=0''',
    })
    from adapter.style import replace
    replace(src/"binding-styles.rs")
    old=(rust/'web/src/binding_elide.rs').read_text()
    # Preserve both original test modules and imports.
    (src/'binding_elide.rs').write_text(old[:old.index("pub(crate) struct RowPlan")]+
        Path("oracle/adapter/rowplan.rs").read_text()+
        Path("oracle/adapter/elide.rs").read_text()+Path("oracle/adapter/rows.rs").read_text()+
        old[old.index("#[cfg(test)]"):old.index("/// True when")]+old[old.rindex("#[cfg(test)]"):])
    patch('binding-members.rs',{
        'visit_answer':Path('oracle/adapter/visit.rs').read_text(),
        'name_guard':'''let frames=scope.binding_frames();
    let depth=crate::web_k::web_bindings_name_guard(plan.code(code),&frames,visit.0).unwrap();
    usize::try_from(depth).ok()''',
        'visit_name':'''let frames=scope.binding_frames();
    let routes=plan.routes.iter().map(|r|r.name.0).collect::<Vec<_>>();
    let word=crate::web_k::web_bindings_visit_name(plan.code(code),&frames,&routes,visit.0).unwrap();
    if word==0 { return None }
    Some(((word>>32)-1,style_text(0,plan.str(exact_plan::StrId(word as u32)),"","")))''',
        'simple_guard':'''let owned=plan.slots.iter().map(|s|s.owner.is_some() as u8).collect::<Vec<_>>();
    crate::web_k::web_binding_members_read(plan.code(code),&owned).unwrap()'''})
    member=src/'binding-members.rs'
    s=member.read_text()
    a=s.index('    let frame = |body:')
    b=s.index('    for (id, region)',a)
    c=s.index('        let fallback =',b)
    d=s.index('\n    }\n    Ok((rows, observes))',c)
    member.write_text(s[:a]+s[b:c]+Path('oracle/adapter/membership.rs').read_text()+s[d:])
    s=member.read_text().replace("pub arms: BTreeMap<String, Vec<Code>>","pub arms: ArmLoans")
    a=s.index('                let branch = membership.arms.entry(')
    b=s.index('\n            }',a)
    member.write_text(s[:a]+'''                let loan=&mut membership.arms;
                loan.names.push_str(guard);
                for c in membership.codes.drain(start..) {loan.codes.extend([c.offset,c.len]);}
                loan.ends.extend([u32::try_from(loan.names.len()).unwrap(),loan.codes.len().try_into().unwrap()]);'''+s[b:]+Path('oracle/adapter/arms.rs').read_text()+Path('oracle/adapter/style_text.rs').read_text())
    s=caller.read_text().replace('    let mut all = membership.codes.clone();','    let mut arms=membership.take_arms();\n    let mut all = membership.codes.clone();')
    s=s.replace('membership.arms.values().flatten()', 'arms.iter().flat_map(|(_,codes)|codes)')
    s=s.replace('std::mem::take(&mut membership.arms)', 'std::mem::take(&mut arms)').replace('membership.arms.', 'arms.')
    a=s.index('    let local = |codes| {')
    b=s.index('    let mut arms=membership.take_arms();',a)
    s=s[:a]+s[b:]
    a=s.index('    let wide = membership.collection')
    b=s.index('    let mut flags = ",m";',a)
    s=s[:a]+"""    let policy=members::member_policy(plan,membership.collection as u32 | ((membership.deeper as u32)<<1),
        membership.codes.len(),arms.len(),&all);
    let wide=policy&1!=0;
    let partitioned=policy&2!=0;
"""+s[b:]
    caller.write_text(s)
    s=member.read_text()
    a=s.index('pub(super) fn tree(')
    b=s.index('    let mut rows = Vec::new();',a)
    signature=s[a:b]
    inner=signature.replace('pub(super) fn tree(', 'fn tree_inner(reached: &[u32],')
    tail=s[b:].replace('tree(plan,','tree_inner(reached,plan,').replace('crate::resource::slots(plan).iter()', 'reached.iter()')
    member.write_text(s[:b]+"""    let owned;
    let reached=if let Some(cold)=&plan.facts.cold_region {
        &cold.slots
    } else {
        owned=member_reached(plan);
        &owned
    };
    tree_inner(reached,plan,parent,arm,scope,membership)
}
"""+inner+tail+'\n'+Path('oracle/adapter/observe.rs').read_text())
    patch('binding-stops.rs',{
        'print':'''let slot=crate::expr::lower(plan,code,scope)?;
    let bits=stops.iter().map(|n|n.to_bits()).collect::<Vec<_>>();
    let mut css=String::new();
    let mut ends=Vec::new();
    loop {
        let request=crate::web_k::web_bindings_stop_request(bits.len().try_into().unwrap(),ends.len().try_into().unwrap()).unwrap();
        if request== -1 { break }
        css.push_str(&map(&Value::Number(stops[usize::try_from(request).unwrap()]))?);
        ends.push(css.len().try_into().unwrap());
    }
    let mut dst=vec![0;css.len()+256];
    loop {
        let n=crate::web_k::web_bindings_print(slot.as_bytes(),&bits,css.as_bytes(),&ends,&mut dst).unwrap();
        if n== -1 {dst.resize(crate::web_k::next_capacity(dst.len()).expect("binding output exceeds K slice length"),0);continue}
        dst.truncate(usize::try_from(n).unwrap());
        return Ok(String::from_utf8(dst).unwrap())
    }''',
        'direct_read':'''let word=crate::web_k::web_bindings_direct_read(plan.code(code)).unwrap();
    if word==0 { return None }
    Some((Opcode::from_wire(((word>>32)-1) as u8).unwrap(),word as u32))''',
        'prove':Path('oracle/adapter/prove.rs').read_text(),
    })
    stops=src/'binding-stops.rs'
    body=stops.read_text()
    body=body.replace('use serde::Deserialize;','')
    body=body[:body.index('#[derive(Deserialize, Ord')]+body[body.index('#[derive(Default)]\nstruct File'):]
    body=body[:body.index('    callees: OnceCell')]+'''    symbols: OnceCell<Option<String>>,
'''+body[body.index('\n}',body.index('    callees: OnceCell')):]
    body=body.replace('callees: OnceCell::new(),\n            definitions: Vec::new(),','symbols: OnceCell::new(),')
    body=body[:body.index('        let site = Location {')]+Path('oracle/adapter/symbols.rs').read_text()
    start=body.index('    fn message(self)')
    end=body.index('\n    }',start)
    body=body[:start]+'''    fn message(self) -> String {
        let mut text=vec![0;256];
        let n=crate::web_k::web_bindings_stop_message(1+self as u32,false,&mut text).unwrap();
        text.truncate(usize::try_from(n).unwrap());
        String::from_utf8(text).unwrap()'''+body[end:]
    start=body.index('pub(crate) struct Stops(')
    end=body.index('pub(crate) fn binds_numeric_state',start)
    body=body[:start]+Path('oracle/adapter/collect.rs').read_text()+Path('oracle/adapter/writers.rs').read_text()+body[end:]
    stops.write_text(body.replace('delivered: &BTreeSet<SlotsId>', 'delivered: bool'))
    (src/'expr.rs').write_text((rust/'web/src/expr.rs').read_text()+"""
impl Scope {
    pub(crate) fn binding_frames(&self)->Vec<u32>{
        self.visible_frames().iter().rev().map(|f|f.3.map_or(0,|id|id+1)).collect()
    }
}
""")
    link(tree,rust)

def link(tree,rust):
    src=tree/'web/src'
    lib=src/'lib.rs'
    provider=Path('../shared/adapter/plan_view.rs').resolve()
    lib.write_text((rust/'web/src/lib.rs').read_text()+f'\n#[path="{provider}"] mod bindings_plan_view;\n'+'\nextern crate web_bindings_adapter as web_k;\n')
    build=tree/'web/build.rs'
    build.write_text((rust/'web/build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}",env!("WEB_LIB_DIR"));
    println!("cargo:rerun-if-changed={}/libweb_bindings_adapter.rlib",env!("WEB_LIB_DIR"));'''))
