        let mut tasks=vec![];
        for node in view_projection(&expanded.root,false).0 {
            visits+=1;
            if let Node::Element{attrs:items,..}=node {
                for a in items {
                    let Some(&(_,ids,short))=candidates.get(&a.span) else {continue};
                    tasks.push((a,ids,short));
                }
            }
        }
        let exprs:Vec<_>=tasks.iter().filter_map(|(a,_,short)|(!short).then_some(&a.value)).collect();
        let mut loan=ComponentScope::new(types,&expanded.root,&types.components[0],&exprs);
        let mut inferred=loan.infer(&exprs,&types.shapes).into_iter();
        for (a,ids,short) in tasks {
            let failed=if short {crate::values::scheme_colour(a,ids).is_err()} else {
                crate::values::check_style_value(&cx,a,ids,&inferred.next().unwrap(),&[],&loan.native,&types.shapes).is_err()
            };
            attrs.extend([span_ids.span(a.span),u32::from(failed)]);
        }
