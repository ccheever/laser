from geo import wrap

def wire(body,replace,base):
    i=body.index("    let calc = tree.calc_table();",body.index("fn solve_simple_flex("))
    j=body.index("    let obs_mark",i)
    signature="""fn inline_metrics(tree:&dyn LayoutTree, info:&NodeInfo<'_>, s:&BoxStyle, space:&ConstraintSpace,
    kids:&[NodeKey],a:usize,mut sole_flex:Option<NodeKey>,abs_count:usize)->Option<ContainerMetrics>{
    let b=1-a;
"""
    data="i_input(tree,info,s,space,kids,sole_flex,abs_count)"
    if replace:
        sub=signature+"let d="+data+";"+(base/"adapter/metrics.rs").read_text()+"\n}"
    else:
        sub=signature+body[i:j]+"    Some(metrics)\n}"
        sub=wrap(sub,"inline_metrics",0,"let d="+data+";","""
if let Some(m)=answer.as_ref(){save_i(7,&d,&i_metric_words(m));}else{save_i(7,&d,&[0]);}""")
    call="    let metrics=inline_metrics(tree,&info,s,space,kids,a,sole_flex,abs_count)?;\n"
    return body[:i]+call+body[j:]+"\n"+sub+"\n"+(base/"adapter/input.rs").read_text()
