"""Log scope construction in the lenient view pass."""
def observe(src):
    path=src/"component.rs"
    s=path.read_text()
    lo=s.index("fn refine_params_from_view(")
    hi=s.index("fn refine_element_handlers(",lo)
    outer=s[lo:hi]
    outer=outer.replace("fn refine_params_from_view(","pub(crate) fn refine_params_from_view(")
    outer=outer.replace("for n in nodes {","for n in nodes {let mut walk=Vec::<usize>::new();")
    outer=outer.replace("refine_element_handlers(tag,","walk.push(7);refine_element_handlers(tag,")
    outer=outer.replace("refine_params_from_view(children,","walk.push(0);refine_params_from_view(children,")
    outer=outer.replace("refine_params_from_view(then,","walk.extend([0,8]);refine_params_from_view(then,")
    outer=outer.replace("refine_params_from_view(body,","walk.push(0);refine_params_from_view(body,")
    outer=outer.replace("                miscounted,\n            )?","                miscounted,&mut walk,\n            )?")
    outer=outer.replace('scope, c, names, ct, shapes, miscounted)?,','scope, c, names, ct, shapes, miscounted,&mut walk)?,')
    outer=outer.replace('        }\n    }\n    Ok(())','''        }
        let x=crate::harvest::input::view_input(n,scope,shapes,true);
        let bytes=walk.iter().flat_map(|&n|(n as u32).to_le_bytes()).collect::<Vec<_>>();
        crate::harvest::record("view",&x.p,&x.ty.to_string(),"","","",0,&bytes);
    }
    Ok(())''')
    s=s[:lo]+outer+s[hi:]
    lo=s.index("fn refine_each(")
    hi=s.index("fn share_captures(",lo)
    mid=s[lo:hi]
    assert mid.count(") -> Result<(), TypeError> {")==4
    mid=mid.replace(") -> Result<(), TypeError> {","walk:&mut Vec<usize>,) -> Result<(), TypeError> {")
    mid=mid.replace("inner.push_each(","walk.push(1);inner.push_each(")
    mid=mid.replace("inner.push_region(Some(","walk.push(2);inner.push_region(Some(")
    mid=mid.replace("none_scope.push_region(","walk.push(11);none_scope.push_region(")
    mid=mid.replace("for arm in arms {","for (i,arm) in arms.iter().enumerate(){walk.push(4+8*i);")
    mid=mid.replace("let ty = infer(value,","walk.push(5);let ty = infer(value,")
    path.write_text(s[:lo]+mid+s[hi:])
