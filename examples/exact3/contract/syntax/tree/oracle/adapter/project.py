shutil.copyfile(adapter/"project.rs",src/"tree_projection.rs")
lib.write_text(lib.read_text()+"\nmod tree_ast;\n")
shutil.copyfile(adapter/"ast.rs",src/"tree_ast.rs")
path=src/"ast.rs"
# Generate the borrow projections from Rust variant shapes. Index selection,
# occurrence handling and token conversion stay in K.
def projection(ty,mutable=False):
    text=path.read_text().split("pub enum "+ty+" {",1)[1].split("\n}",1)[0]
    text=re.sub(r" *//.*","",text)
    arms=[]
    for i,(name,fields) in enumerate(re.findall(r"^    (\w+)\s*(\(.*?\)|\{[^}]+\}),",text,re.M)):
        if fields.startswith("("):
            params=["s" if word.strip()=="Span" else "_" for word in fields[1:-1].split(",")]
            pattern="("+",".join(params)+")"
        else:
            params=re.findall(r"(\w+): ",fields)
            pattern="{span:s,..}"
        index=params.index("s" if fields.startswith("(") else "span")
        if mutable:
            arms.append(f"Self::{name}{pattern}=>({i},{index},s)")
        else:
            arms.append(f"Self::{name}{pattern}=>{{fields[{index}]=Some(s); {i}}}")
    if not mutable:
        return (f"impl {ty} {{ fn tree_site_(&self)->(u32,[Option<&Span>;32]){{"
                "let mut fields=[None;32]; let tag=match self {"+",\n".join(arms)+"}; (tag,fields)} }\n")
    m="mut " if mutable else ""
    return f"impl {ty} {{ fn tree_site_{m.strip()}(&{m}self)->(u32,u32,&{m}Span){{match self {{"+",\n".join(arms)+"}}}\n"
with path.open("a") as f:
    for name in ("TypeExpr","Stmt","Node","Expr"): f.write(projection(name))
    f.write(projection("Expr",True))
for i,ty in enumerate(["type_expr","stmt","node"]):
    body("ast","span(",f"""let (tag,fields)=self.tree_site_();
    *fields[tree_ffi::cs_{ty}_span(tag).unwrap() as usize].unwrap()""",occurrence=i)
body("ast","site(","""let (tag,fields)=self.tree_site_();
    fields[tree_ffi::cs_expr_site(tag).unwrap() as usize].unwrap()""")
body("ast","span(","""let (tag,fields)=self.tree_site_();
    let slot=tree_ffi::cs_expr_site(tag).unwrap();
    let mut data=crate::tree_ast::fields(*fields[slot as usize].unwrap());
    assert_eq!(tree_ffi::cs_expr_span(tag,&mut data).unwrap(),slot);
    crate::tree_ast::span(data)""",occurrence=3)
body("ast","expression_id","""let (tag,fields)=self.tree_site_();
    let s=fields[tree_ffi::cs_expr_site(tag).unwrap() as usize].unwrap();
    NonZeroU32::new(tree_ffi::cs_expr_expression_id(tag,s.expression.map_or(0,NonZeroU32::get)).unwrap())""")
body("ast","mark_expression","""let (tag,_,s)=self.tree_site_mut();
    let mut data=crate::tree_ast::fields(*s);
    if !tree_ffi::cs_expr_mark_expression(tag,id.get(),&mut data).unwrap() { unreachable!("the parser emits authored expressions"); }
    *s=crate::tree_ast::span(data);""")
body("ast","rename_resource","""let mut s=self.clone();
    if tree_ffi::cs_stmt_rename_resource(self.tree_site_().0).unwrap(){
        let (Self::Refresh{target,..}|Self::Retry{target,..}|Self::More{target,..})=&mut s else {unreachable!()};
        *target=rename(target);
    }
    s""")
body("ast","expression(","""let site=expr.site();
    let entries:Vec<_>=self.expressions.0.iter().collect();
    let sources:Vec<_>=entries.iter().map(|(id,_)|**id).collect();
    let sizes:Vec<_>=entries.iter().map(|(_,v)|u32::try_from(v.len()).unwrap()).collect();
    let i=tree_ffi::cs_name_spans_expression(&sources,&sizes,site.source_id,expr.expression_id().map_or(0,NonZeroU32::get)).unwrap();
    entries.get((i>>32) as usize)?.1.get((i & u64::from(u32::MAX)) as usize).copied()""")
body("ast","name(","""let keys=self.names.keys().flat_map(|s|[s.line,s.col,s.end_col,s.source_id]).collect::<Vec<_>>();
    let i=tree_ffi::cs_name_spans_name(&keys,&crate::tree_ast::fields(span)).unwrap();
    if i==u32::MAX {span} else {*self.names.values().nth(i as usize).unwrap()}""")
