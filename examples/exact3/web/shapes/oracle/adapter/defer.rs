                    let slots=crate::active::access(plan,text.expr,Opcode::LoadSlot);
                    let in_each=frames(plan,node.arm).any(|id|plan.region(id).kind==RegionKind::Each);
                    let mut facts=vec![replies.live as u32,crate::static_pages::has_static_pages(plan) as u32,in_each as u32];
                    for &slot in &slots{
                        facts.extend([crate::active::writable(plan).contains(&slot) as u32,crate::bindings::fixed_slot(plan,slot) as u32]);
                    }
                    let action=crate::shapes_bridge::emit(47,&facts,&[&reason]);
                    if action=="L"{replies.select_reader(site,text.expr);continue;}
                    let diag=if action.ends_with('M'){mutable_markdown_refusal(site,map,app)}else{refusal(site,&reason,map,app)};
                    if action.starts_with('E'){return Err(diag);}
                    deferred_refusals.insert(site,*diag);
