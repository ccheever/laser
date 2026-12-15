fn style_cases(out:&mut std::fs::File) {
    use crate::components_frames::{is_numeric_only_sides_expr,style_prop_reads,style_results};
    use std::io::Write;
    let s=Span::point(1,1);
    let id=|n:&str|Expr::Ident(n.into(),s);
    let either=|x:Expr,y:Expr|Expr::Ternary(Box::new(id("guard")),Box::new(x),Box::new(y),s);
    let choice=either(id("x"),id("y"));
    let bound=Expr::Let{name:"z".into(),value:Box::new(id("ignored")),body:Box::new(choice.clone()),span:s};
    let matching=Expr::Match{subject:Box::new(id("subject")),var:"z".into(),some:Box::new(bound.clone()),none:Box::new(id("z")),span:s};
    let call=Expr::Call("f".into(),vec![choice.clone(),id("x")],s);
    let mut seed=1532u32;
    let mut fixtures=vec![id("x"),choice,bound,matching,call,id("other"),Expr::Template(vec![],s),Expr::Str("x".into(),s)];
    for _ in 0..16 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        fixtures.push(either(fixtures[(seed as usize>>12)%8].clone(),fixtures[(seed as usize>>20)%8].clone()));
    }
    let number=contract_types::Ty::Number;
    let other=contract_types::Ty::Unknown;
    let props=BTreeMap::from([("x",&number),("y",&number),("z",&other)]);
    let derived=either(id("inner"),id("z"));
    let cyclic=id("x");
    for expr in &fixtures{
        for derives in [BTreeMap::new(),BTreeMap::from([("x",&derived),("inner",&cyclic)])]{
            let mut keys=BTreeMap::new();
            let mut rows=Vec::new();
            let mut nodes=Vec::new();
            tree(expr,&mut keys,&mut rows,&mut nodes);
            let results:Vec<_>=style_results(expr).map(|e|nodes.iter().position(|&n|std::ptr::eq(n,e)).unwrap() as u32).collect();
            let mut roots=BTreeMap::new();
            for (&name,&d) in &derives{
                roots.insert(name,nodes.len() as u32);
                tree(d,&mut keys,&mut rows,&mut nodes);
            }
            let mut refs=vec![u32::MAX;keys.len()];
            let mut mask=vec![0;keys.len()];
            let names=style_prop_reads(expr,&derives);
            let types:Vec<_>=names.iter().map(|n|match props.get(n){Some(contract_types::Ty::Number)=>1,Some(_)=>2,None=>0}).collect();
            for (&name,&i) in &keys{
                refs[i as usize]=*roots.get(name).unwrap_or(&u32::MAX);
                mask[i as usize]=u32::from(names.contains(name));
            }
            let numeric=is_numeric_only_sides_expr(expr,&props,&names);
            writeln!(out,"style\t{}\t{}\t{}\t{}\t{}\t{}",words(&rows),words(&refs),words(&results),words(&mask),words(&types),u32::from(numeric)).unwrap();
        }
    }
}
