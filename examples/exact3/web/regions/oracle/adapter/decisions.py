"""Marshal scalar decisions after the sibling plan walk."""
def install(patch):
    patch("scalar_region.rs","            if h.event == EventKind::Navigate", "            written.extend(", """
            let navigation=h.event==EventKind::Navigate || crate::snapshot::navigation(
                plan,site,runner.view_node(view).unwrap().props.str(PropId::Href).is_some());
            let action=plan.action(h.action);
            let ops=if navigation {vec![]} else {active::walk(plan,vec![action.body])};
            match regions_k::web_regions_scalar_admit(0,super::router_id(plan),h.event as u32,
                h.args.len as u32,navigation,unique(site),false,false,false,false,false,&super::wire(&ops)).unwrap(){
                2=>continue,1=>(),_=>return Ok(None),
            }
""")
    patch("scalar_region.rs","            !active::access(plan, code, Opcode::LoadSlot)", "        }) {", """
            let writes=!active::access(plan,code,Opcode::LoadSlot).is_disjoint(&written);
            let url=!writes && crate::url_inputs::reads(plan,code,false).is_some();
            regions_k::web_regions_scalar_admit(3,super::router_id(plan),0,0,false,false,false,false,false,url,writes,&[]).unwrap()==0
""")
    patch("scalar_region.rs","            if reads.is_disjoint(&written)", "            reached.extend(reads);", """
            let live=!reads.is_disjoint(&written);
            let ops=if live {active::walk(plan,vec![b.expr])}else{vec![]};
            match regions_k::web_regions_scalar_admit(1,super::router_id(plan),0,0,false,unique(site),
                b.kind==BindingKind::Prop,b.id==PropId::Text as u16,false,false,live,&super::wire(&ops)).unwrap(){
                2=>continue,1=>(),_=>return Ok(None),
            }
""")
    patch("scalar_region.rs","            if crate::url_inputs::reads(plan, binding.expr", "            let Ok(value)", """
            let url=crate::url_inputs::reads(plan,binding.expr,false).is_some();
            let ops=if url {active::walk(plan,vec![binding.expr])}else{vec![]};
            match regions_k::web_regions_scalar_admit(2,super::router_id(plan),0,0,false,unique(site),
                binding.kind==BindingKind::Prop,false,binding.id==PropId::Href as u16,url,false,&super::wire(&ops)).unwrap(){
                2=>continue,1=>(),_=>return Ok(None),
            }
""")
