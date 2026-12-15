    let mut visits=String::new();
    let mut rows=vec![];
    let mut store=vec![];
    if dynamic {
        for row in plan.routes.iter() {
            rows.extend([row.parent.map_or(0,|id|id.0+1),row.notfound as u32 | (row.tab as u32)<<1]);
            let pattern=plan.str(row.pattern);
            let url=exact_location::url::canonical(pattern);
            for field in [plan.str(row.name),pattern,&url] {
                rows.extend([u32::try_from(store.len()).unwrap(),u32::try_from(field.len()).unwrap()]);
                store.extend_from_slice(field.as_bytes());
            }
        }
    } else if let Some(stack)=runner.and_then(|r|crate::routes::split::selected_stack(plan,r)).filter(|s|!s.is_empty()) {
        exact_data_seam::encoding::value_json(&exact_plan::Value::List(stack.clone()), &mut visits);
    }
    let suffix=super::write_k(|dst|regions_k::web_regions_attach_stack(&store,&rows,index.try_into().unwrap(),
        visits.as_bytes(),dynamic,literal,dst)).map_err(|_|"Missing cold route settlement")?;
    script.code.push_str(&suffix);
    Ok(())
