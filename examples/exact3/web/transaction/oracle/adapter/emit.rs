        let init=if defer_nav{crate::tx_opt::cold_nav_init(plan,&doc.route_name,&doc.url)?}else{String::new()};
        let mut store=Vec::new();
        let mut pairs=Vec::new();
        for (name,path) in sibling_paths{
            for s in [name,path]{
                pairs.extend([store.len() as u32,s.len() as u32]);
                store.extend_from_slice(s.as_bytes());
            }
        }
        let mut patched=crate::tx_patch::write_tx(html.len(),|dst|{
            let mut tmp=vec![0;dst.len()];
            transaction_k::web_region_tx_emit(html.as_bytes(),doc.route_name.as_bytes(),
                context_literal.as_bytes(),&store,&pairs,nav_path.as_deref().unwrap_or("").as_bytes(),
                url_map_json.as_bytes(),init.as_bytes(),doc.has_inline_tabs,any_dynamic_validators,
                any_hoisted_mutations,defer_nav,dst,&mut tmp)
        }).map_err(|err|match err{
            -4=>format!("Duplicate tx boot marker in {}",doc.file),
            _=>format!("Invalid transaction bytes {err}")
        })?;
