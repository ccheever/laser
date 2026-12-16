def assembly(replace,src):
    replace(700,700,'''
        let mut offers=Vec::new();
        let mut payloads=Vec::new();''')
    replace(783,793,'''
                let mut save=|c|{let id=word(payloads.len());payloads.push(c);id};
                offers.push(ClElementsOffer{
                    first:word(first_binding),limit:word(bindings.len()),
                    folded:fold.and_then(|f|f.selection.as_ref()).map_or(ABSENT,&mut save),
                    class_choice:class_choices.get(&a.name).map_or(ABSENT,save),
                });''')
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
    replace(1396,1396,'                    attrs.get(text_rows.class_attr as usize),')
    replace(1403,1413,'''
            let addr=|s:&Span|ClElementsAddress{source:s.source_id,line:s.line,column:s.col,end:s.end_col};
            let parts=self.part_names.iter().map(|(s,_)|addr(s)).collect::<Vec<_>>();
            let libraries=self.library_nodes.iter().map(|(s,_)|addr(s)).collect::<Vec<_>>();
            let extent=sites.extents.get(span);
            let draft=ClNodeSite{span:0,end:extent.map_or(ABSENT,|_|1),instance:*instance,
                parent:parent.map_or(ABSENT,|p|p.0),component_def:self.components.active_def.map_or(ABSENT,|d|d.0),
                button:button.as_ref().map_or(ABSENT,|_|0),..Default::default()};
            let result=cl_elements_attach(&draft,addr(span),&parts,&libraries,id.0,
                self.components.active_instance.unwrap_or(0),self.site_parent.unwrap_or(ABSENT),
                0,locals.into(),&mut pending).unwrap();
            // The carry follows the caller's overflow-checks setting.
            assert_ne!(result.overflow,ABSENT);
            let _=u32::MAX+result.overflow;
            let info=result.site;
            let mut site=sites::NodeSite{
                span:*span,end:if info.end==0{*span}else{*extent.unwrap()},
                instance:info.instance,parent:(info.parent!=ABSENT).then_some(info.parent),
                component_def:(info.component_def!=ABSENT).then_some(exact_plan::ComponentDefsId(info.component_def)),
                part:self.part_names.get(info.part as usize).map(|p|p.1.clone()),
                library:self.library_nodes.get(info.library as usize).map(|p|p.1.clone()),
                button:button.take(),slot_hosts:self.site_slot_hosts.clone(),omitted:Vec::new(),
                rows:sites::style_rows(&bindings,origins),looks:std::mem::take(&mut look_sites)
            };''')
    replace(1421,1431,'')
    replace(1433,1441,'''
            for draft in &pending{
                sites.pending.push(crate::selection::Pending{
                    key:draft.key,choice:payloads[draft.choice as usize].clone(),
                    scope:scope.clone(),locals:draft.locals as u16,
                    def:(draft.def!=ABSENT).then_some(exact_plan::ComponentDefsId(draft.def))
                });
            }''')
    replace(128,133,'''
        let coordinates=|s:&Span|[s.source_id,s.line,s.col,s.end_col];
        // A span occupies four words. Keep each loan within one ABI slice.
        let indices=expanded.as_deref().unwrap_or(&[]).chunks(u32::MAX as usize/4).map(|page|{
            let input=page.iter().flat_map(|a|coordinates(&a.span)).collect::<Vec<_>>();
            let written=page.iter().map(|a|u8::from(a.written)).collect::<Vec<_>>();
            let mut coords=vec![0;input.len()];
            let mut index=vec![0;written.len()*2];
            let size=cl_elements_class_spans(&input,&written,&mut coords,&mut index).unwrap();
            assert_ne!(size,ABSENT);
            coords.truncate(size as usize);
            (coords,index)
        }).collect::<Vec<_>>();
        let class_contains=|s:&Span|indices.iter().any(|(coords,index)|
            cl_elements_member(coords,index,&coordinates(s)).unwrap());
        let mut shared_omissions=Vec::new();''')
    replace(139,139,'')
    replace(148,152,'')
    for i,line in enumerate(src):
        src[i]=line.replace('class_spans.contains(', 'class_contains(')
    replace(1414,1420,'''
            let mut list=[0;3];
            let n=cl_elements_omissions(word(omitted_readers.len()),word(shared_omissions.len()),word(look_omissions.len()),&mut list).unwrap();
            let groups=[&mut omitted_readers,&mut shared_omissions,&mut look_omissions];
            for &i in &list[..n as usize]{
                site.omitted.append(groups[i as usize]);
            }''')
