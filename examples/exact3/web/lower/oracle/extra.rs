{
    use crate::lowering::{self,Expr};
    use exact_plan::{asm::Asm,builder::PlanBuilder,TypeKind};
    let mut b=PlanBuilder::new(0,1);
    let ty=b.primitive(TypeKind::Number);
    let mut init=Asm::new();
    init.number(0.);
    let init=b.code(init);
    let s=b.slot("scalar",ty,init);
    let p=b.slot("persisted",ty,init);
    b.set_slot_persist(p,true);
    let mut programs=vec![];
    for f in Stdlib::ALL {
        let mut asm=Asm::new();
        asm.load_slot(s).call(f);
        programs.push(b.code(asm));
    }
    let mut many=Asm::new();
    many.load_slot(p).load_item(0).load_slot(s).call(Stdlib::Range).simple(Opcode::Pop)
        .load_index(1).number(f64::INFINITY).load_item(0).store_slot(p);
    let mixed=b.code(many);
    let mut param=Asm::new();
    param.load_param(0);
    let param=b.code(param);
    let floats=[0.0,-0.0,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),-1.,0.5,1.,4294967295.,4294967296.];
    for x in floats {
        let mut asm=Asm::new();
        asm.number(x);
        programs.push(b.code(asm));
    }
    let raw=b.finish().unwrap();
    let plan=Plan::new(&raw);
    let mut more=String::new();
    let encode=|words:Vec<u64>|words.into_iter().map(|n|n.to_string()).collect::<Vec<_>>().join(",");
    for (code,first) in programs.into_iter().map(|c|(c,"first"))
        .chain(["", "é", "LoadItem lowering", "nonfinite literal", "Call lowering (Range)"].map(|f|(mixed,f))) {
        let walk=crate::active::walk(&plan,vec![code]);
        let words=walk.iter().flat_map(|i|[i.op as u64,i.args[0],i.number.to_bits()]).collect();
        let reasons=lowering::refusals(&plan,code,first.to_owned());
        let raw=plan.code(code).iter().map(|b|format!("{b:02x}")).collect::<String>();
        writeln!(more,"reasons {} {} {} {} {raw}",encode(words),hex(first),lowering::extended(&plan,code) as u8,hex(&reasons)).unwrap();
    }
    for x in floats {
        for flag in 0..3 {
            let arg=match flag {
                0=>Expr::Number(x),
                _=>Expr::Parameter(std::rc::Rc::new(Expr::Number(x)),flag==2)
            };
            let body=lowering::parameters(&plan,param,&[arg]).unwrap();
            let bits=match &body.value {
                Expr::Number(n)=>n.to_bits(),
                Expr::Parameter(inner,_)=>match **inner {Expr::Number(n)=>n.to_bits(),_=>panic!()},
                _=>panic!()
            };
            writeln!(more,"parameter {} {flag} {bits} {} {}",x.to_bits(),body.value.finite_by_construction() as u8,hex(&body.value.js())).unwrap();
        }
    }
    for (f,s,t,x,y) in ["","\u{feff} a \u{a0}","🙂abc","<>&\"'","No match"].into_iter()
        .flat_map(|s| [Stdlib::Length,Stdlib::Trim,Stdlib::ToString,Stdlib::EscapeHtml,Stdlib::IndexOf,Stdlib::Includes]
            .map(|f|(f,s,"a",0.,0.)))
        .chain(floats.into_iter().flat_map(|x| [(Stdlib::Slice,"🙂ab","",x,3.),(Stdlib::Slice,"🙂ab","",1.,x)])) {
        let mut asm=Asm::new();
        for i in 0..f.arity() {asm.load_param(i as u16);}
        asm.call(f);
        let mut builder=PlanBuilder::new(0,1);
        let code=builder.code(asm);
        let raw=builder.finish().unwrap();
        let plan=Plan::new(&raw);
        let mut args=vec![Expr::Text(s.to_owned())];
        if f.arity()==2 {args.push(Expr::Text(t.to_owned()));}
        if f.arity()==3 {args.extend([Expr::Number(x),Expr::Number(y)]);}
        let value=lowering::lower(&plan,code);
        assert!(value.is_err());
        let body=lowering::parameters(&plan,code,&args).unwrap();
        let (tag,bits,text)=match &body.value {
            Expr::Number(n)=>(0,n.to_bits(),""),
            Expr::Text(u)=>(1,0,u.as_str()),
            Expr::Bool(v)=>(2,*v as u64,""),
            Expr::Function(..)=>(5,0,""),
            _=>panic!("unexpected fold")
        };
        writeln!(more,"fold {} {} {} {} {} {} {tag} {bits} {}.",f as u32,f.arity(),hex(s),hex(t),x.to_bits(),y.to_bits(),hex(text)).unwrap();
    }
    for s in ["","password","PASSWORD","PasSword ","cc-"," cc-exp ","name NEW-PASSWORD","off",
              "one-time-code","current-password","off\u{b}cc-a","CC-\u{a0}","支払","a\tCc-Name"] {
        writeln!(more,"field {} {} {}",s.eq_ignore_ascii_case("password") as u8,
            crate::visit_writes::oracle_autofill(s) as u8,hex(s)+".").unwrap();
    }
    std::fs::write(std::path::PathBuf::from(std::env::var("WEB_VECTORS").unwrap()).with_extension("extra"),more).unwrap();
}
