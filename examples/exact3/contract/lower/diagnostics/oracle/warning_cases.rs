use super::*;
use crate::diagnostics_rows::{Tree,call};
#[test]
fn priority(){
    let f=contract_syntax::parse(include!("clock_case.rs")).unwrap();
    for id in ["lower-count-plural","lower-symbol-alias","lower-header-unplaced"]{
        for count in [0,19,20,21]{
            let prior=vec![LowerError{id,message:String::new(),span:Span::default()};count];
            compare(&f,prior);
        }
    }
}
fn compare(f:&contract_syntax::File,prior:Vec<LowerError>){
    let mut want=prior.clone();
    let mut got=prior;
    let c=&f.components[0];
    performance_now(c,f,&mut want);
    warn_rows::clock(c,f,&mut got);
    assert_eq!(got,want,"{c:?}");
}
#[test]
fn action_calls(){
    let base=include!("clock_case.rs");
    for value in ["performanceNow()", "performanceNow() - performanceNow()","performanceNow() - x","x - performanceNow()","time.epochAtZero + performanceNow()","performanceNow() + (performanceNow() - x)","performanceNow()*3","performanceNow() > 0","[performanceNow()]","some(performanceNow())","length([performanceNow()])","true ? 1 : performanceNow()","-performanceNow()","performanceNow().x","fnc(performanceNow())","fnc(0)","0","t","t + 1","start","start - 2","wrap(start)"]{
        let app=base.replace("keep(performanceNow())",&format!("keep({value})"))
            .replace("component App","fn fnc(x: number) -> number = x\nfn wrap(x: number) -> number = fnc(x)\ncomponent App")
            .replace("  mutation","  state start = 0\n  derive t = start\n  mutation")
            .replace("    send","    start = performanceNow()\n    send");
        let f=contract_syntax::parse(&app).unwrap_or_else(|e|panic!("{app} {e:?}"));
        compare(&f,vec![]);
    }
    for value in ["performanceNow()","0","time.epochAtZero","performanceNow() - a"]{
        let s=base.replace("action save","action save(v: number)").replace("keep(performanceNow())","keep(v)").replace("press=save",&format!("press=save({value})\n    button \"again\" press=save({value})"));
        compare(&contract_syntax::parse(&s).unwrap(),vec![]);
    }
}
