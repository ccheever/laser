#[test]
fn components_oracle_reads(){
    use contract_types::Ref;
    use std::io::Write;
    let mut out=std::fs::File::create(std::env::var_os("CL_SHARE").unwrap()).unwrap();
    let words=|w:&[u32]|w.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    let span=Span::point(1,1);
    let ident=Expr::Ident("x".into(),span);
    let other=Expr::Ident("y".into(),span);
    let arrow=Expr::Arrow{params:vec!["x".into()],body:Box::new(ident.clone()),span};
    let bound=Expr::Let{name:"x".into(),value:Box::new(other.clone()),body:Box::new(ident.clone()),span};
    let free=Expr::Let{name:"x".into(),value:Box::new(ident.clone()),body:Box::new(other),span};
    for reference in [Ref::Slot(7),Ref::Item(0),Ref::Index(0),Ref::Bound(0),Ref::Local(2)]{
        let mut owner=Scope::default();
        owner.push_region(Some(("x".into(),reference,Ty::Number)));
        for depth in 0..3 {
            for shadow in [false,true] {
                let mut reader=owner.clone();
                for _ in 0..depth {reader.push_region(None);}
                if shadow {reader.push(vec![("x".into(),Ref::Local(3),Ty::Number)]);}
                for e in [&ident,&arrow,&bound,&free] {
                    let cut=reader.region_depth()-owner.region_depth();
                    let yes=same_reads(e,&reader,&owner,cut,&mut Vec::new());
                    writeln!(out,"reads\t{}\t{}\t{}\t{}",words(&read_events(e,&reader,&owner)),
                        reader.region_depth(),owner.region_depth(),u32::from(yes)).unwrap();
                }
            }
        }
    }
    for count in [0,1,2,4,8] {
        let input=contract_syntax::parse(&composed_app(count)).unwrap();
        let checked=contract_types::check_all_expanded(&input,false,crate::tags::style,None).unwrap();
        let s=Sharing::new(&checked.expanded);
        let mut keys=Vec::new();
        let mut answers=Vec::new();
        for t in s.thunks {
            let p=t.expr.span();
            keys.extend([t.instance,p.source_id,p.line,p.col,p.end_col]);
            answers.push(s.by_inst_span[&(t.instance,p)][0] as u32+1);
        }
        writeln!(out,"buckets\t{}\t{}\t{}",words(&keys),words(&answers),s.meter.max_bucket).unwrap();
    }
}
