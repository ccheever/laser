from .install import replace,body,read

def gallery(text):
    text=body(text,'has_image_nodes','''
        let Some(session)=self.session.as_ref() else {return false;};
        let reader=session.reader();
        let Ok(rows)=crate::publication::projection_order(&reader,&self.view.sites.roots,false) else {return false;};
        let kinds=rows.iter().filter_map(|(r,_,_)|self.view.sites.site(session.core(),r.id).map(|(_,s)|s.node_type as u32)).collect::<Vec<_>>();
        ce_bindings::ce_has_image_nodes(&kinds,NodeType::Image as u32).unwrap()''')
    for name,expr in [('project_tables','ce_project_tables(self.session.is_some(),0)'),
                      ('project_companion_snapshot','ce_project_companion_snapshot(self.session.is_some())'),
                      ('image_and_vector_rows','ce_project_tables(self.session.is_some(),1)')]:
        a=text.index('{',text.index('fn '+name+'('))
        b=text.index('        };',a)+10
        value='(Vec::new(),Vec::new())' if name=='image_and_vector_rows' else 'None'
        text=text[:a+1]+f'''
        let selection=ce_bindings::{expr}.unwrap();
        if selection==0 {{return Ok({value});}}
        let session=self.session.as_ref().unwrap();'''+text[b:]
    text=replace(text,'        let mut stack: Vec<_>', '            if let Some((kind, site))', '''
        for (stored,_,_) in crate::publication::projection_order(reader,&self.view.sites.roots,false)? {
            let slot=stored.id;
''')
    text=replace(text,'            let order = reader.child_order(slot);','        }\n        Ok((images, vectors))','')
    text=text.replace('                    if site.node_type == NodeType::Image as u8 {','''
                    let media=ce_bindings::ce_image_and_vector_rows(site.node_type==NodeType::Image as u8,
                        kind==exact_scene::Kind::Svg,kind==exact_scene::Kind::SvgPart,true,true).unwrap();
                    if media==1 {''').replace('} else if matches!(kind, exact_scene::Kind::Svg | exact_scene::Kind::SvgPart) {','} else if media==2 {')
    text=text.replace('                            let mut tint_role = None;','')
    text=replace(text,'                            let tint = tint.and_then','                            let lazy =',read('tint'))
    return text.replace('(numbers.held(slot), reader.get(slot))','(numbers.held(slot), Some(stored))')
