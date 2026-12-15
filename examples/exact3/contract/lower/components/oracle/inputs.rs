// The syntax, type, theme and style-value providers belong to other
// groups. A flag supplied by their visitor is local to this generation.
fn admission_inputs(
    file:&contract_syntax::File, types:&contract_types::Types, expanded:&contract_syntax::Expanded,
    frames:bool, enabled:impl Fn(u32,u32,u32,u32)->bool
)->(Vec<u32>,Vec<u32>,Vec<u32>,u32) {
    let mut counts=BTreeMap::new();
    for inst in expanded.instances.iter().skip(1) {
        *counts.entry(inst.component.as_str()).or_insert(0u32)+=1;
    }
    let reachable=if frames {crate::components_frames::reachable_component_use_counts(file)} else {BTreeMap::new()};
    let classes=!file.styles.iter().any(|s|s.attrs.iter().any(placed));
    let folding=std::cell::OnceCell::new();
    let families=std::cell::OnceCell::new();
    let folded=||folding.get_or_init(||crate::theme::lint_folding(file)).as_ref();
    let mut rows=vec![];
    let mut candidates=StyleRows::new();
    let mut spans=vec![];
    let mut span_ids=BTreeMap::new();
    for (ci,c) in file.components.iter().enumerate().skip(1) {
        let count=counts.get(c.name.as_str()).copied().unwrap_or(0);
        let static_count=reachable.get(c.name.as_str()).copied().unwrap_or(0) as u32;
        let mut flags=u32::from(frames)+2*u32::from(expanded.unexpanded.contains(&c.name));
        let Some(ct)=types.components.get(ci) else {rows.extend([count,static_count,flags,0,0]);continue};
        let own=c.states.is_empty() && c.actions.is_empty() && c.resources.is_empty()
            && c.mutations.is_empty() && c.tasks.is_empty() && c.sequences.is_empty() && c.tools.is_empty()
            && c.provides.is_empty() && c.injects.is_empty() && c.params.list.is_empty() && c.anatomy.is_empty();
        if own && ct.props.iter().all(|t| !matches!(t,contract_types::Ty::Action(_)) && t.is_complete())
            && ct.derives.iter().all(contract_types::Ty::is_complete) && display_only(c,classes) {flags|=4;}
        let mut feature=false;
        if frames && crate::components_frames::framed_candidate(c,ct,classes,&mut feature) {
            flags|=8+16*u32::from(feature);
        }
        let depth=derive_depth(c) as u32;
        let mut input=0;
        if enabled(count,static_count,flags,depth) {
            let asked=std::cell::Cell::new(false);
            let get=||{
                asked.set(true);
                families.get_or_init(|| folded().into_iter().flat_map(|x|&x.tokens)
                    .filter(|t| t.kind==exact_forma::Kind::Family)
                    .map(|t|(t.name.clone(),t.values.iter().map(|v|v.css()).collect())).collect())
            };
            let mut found=StyleRows::new();
            let reject=literal_inputs(c,ct,file,&get,&mut found);
            input=u32::from(asked.get())+2*u32::from(reject);
            if !reject {
                for &span in found.keys() {
                    let next=span_ids.len() as u32;
                    spans.extend([ci as u32-1,*span_ids.entry(span).or_insert(next)]);
                }
                candidates.append(&mut found);
            }
        }
        rows.extend([count,static_count,flags,depth,input]);
    }
    let mut visits=0;
    let mut attrs=vec![];
    if !candidates.is_empty(){
        let _profiles=exact_kernel_style::style::profiled::declarations(file.color_profiles.iter().filter_map(|p|{
            let descriptor=|name:&str|p.attrs.iter().find_map(|a|match (&a.value,a.name==name){
                (Expr::Str(value,_),true) if !value.is_empty()=>Some(value.as_str()),_=>None});
            Some((p.name.as_str(),descriptor("src")?,descriptor("rendering-intent").unwrap_or("relative-colorimetric")))
        }));
        let mut cx=crate::cx::LowerCx::default();
        crate::theme::bind_axes(&mut cx,file);
        let (_theme,_)=crate::theme::lint_scope_folded(&mut cx,file,folded());
        let scope=types.component_scope(&expanded.root,&types.components[0]);
        for node in Node::walk(&expanded.root.view){
            visits+=1;
            if let Node::Element{attrs:items,..}=node {
                for a in items{
                    let Some(&(_,ids,short))=candidates.get(&a.span) else {continue};
                    let failed=if short {crate::values::scheme_colour(a,ids).is_err()} else {
                        let ty=contract_types::infer(&a.value,&scope,&types.shapes).unwrap_or(contract_types::Ty::Unknown);
                        crate::values::check_style_value(&cx,a,ids,&ty,&[],&scope,&types.shapes).is_err()
                    };
                    attrs.extend([span_ids[&a.span],u32::from(failed)]);
                }
            }
        }
    }
    (rows,spans,attrs,visits)
}
