from metric_overlay import expose, here

# The row builder and result type are shared by the stock recorder and shim.
methods=[
    ("block_bounds", "lb_base(1,0,0,self)", "[u(1),u(2)]"),
    ("column_content", "lb_base(2,width.raw() as u32,0,&Metrics::default())", "lb_unpack_metrics(o).unwrap()"),
    ("clamp", "lb_base(3,axis as u32,border.raw() as u32,self)", "u(1)"),
    ("natural", "lb_base(4,axis as u32,content.raw() as u32,self)", "u(1)"),
    ("used", "lb_base(5,axis as u32,content.raw() as u32,self)", "u(1)"),
    ("inline_contribution_for", "lb_style_call(6,self,content,style,space,calc)", "MinMaxSizes{min_content:u(1),max_content:u(2)}"),
    ("resolve_natural_width", "lb_style_call(7,self,intrinsic,style,space,calc)", "lb_status(o[0]).map(|_|(u(1),o[2]!=0))"),
    ("inline_contribution", "lb_base(8,content.min_content.raw() as u32,content.max_content.raw() as u32,self)", "MinMaxSizes{min_content:u(1),max_content:u(2)}"),
    ("inner", "lb_base(9,axis as u32,0,self)", "(o[1]!=0).then(||u(2))"),
    ("can_collapse_end", "lb_base(10,0,0,self)", "o[1]!=0"),
    ("empty", "lb_base(11,0,0,self)", "o[1]!=0"),
    ("sides", "lb_edge_call(12,&BoxStyle{margin:values,..Default::default()},basis,calc)", "lb_unpack_sides(o)"),
    ("block_margins", "lb_edge_call(13,style,basis,calc)", "lb_unpack_sides(o)"),
]


def values(work,record):
    p=work/"layout/block/src/geometry.rs"
    s=p.read_text()
    if record:
        expose(work)
        s+="\n"+(here/"adapter/sizing.rs").read_text()
    for tag,(name,arguments,answer) in enumerate(methods,1):
        first=s.index("{",s.index("fn "+name+"("))+1
        last=s.index("\n"+("    " if tag<=11 else "")+"}",first)
        if record:
            text="let v=(||{"+s[first:last]+"\n})(); lb_value_record("+arguments+",v)"
        else:
            text="let o=lb_value_query("+arguments+");"
            if "u(" in answer:
                text+="let u=|i:usize|U::from_raw(o[i] as i32);"
            text+=answer
        s=s[:first]+text+s[last:]
    s+="\n"+(here/"adapter/values.rs").read_text()
    s+=(here/("value_record.rs" if record else "adapter/answers.rs")).read_text()
    p.write_text(s)
