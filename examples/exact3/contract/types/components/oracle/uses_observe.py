"""Collect the requests at their original call sites in the reference."""
def observe(src):
    path=src/"uses.rs"
    s=path.read_text()
    def patch(a,b):
        nonlocal s
        assert s.count(a)==1,a
        s=s.replace(a,b)
    patch("use super::{checks,", "use crate::harvest::{usage as log,input};\nuse super::{checks,")
    patch("fn provisional_scope(","pub(crate) fn provisional_scope(")
    patch("fn walk_uses(","pub(crate) fn walk_uses(")
    patch("fn check_prop_names(","pub(crate) fn check_prop_names(")
    patch("fn component_index(","pub(crate) fn component_index(")
    patch("let first = c.props.len() + c.injects.len();",'''let first = c.props.len() + c.injects.len();
    let mut p=input::provisional(c,routes,&scope);let mut req=Vec::new();''')
    patch('Ty::Record("Router".into())','req.push((first+i)*4+2);Ty::Record("Router".into())')
    patch('infer(&c.states[i].expr','req.push((first+i)*4+1);infer(&c.states[i].expr')
    patch('for _ in 0..=c.derives.len() {','''req.extend(pending.iter().map(|&i|(first+i)*4));
    log::words("provisional",&p,&req);
    for round in 0..=c.derives.len() {
        p[0]=1;p[5]=round as u32;p[6..6+c.derives.len()].fill(0);req.clear();''')
    patch("if ty != ct.derives[i] {","p[6+i]=(ty!=ct.derives[i])as u32;if ty != ct.derives[i] {")
    patch("for (i, ty) in changes {","for (i, ty) in changes {req.push((first+i)*4+3);")
    patch("if pending.is_empty() {",'''if round<c.derives.len(){req.extend(pending.iter().map(|&i|(first+i)*4));}
        log::words("provisional",&p,&req);
        if pending.is_empty() {''')
    patch("let Some(&ci) = index.get(name.as_str()) else {","let Some(&ci) = index.get(name.as_str()) else {log::plan(file,None,name,args,false,0,&[]);")
    patch("if let ([given], [meant]) = (unknown.as_slice(), missing.as_slice()) {",'''let mut selected=vec![4*args.iter().position(|v|std::ptr::eq(v,a)).unwrap()];
            if let ([given], [meant]) = (unknown.as_slice(), missing.as_slice()) {
                selected.push(target.props.iter().position(|p|p.name==*meant).unwrap());''')
    patch("        }\n    }\n    explained","""            log::plan(file,None,name,args,false,ci+1,&selected)
        }else{log::plan(file,None,name,args,false,ci+1,&[])}
    }
    explained""")
    patch("let Some(&target) = index.get(name) else {",'''let mut ops=vec![];
    let Some(&target) = index.get(name) else {
        log::plan(file,Some(types),name,args,actions,0,&ops);''')
    patch('return err(\n                "type-missing-prop",','''ops.push(3);log::plan(file,Some(types),name,args,actions,target+1,&ops);
            return err(
                "type-missing-prop",''')
    patch("            check_action_binding(\n                &p.name,",'''            ops.push(i*4+2);
            check_action_binding(
                &p.name,''')
    patch("        }\n        let t = infer(&arg.value,","""        }else{ops.push(i*4+1)}
        ops.push(args.iter().position(|a|std::ptr::eq(a,arg)).unwrap());
        let t = infer(&arg.value,""")
    patch('return Err(checks::unknown_props(target_c, args, a.span));','''ops.push(4*args.iter().position(|v|std::ptr::eq(v,a)).unwrap());
            log::plan(file,Some(types),name,args,actions,target+1,&ops);
            return Err(checks::unknown_props(target_c, args, a.span));''')
    patch('    Ok(())\n}\n\n#[inline(never)]\n#[allow(clippy::too_many_arguments)]\nfn walk_uses_each', '''    log::plan(file,Some(types),name,args,actions,target+1,&ops);
    Ok(())
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn walk_uses_each''')
    # The captured record is emitted after the original acceptance test.
    patch('if !checks::accepts_expr(&target_t.props[i], &arg.value, &t, scope, &types.shapes) {','''let ok=checks::accepts_expr(&target_t.props[i], &arg.value, &t, scope, &types.shapes);
        let suffix=super::enums::rejection(&target_t.props[i],&arg.value);
        if !ok {''')
    patch('return err(\n                "type-prop",','let result=err(\n                "type-prop",')
    patch('                arg.span,\n            );\n        }\n    }\n    for a in args {','''                arg.span,
            );
            log::argument(&p.name,&target_t.props[i],&t,&suffix,result.as_ref().unwrap_err());return result;
        }else{crate::harvest::record("argument",&[1],&p.name,&target_t.props[i].to_string(),&t.to_string(),&suffix,0,&[])}
    }
    for a in args {''')
    patch("let call_site_fault = !sites.errors.is_empty();","""let call_site_fault = !sites.errors.is_empty();
    let mut select=Vec::new();""")
    patch("for e in found.errors {","""let mut concrete=vec![];
    for (i,e) in found.errors.iter().enumerate() {""")
    patch("            sites.push(e);\n        }\n    }\n    let call_site_fault","""            concrete.push(i);sites.push(e.clone());
        }
    }
    log::preferred(file,0,&found.errors,false,independent,&explained,0,&concrete);
    let call_site_fault""")
    patch("for e in errors.iter().filter(|e| e.id == id) {","for (i,e) in errors.iter().enumerate().filter(|(_,e)| e.id == id) {select.push(i);")
    patch("        return errors;","""        log::preferred(file,1,&errors,call_site_fault,independent,&explained,1,&[]);
        return errors;""")
    patch("for (i, e) in errors.into_iter().enumerate() {","for (i, e) in errors.iter().enumerate() {")
    patch("            sites.push(e);\n        }\n    }\n    sites.errors.retain(|e| {","""            select.push(i);sites.push(e.clone());
        }
    }
    log::preferred(file,1,&errors,call_site_fault,independent,&explained,0,&select);
    let prior=sites.errors.clone();
    let mut kept=vec![];
    let mut index=0;
    sites.errors.retain(|e| {let ok=""")
    patch("&& explained.contains(&e.span))\n    });","""&& explained.contains(&e.span));
        if ok{kept.push(index)}index+=1;ok
    });
    log::preferred(file,2,&prior,false,independent,&explained,0,&kept);""")
    patch("let checked = walk_use(n, scope, types, file, index, actions, sink);","""let mut walk=vec![];
        let checked = walk_use(n, scope, types, file, index, actions, sink,&mut walk);
        log::view(n,scope,&types.shapes,&walk,&checked);""")
    patch(") -> Result<(), TypeError> {\n    match n {","walk:&mut Vec<usize>,) -> Result<(), TypeError> {\n    match n {")
    patch("} => walk_use_node(","} => {walk.extend([0,6]);walk_use_node(")
    patch("actions, sink,\n        ),\n        Node::Element","actions, sink,\n        )},\n        Node::Element")
    patch("Node::Element { children, .. } => {","Node::Element { children, .. } => {walk.push(0);")
    patch("walk_uses(then,","walk.extend([0,8]);walk_uses(then,")
    patch("walk_uses_let(name,","walk.push(5);walk_uses_let(name,")
    patch("Node::Section { body, .. } => {","Node::Section { body, .. } => {walk.push(0);")
    for suffix,next_node in [("each","Match"),("match","MatchArms"),("match_arms","Let")]:
        patch("} => walk_uses_"+suffix+"(","} => walk_uses_"+suffix+"(")
        patch("            sink,\n        ),\n        Node::"+next_node+" ","            sink,walk,\n        ),\n        Node::"+next_node+" ") if suffix!="match" else patch("subject, some, none, scope, types, file, index, actions, sink,", "subject, some, none, scope, types, file, index, actions, sink,walk,")
        i=s.index("fn walk_uses_"+suffix+"(")
        j=s.index(") -> Result<(), TypeError> {",i)
        s=s[:j]+"walk:&mut Vec<usize>,"+s[j:]
    patch("inner.push_each(","walk.push(1);inner.push_each(")
    patch("inner.push_region(Some(","walk.extend([2,11]);inner.push_region(Some(")
    patch("for arm in arms {","for (i,arm) in arms.iter().enumerate() {walk.push(4+8*i);")
    path.write_text(s)
