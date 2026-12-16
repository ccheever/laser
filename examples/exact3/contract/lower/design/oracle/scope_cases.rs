#[test]
fn design_scope_cases() {
    use contract_types::{Ref,Scope,Ty};
    let kinds=[Ref::Slot(9),Ref::Derive(4),Ref::Resource(5),Ref::Mutation(2),Ref::Action(1),
        Ref::Prop(3),Ref::Param(6),Ref::Item(0),Ref::Index(0),Ref::Bound(0),Ref::Local(8)];
    for (kind,r) in kinds.into_iter().enumerate() {
        for depth in 0..4 {
            let mut scope=Scope::default();
            scope.push(vec![("a".into(),r,Ty::Number),("a".into(),Ref::Local(1),Ty::Bool)]);
            if depth>=1 {scope.push_none();}
            if depth==2 {scope.push_region(Some(("a".into(),Ref::Bound(0),Ty::String)));}
            let typing=Typing::new(scope,Default::default());
            let expr=Expr::Ident(if depth==3 {"missing"}else{"a"}.into(),Span::point(1,2));
            let got=typed(&expr,&typing);
            let result=match got {None=>0,Some(Ty::Number)=>1,Some(Ty::String)=>3,_=>panic!()};
            println!("DESIGN {}",serde_json::json!(["scope_ident",kind,depth,result]));
        }
    }
}
