// The first 128 inputs also run under Pilot, sanitizers and Wasm.
// Pin the boundary matrix before taking generated values from the LCG.
fn count_sample(c:&mut contract_types::Checked<'_>,seed:u32){
    use contract_syntax::{Action,Expr as E,Node as N,Stmt as S,TemplatePart as P,
        MatchPattern,ViewMatchArm,StmtMatchArm,BinOp,Span,UnOp};
    use contract_types::Ty;
    let at=|i|Span::at(i,seed%11,seed%11+1,seed%3);
    let bits=[0,0x8000000000000000,0x7ff0000000000000,0xfff0000000000000,
        0x7ff8000000001234,1,1f64.to_bits(),2f64.to_bits(),1f64.to_bits()-1,
        1f64.to_bits()+1,2f64.to_bits()-1,2f64.to_bits()+1,3f64.to_bits()];
    let number=|i|E::Number(f64::from_bits(bits[(seed as usize/4)%bits.len()]),at(i));
    let word=|i|E::Str("v".into(),at(i));
    let get=|s:&str,i|E::Ident(s.into(),at(i));
    let noun=[" cats"," mice"," boxes"," BERRIES"," series"," pass"," a"," xS"," kgs"," cats!"," children","\nrows"," trays"," wives"," cities"," geese"];
    let plural=|e,i|E::Template(vec![P::Expr(e),P::Text(noun[(seed as usize/128)%noun.len()].into())],at(i+1));
    let expr=|e|N::Element{tag:"text".into(),positional:vec![e],attrs:vec![],children:vec![],span:at(1),instance:0};
    let display=|x:&str,i|expr(plural(get(x,i),i));
    let assign=|i|S::Assign{target:"slot".into(),expr:plural(get("n",i),i),span:at(1)};
    let var=|name:&str,expr|S::Let{name:name.into(),expr,span:at(1)};
    let local=|value,body|N::Let{name:"n".into(),value,body,span:at(2)};
    let cond=||{
        let op=[BinOp::Lt,BinOp::Ge,BinOp::Gt,BinOp::Le,BinOp::Eq,BinOp::Ne,BinOp::And,BinOp::Add][(seed as usize/32)%8];
        E::Unary(UnOp::Not,Box::new(E::Binary(op,Box::new(get("n",1)),Box::new(number(1)),at(1))),at(2))
    };
    let value=if seed&16==0{number(2)}else{word(2)};
    let option=||E::Some(Box::new(value.clone()),at(3));
    let root=&mut c.expanded.root;
    root.actions.clear();
    root.view.clear();
    let ct=&mut c.types.components[0];
    ct.actions.clear();
    let mut body=vec![];
    match seed%16{
        0=>root.view.push(local(value.clone(),vec![display("n",8),local(word(2),vec![display("n",6)]),display("n",4)])),
        1=>root.view.push(N::Each{tag:0,var:"n".into(),index:Some("i".into()),
            list:E::List(vec![value.clone()],at(3)),key:plural(number(8),8),
            body:vec![display("n",7),display("i",5)],span:at(2)}),
        2=>root.view.push(N::Match{tag:0,subject:option(),some:("n".into(),vec![display("n",6)]),
            none:vec![display("n",5)],span:at(1)}),
        3=>root.view.push(expr(E::Match{subject:Box::new(option()),var:"n".into(),
            some:Box::new(plural(get("n",4),4)),none:Box::new(plural(get("n",9),9)),span:at(2)})),
        4=>root.view.push(expr(E::Let{name:"n".into(),value:Box::new(value.clone()),
            body:Box::new(plural(get("n",2),2)),span:at(1)})),
        5=>root.view.push(local(number(1),vec![expr(E::Arrow{params:vec!["n".into()],
            body:Box::new(plural(get("n",2),2)),span:at(1)}),display("n",4)])),
        6=>body=vec![var("n",value.clone()),assign(6),S::If{cond:cond(),then:vec![var("n",word(2)),assign(9)],
            otherwise:vec![assign(11)],span:at(1)},assign(5)],
        7=>body=vec![S::Match{subject:option(),some:("n".into(),vec![assign(3)]),none:vec![assign(5)],span:at(1)}],
        8=>root.view.push(N::MatchArms{tag:0,subject:plural(number(3),3),outcome:None,
            arms:vec![ViewMatchArm{pattern:MatchPattern::Wildcard,body:vec![expr(plural(number(4),4))],span:at(1)}],span:at(1)}),
        9=>body=vec![S::MatchArms{subject:plural(number(3),3),outcome:None,
            arms:vec![StmtMatchArm{pattern:MatchPattern::Wildcard,body:vec![assign(5)],span:at(1)}],span:at(1)}],
        10=>root.view.push(expr(E::Ternary(Box::new(cond()),Box::new(plural(number(3),3)),
            Box::new(plural(number(5),5)),at(2)))),
        11=>root.view.push(expr(plural(E::Binary(BinOp::Add,Box::new(value.clone()),Box::new(number(2)),at(8)),8))),
        12=>root.view.push(expr(plural(E::Call("abs".into(),vec![value.clone()],at(3)),3))),
        13=>body=vec![assign(3),var("n",value.clone()),assign(4),var("n",number(6)),assign(7)],
        14=>root.view.push(expr(E::Template(vec![P::Expr(plural(number(5),5)),P::Text(" days".into()),
            P::Expr(number(2)),P::Text(" lines".into())],at(4)))),
        _=>root.view.push(expr(plural(number(5),5)))
    }
    if !body.is_empty(){
        let p=contract_syntax::Param{name:"n".into(),ty:None,span:at(1)};
        root.actions.push(Action{name:"sample".into(),params:vec![p],requires:vec![],body,span:at(1)});
        ct.actions.push(vec![if seed&32==0{Ty::Number}else{Ty::String}]);
    }
}
