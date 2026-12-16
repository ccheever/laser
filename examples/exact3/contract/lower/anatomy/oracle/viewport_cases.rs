pub(super) fn viewport_cases() {
    let span = Span::default();
    let var = |s: &str| Expr::Ident(s.into(), span);
    let bind = |s: &str, v, b| Expr::Let {
        name: s.into(), value: Box::new(v), body: Box::new(b), span,
    };
    let choice = |a,b| Expr::Ternary(Box::new(var("v")),Box::new(a),Box::new(b),span);
    let opt = |a,b,c| Expr::Match {
        subject: Box::new(a),var: "x".into(),some: Box::new(b),none: Box::new(c),span,
    };
    let call = |n: &str| Expr::Call(n.into(),vec![var("x"),var("v")],span);
    let fns = [
        Summary {name:"f".into(),reads:vec![],returns:vec![3]},
        Summary {name:"f".into(),reads:vec![],returns:vec![1]},
        Summary {name:"g".into(),reads:vec![],returns:vec![0]},
    ];
    let scan = Scan {fns: &fns};
    for e in [
        var("v"), Expr::None(span), Expr::Some(Box::new(var("v")),span),
        choice(var("z"),var("x")),choice(var("v"),var("z")),
        bind("v",var("x"),var("v")),
        bind("x",var("v"),var("z")),
        bind("x",var("v"),bind("v",var("z"),var("x"))),
        bind("x",var("v"),bind("x",var("x"),var("x"))),
        opt(var("v"),var("x"),var("z")),opt(var("z"),var("x"),var("x")),
        call("f"),call("g"),call("other"),
        bind("x",call("f"),call("g")),
    ] {
        for mask in 0..4 {
            let held: Vec<String> = ["x","v"].iter().enumerate()
                .filter(|(i,_)| mask & (1 << i) != 0).map(|(_,s)| s.to_string()).collect();
            let mut input = super::AnatomyInput::new(&e,&[]);
            let names: Vec<_> = held.iter().map(|s| input.name(s)).collect();
            let mut returns = Vec::new();
            for f in &fns {
                let key = input.name(&f.name);
                for &arg in &f.returns {
                    returns.extend([key,arg as u32]);
                }
            }
            println!("viewport\t{:?}\t{:?}\t{names:?}\t{returns:?}\t{}",
                     input.data,input.bindings,u32::from(scan.viewport(&e,&held)));
        }
    }
}