body("ast","extend(","""use crate::tree_meta::{map,list};
    let mut left=self.expressions.0.keys().copied().collect::<Vec<_>>();
    let mut scratch=vec![0;left.len()];
    assert!(tree_ffi::cs_tree_order_sources(&mut left,&mut scratch).unwrap());
    let right=other.expressions.0.keys().copied().collect::<Vec<_>>();
    let conflict=tree_ffi::cs_name_spans_extend(&left,&right).unwrap();
    if let Ok(id)=u32::try_from(conflict){return Err(id);}
    map(u32::MAX,&mut self.extents,other.extents);
    map(u32::MAX,&mut self.names,other.names);
    map(u32::MAX,&mut self.sources,other.sources);
    map(u32::MAX,&mut self.margin_values,other.margin_values);
    let mut entries=std::mem::take(&mut self.expressions.0).into_iter().collect();
    list(u32::MAX,&mut entries,other.expressions.0.into_iter().collect());
    self.expressions.0=entries.into_iter().collect();
    if let Some(c)=other.collections{
        let target=self.collections.get_or_insert_with(Box::default);
        list(u32::MAX,&mut target.declarations,c.declarations);
        map(u32::MAX,&mut target.writes,c.writes);
        list(u32::MAX,&mut target.reads,c.reads);
    }
    if let Some(v)=other.vnext {self.vnext_mut().extend(*v);}
    Ok(())""")
body("ast","remap_source_id","""use crate::spans::VisitSpans;
    self.visit_spans(&mut |s|{
        let mut d=crate::tree_ast::fields(*s);
        assert!(tree_ffi::cs_file_remap_source_id(source_id,&mut d).unwrap());
        *s=crate::tree_ast::span(d);
    });""")
body("ast","attribute(","""[self.attribute][tree_ffi::cs_authored_attribute_attribute(0).unwrap() as usize]""")
body("ast","condition_range","""let v=&self.attribute.value;
    let id=tree_ffi::cs_authored_attribute_condition_range(v.tree_site_().0,0).unwrap();
    if id==u32::MAX {return None;}
    let Expr::Ternary(condition,..)=v else {unreachable!()};
    self.ranges.expression(condition)""")
body("ast","authored_attributes","""let mut tags=vec![];
    let mut counts=vec![];
    let mut rows=vec![];
    for node in self.components.iter().flat_map(|c|Node::walk(&c.view)){
        tags.push(node.tree_site_().0);
        let attrs=match node{
            Node::Element{attrs,..}|Node::WithStyle{attrs,..}|Node::Section{attrs,..}|Node::Use{args:attrs,..}=>attrs.as_slice(),
            _=>&[],
        };
        counts.push(u32::try_from(attrs.len()).unwrap());
        rows.push(attrs);
    }
    let mut out=vec![0;counts.iter().try_fold(0u32, |n, &x| n.checked_add(x)).unwrap() as usize*2];
    let n=tree_ffi::cs_file_authored_attributes(&tags,&counts,&mut out).unwrap();
    (0..n as usize).map(move |i|AuthoredAttribute{attribute:&rows[out[2*i] as usize][out[2*i+1] as usize],ranges:&self.names})""")
body("ast","unknown_component_message","crate::tree_ast::message(name,self.components.iter().map(|c|&c.name),None)")
body("ast","missing_props_message","crate::tree_ast::message(&self.name,self.props.iter().map(|p|&p.name).chain(args.iter().map(|a|&a.name)),Some(self.props.len()))")
body("ast","persists","""let (bytes,ends)=crate::tree_ast::names(self.persist.iter().map(|p|p.name.as_str()));
    tree_ffi::cs_component_persists(name.as_bytes(),&bytes,&ends).unwrap()""")
body("ast","local(","""let slot=tree_ffi::cs_use_name_local(0,self.alias.as_ref().map_or(u32::MAX,|_|1)).unwrap();
    [Some(self.name.as_str()),self.alias.as_deref()][slot as usize].unwrap()""")
body("ast","fmt(","""let mut dst=[0;6];
    let n=tree_ffi::cs_id_carrier_fmt(*self as u32,&mut dst).unwrap();
    f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())""")
body("ast","contains_enum","""let mut v=crate::tree_view::View::default();
    let id=crate::tree_ast::type_id(&mut v,self);
    let n=tree_ffi::cs_type_expr_contains_enum(id,&v.rows,&v.cells,&v.ranges,&v.edges,&mut vec![0;id as usize+1]).unwrap();
    assert_ne!(n,u32::MAX);
    n!=0""")
body("ast","effects(","crate::tree_ast::effects(self)")
