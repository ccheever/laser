def instrument(src):
    p=src/"closed.rs"
    s=p.read_text()
    for key in ("closed_attr_ok", "is_closed_candidate"):
        s=s.replace("fn "+key+"(","pub(crate) fn "+key+"(")
    trigger="if is_closed_candidate(file, c, ct) {"
    assert s.count(trigger)==1
    s=s.replace(trigger,"crate::harvest::eligibility::request(ci);"+trigger)
    p.write_text(s)
    p=src/"component.rs"
    p.write_text(p.read_text().replace("mod derives;","pub(crate) mod derives;"))
    p=src/"component/derives.rs"
    s=p.read_text().replace("pub(super)","pub(crate)").replace("fn untyped_literal_in(","pub(crate) fn untyped_literal_in(")
    for field in ("reads","order","cyclic"):
        s=s.replace("\n    "+field+":","\n    pub(crate) "+field+":")
    def patch(a,b):
        nonlocal s
        assert s.count(a)==1,a
        s=s.replace(a,b)
    patch("let mut changed = false;",'''crate::harvest::derivation::round(c,_round,true);
            let mut changed = false;''')
    patch("if let Ok(t) = infer(&c.derives[i].expr, &scope, &types.shapes) {",'''let result=infer(&c.derives[i].expr,&scope,&types.shapes);
                let input=[1,c.props.len()as u32,c.injects.len()as u32,c.states.len()as u32,i as u32,result.is_ok()as u32,(result.as_ref().ok()==Some(&ct.derives[i])) as u32];
                let mut patch=0;
                if let Ok(t)=result {''')
    patch("scope.retype(first_derive + i, t.clone());","patch=(first_derive+i+1)as u32;scope.retype(first_derive + i, t.clone());")
    patch("            }\n            if !changed {",'''                crate::harvest::record("settle",&input,"","","","",patch,&[]);
            }
            if !changed {
                crate::harvest::derivation::round(c,_round+1,false);''')
    patch("let mut refused:",'''let tape=crate::harvest::input::strict(c,&scope,first_free,&self.order,&self.reads,&self.cyclic,&results);
        let mut ops=vec![0u32;c.derives.len()];
        let mut refused:''')
    patch("results[i] = Err(TypeError {",'''ops[i]=5;
            crate::harvest::derivation::error(d,&message,untyped_literal_in(&d.expr,&scope,&types.shapes));
            results[i] = Err(TypeError {''')
    patch("Err(e) => sink.push(e.clone()),","Err(e) => {if ops[i]==0{ops[i]=2}sink.push(e.clone())},")
    patch("self.cyclic[i] => sink.push(TypeError {","self.cyclic[i] => {ops[i]=3;let error=TypeError {")
    patch("            }),\n                Ok(t) if !t.is_complete() && refused[i] => {}","""            };crate::harvest::record("derive_error",&[3],&d.name,"","","",1,error.message.as_bytes());sink.push(error)},
                Ok(t) if !t.is_complete() && refused[i] => {ops[i]=4}""")
    patch("Ok(t) => ct.derives[i] = t.clone(),","Ok(t) => {ops[i]=1;ct.derives[i] = t.clone()},")
    patch("\n    }\n}\n\nfn visit",'''
        let out=self.order.iter().flat_map(|&i|(8*i as u32+ops[i]).to_le_bytes()).collect::<Vec<_>>();
        crate::harvest::record("strict",&tape,"","","","",0,&out);
    }
}

fn visit''')
    p.write_text(s)
    import uses_observe
    uses_observe.observe(src)
    import refine_observe
    refine_observe.observe(src)
    p=src/"component.rs"
    p.write_text(p.read_text().replace("fn member_path(","pub(crate) fn member_path("))
    import component_observe
    component_observe.observe(src)
    import handler_observe
    handler_observe.observe(src)
