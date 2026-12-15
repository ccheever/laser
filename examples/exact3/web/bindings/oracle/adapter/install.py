"""Replace only implemented private bodies in the disposable crate."""
from pathlib import Path

def install(tree,rust):
    src=tree/'web/src'
    def patch(file,rows):
        body=(rust/'web/src'/file).read_text()
        for name,impl in rows.items():
            pos=body.index('fn '+name+'(') if name!='data_resource_patch' else body.index("fn data_resource_patch<'a>(")
            start=body.index('{',pos)+1
            end=body.index('\n}',start)
            body=body[:start]+'\n    '+impl+'\n'+body[end:]
        (src/file).write_text(body)
    patch('bindings.rs',{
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
    patch('binding-constants.rs',{'pure':'crate::web_k::web_bindings_pure(f as u32).unwrap()'})
    patch('binding-styles.rs',{
        'numeric':'''if crate::web_k::web_bindings_style(b.id.into(),false,false).unwrap()&2==0 { return None }
    StyleId::from_bit(b.id.into())''',
        'live_choice':'''b.kind==exact_plan::BindingKind::Style && crate::web_k::web_bindings_style(b.id.into(),
        crate::active::depends(plan,b.expr),crate::active::reads_state(plan,b.expr)).unwrap()&4!=0''',
    })
    patch('binding_elide.rs',{'is_proven_o1_scalar_leaf':'''let slots=plan.slots.iter().map(|s|plan.type_(s.ty).kind as u8).collect::<Vec<_>>();
    crate::web_k::web_bindings_scalar_leaf(plan.code(code),&slots).unwrap()'''})
    patch('binding-members.rs',{'simple_guard':'''let owned=plan.slots.iter().map(|s|s.owner.is_some() as u8).collect::<Vec<_>>();
    crate::web_k::web_binding_members_read(plan.code(code),&owned).unwrap()'''})
    patch('binding-stops.rs',{
        'direct_read':'''let word=crate::web_k::web_bindings_direct_read(plan.code(code)).unwrap();
    if word==0 { return None }
    Some((Opcode::from_wire(((word>>32)-1) as u8).unwrap(),word as u32))''',
        'prove':'''let s=plan.slot(id);
    let flags=delivered.contains(&id) as u32 | ((s.owner.is_some() as u32)<<1)
        | ((s.persist as u32)<<2) | (([plan.router,plan.locale,plan.format].contains(&Some(id)) as u32)<<3);
    let init=match super::constants::evaluate(plan,s.init) {Some(Value::Number(n))=>n,_=>f64::NAN};
    let mut facts=vec![init.to_bits()];
    for &store in stores {
        match sources.arms(store) {
            Ok([a,b])=>facts.extend([0,a.to_bits(),b.to_bits()]),
            Err(e)=>facts.extend([1+e as u64,0,0]),
        }
    }
    let mut dst=[0;16];
    let n=crate::web_k::web_binding_stops_read(flags,&facts,&mut dst).unwrap();
    if n<0 { return Err([Refusal::Writer,Refusal::Arms,Refusal::Delivery,Refusal::Persisted,Refusal::Instance,Refusal::Initializer,Refusal::Limit][(-1-n) as usize]) }
    Ok(dst[..n as usize].iter().copied().map(f64::from_bits).collect())''',
    })
    lib=src/'lib.rs'
    lib.write_text((rust/'web/src/lib.rs').read_text()+'\nextern crate web_bindings_adapter as web_k;\n')
    build=tree/'web/build.rs'
    build.write_text((rust/'web/build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}",env!("WEB_LIB_DIR"));
    println!("cargo:rerun-if-changed={}/libweb_bindings_adapter.rlib",env!("WEB_LIB_DIR"));'''))
