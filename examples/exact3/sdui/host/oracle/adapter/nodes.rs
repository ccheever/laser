fn build(nodes:&[WireNode], graph:Option<&WidgetCellGraph>, components:&BTreeSet<String>,
         slots:&BTreeMap<u16,ScalarValue>,styles:&StylePresetTable,charts_only:bool)
         ->Result<Vec<ProjectedNode>,WireError> {
    count(nodes.len())?;
    let remote=graph.is_none();
    let mut names=vec![];
    let mut keys=vec![];
    for s in components {keys.extend([try_put(&mut names,s.as_bytes())?,0]);}
    let known=|s:&str|k::sh_find(&names,&keys,s.as_bytes(),b"").unwrap()!=0;
    let mut flags=vec![0;nodes.len()];
    let mut count=[0];
    let mut output=vec![];
    if remote {
        for n in nodes {
            for a in &n.attrs {
                if let NodeAttr::IslandRef{component_id,fallback_node:Some(i),..}=a {
                    k::sh_fallback(n.kind as _,*i as _,known(component_id),&mut flags).unwrap();
                }
            }
        }
    }
    for (idx,n) in nodes.iter().enumerate() {
        let index=crate::bridge::count(idx)?;
        let parent=k::sh_parent(remote,index,n.parent as _,&flags).unwrap();
        let mut cond=vec![];
        if parent {
            if let Some(g)=graph {
                for a in &n.attrs {
                    if let NodeAttr::Visibility(expr)=a {cond.push(g.eval(expr)?.as_bool() as u8);}
                }
            }
        }
        if !k::sh_show(parent,&cond,&mut flags[idx..idx+1]).unwrap(){continue}
        let mut data=vec![];
        let mut text=|s:&str|try_put(&mut data,s.as_bytes());
        let action=match &n.action {
            NodeAction::None=>[0,0,NIL],
            NodeAction::Local{assignments,emit}=>[1,u64::try_from(assignments.len()).unwrap(),emit.as_ref().map(|(s,_)|text(s)).transpose()?.unwrap_or(NIL)],
            NodeAction::ServerAction{action_name,..}=>[2,0,text(action_name)?]
        };
        let slot=u16::try_from(index).ok().and_then(|key|slots.get(&key))
            .map(|v|text(&v.to_display())).transpose()?.unwrap_or(NIL);
        let mut attrs=vec![];
        for a in &n.attrs {
            attrs.extend(match a {
                NodeAttr::TextSink{sink,expr}=>{
                    let cmd=k::sh_read(remote,charts_only,matches!(expr,FormulaExpr::Lit(_))).unwrap();
                    let s=match cmd {
                        0=>continue,
                        1=>graph.unwrap().eval(expr)?.to_display(),
                        2=>{let FormulaExpr::Lit(v)=expr else {unreachable!()};v.to_display()}
                        _=>unreachable!()
                    };
                    [1,*sink as u64,text(&s)?,0,0]
                }
                NodeAttr::NumericProp{prop,value}=>[2,*prop as _,value.to_bits(),0,0],
                NodeAttr::BindingCell(i)=>{
                    let v=graph.and_then(|g|g.cell_value(*i));
                    let (tag,bits)=match v {
                        Some(ScalarValue::Number(x))=>(1,x.to_bits()),
                        Some(ScalarValue::Bool(x))=>(2,*x as _),
                        _=>(0,0)
                    };
                    [3,*i as _,v.map(|x|text(&x.to_display())).transpose()?.unwrap_or(NIL),tag,bits]
                }
                NodeAttr::FormatHint(f)=>[4,*f as _,0,0,0],
                NodeAttr::ChartSpec{mark,series_idx}=>[5,*mark as _,*series_idx as _,0,0],
                NodeAttr::IslandRef{component_id,slot_name,..}=>[6,known(component_id) as _,text(component_id)?,text(slot_name)?,0],
                _=>continue
            });
        }
        let mut row=[0;29];
        k::sh_node(remote,index,n.parent as _,n.kind as _,styles.get_word(n.style_rule),slot,&attrs,&action,&mut count,&mut row).unwrap();
        if row[21]!=NIL {row[23]=hash_series_points(graph.unwrap().series_points(row[21] as _));}
        output.push(unpack(&data,&row));
    }
    Ok(output)
}
pub fn build_widget_nodes(nodes:&[WireNode],graph:&WidgetCellGraph,styles:&StylePresetTable)->Result<Vec<ProjectedNode>,WireError>{
    build(nodes,Some(graph),&BTreeSet::new(),&BTreeMap::new(),styles,false)
}
pub fn build_remote_nodes(nodes:&[WireNode],components:&BTreeSet<String>,slots:&BTreeMap<u16,ScalarValue>,styles:&StylePresetTable)->Vec<ProjectedNode>{
    build(nodes,None,components,slots,styles,false).unwrap()
}
