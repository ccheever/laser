def assembly(replace,src):
    replace(700,700,'''
        let mut choice_keys=Vec::new();
        let mut choice_rows=Vec::new();''')
    replace(786,793,'''
                for b in &bindings[first_binding..] {
                    if b.kind==BindingKind::Style{
                        choice_keys.push(u32::from(b.id)+(u32::from(choice.is_some())<<16));
                        choice_rows.push((b.id,choice.clone()));
                    }
                }''')
    replace(796,821,'''
                        let of=|span:&Span,written:Option<crate::Written>|{
                            let source=cl_elements_fold_origin(written.is_some(),class_label.is_some(),
                                class_spans.contains(span),class_label.as_ref().is_some_and(|s|s.contains('/'))).unwrap();
                            let w=written.filter(|_|source&4!=0);
                            Box::new(if source&1!=0{Origin::Class(class_label.clone().unwrap(),w)}else{Origin::Own(w)})
                        };
                        let base=fold.base.as_ref().map(|(span,name)|of(span,Some(crate::Written{span:*span,name:name.clone()})));
                        let parts=fold.parts.iter().map(|(state,span)|Origin::State{of:of(span,None),state,span:*span}).collect();''')
    replace(1286,1291,'''
                let source=cl_elements_fold_origin(false,class_label.is_some(),class_spans.contains(&a.span),false).unwrap();
                let of=if source==1{Origin::Class(class_label.clone().unwrap(),None)}else{Origin::Own(None)};''')
    replace(1301,1304,'''
            let action=cl_elements_look_action(word(bindings.len()),self.sites.is_some()).unwrap();
            if action==0{continue}
            if action==2{''')
    replace(1406,1406,'''
                {let p=cl_elements_parent(parent.map_or(ABSENT,|p|p.0),self.site_parent.unwrap_or(ABSENT)).unwrap();(p!=ABSENT).then_some(p)},''')
    replace(1433,1433,'''
            let mut selected=vec![0;choice_keys.len()];
            let n=cl_elements_choices(&choice_keys,&mut selected).unwrap();
            for &index in &selected[..n as usize]{
                let (row,choice)=&mut choice_rows[index as usize];
                let row=*row;
                let choice=choice.take().unwrap();''')
    replace(128,133,'''
        let coordinates=|s:&Span|[s.source_id,s.line,s.col,s.end_col];
        let input=expanded.iter().flatten().flat_map(|a|coordinates(&a.span)).collect::<Vec<_>>();
        let written=expanded.iter().flatten().map(|a|u8::from(a.written)).collect::<Vec<_>>();
        let mut coords=vec![0;input.len()];
        let mut index=vec![0;written.len()*2];
        let size=cl_elements_class_spans(&input,&written,&mut coords,&mut index).unwrap();
        assert_ne!(size,ABSENT);
        coords.truncate(size as usize);
        let class_contains=|s:&Span|cl_elements_member(&coords,&index,&coordinates(s)).unwrap();
        let mut shared_omissions=Vec::new();''')
    replace(139,139,'')
    replace(148,152,'')
    for i,line in enumerate(src):
        src[i]=line.replace('class_spans.contains(', 'class_contains(')
    replace(1414,1420,'''
            let mut list=[0;3];
            let n=cl_elements_omissions(word(omitted_readers.len()),word(shared_omissions.len()),word(look_omissions.len()),&mut list).unwrap();
            let mut groups=[&mut omitted_readers,&mut shared_omissions,&mut look_omissions];
            for &i in &list[..n as usize]{
                site.omitted.append(groups[i as usize]);
            }''')
